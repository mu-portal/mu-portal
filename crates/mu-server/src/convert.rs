//! Conversion between the types of the engine and the types of the schema.

use std::time::{SystemTime, UNIX_EPOCH};

use connectrpc::ConnectError;
use mu_config::line_style::StyleRules;
use mu_config::{PlayerName, Way};
use mu_core::{
    Event, EventKind, Found, LineBreak, PortalError, Quote, Source, Ulid, WorldName, WorldState,
    WorldStatus,
};
use mu_proto as proto;

/// The code of each engine error. One function holds the whole map.
#[must_use]
pub fn status(error: &PortalError) -> ConnectError {
    let message = error.to_string();
    match error {
        PortalError::UnknownWorld(_) => ConnectError::not_found(message),
        PortalError::NotConnected(_)
        | PortalError::NoTransport(_)
        | PortalError::NoSecret(..)
        | PortalError::NoPlayerList(_)
        | PortalError::WaitsForRestore => ConnectError::failed_precondition(message),
        PortalError::LineBreak(_) => ConnectError::invalid_argument(message),
        PortalError::PastEnd { .. } => ConnectError::out_of_range(message),
        PortalError::Stopped | PortalError::Journal(_) => ConnectError::unavailable(message),
        PortalError::SentNotRecorded(_) => ConnectError::internal(message),
    }
}

fn kind(kind: EventKind) -> proto::EventKind {
    match kind {
        EventKind::Connected => proto::EventKind::EVENT_KIND_CONNECTED,
        EventKind::Disconnected => proto::EventKind::EVENT_KIND_DISCONNECTED,
        EventKind::Line => proto::EventKind::EVENT_KIND_LINE,
        EventKind::Prompt => proto::EventKind::EVENT_KIND_PROMPT,
        EventKind::Message => proto::EventKind::EVENT_KIND_MESSAGE,
        EventKind::Input => proto::EventKind::EVENT_KIND_INPUT,
        EventKind::Echo => proto::EventKind::EVENT_KIND_ECHO,
        EventKind::Login => proto::EventKind::EVENT_KIND_LOGIN,
        EventKind::Custom => proto::EventKind::EVENT_KIND_CUSTOM,
        EventKind::ScriptError => proto::EventKind::EVENT_KIND_SCRIPT_ERROR,
        EventKind::Typed => proto::EventKind::EVENT_KIND_TYPED,
    }
}

fn source(source: Source) -> proto::Source {
    match source {
        Source::Game => proto::Source::SOURCE_GAME,
        Source::Player => proto::Source::SOURCE_PLAYER,
        Source::Script => proto::Source::SOURCE_SCRIPT,
        Source::System => proto::Source::SOURCE_SYSTEM,
        Source::Credential => proto::Source::SOURCE_CREDENTIAL,
    }
}

fn way(way: Way) -> proto::Way {
    match way {
        Way::Notice => proto::Way::WAY_NOTICE,
        Way::Bell => proto::Way::WAY_BELL,
        Way::Desktop => proto::Way::WAY_DESKTOP,
    }
}

/// The schema value of a world state.
#[must_use]
pub fn state(state: WorldState) -> proto::WorldState {
    match state {
        WorldState::Connecting => proto::WorldState::WORLD_STATE_CONNECTING,
        WorldState::Connected => proto::WorldState::WORLD_STATE_CONNECTED,
        WorldState::Disconnected => proto::WorldState::WORLD_STATE_DISCONNECTED,
        WorldState::Reconnecting => proto::WorldState::WORLD_STATE_RECONNECTING,
    }
}

/// The world state of the schema value `state`, or none for the value of no state.
#[must_use]
pub const fn state_of(state: proto::WorldState) -> Option<WorldState> {
    match state {
        proto::WorldState::WORLD_STATE_CONNECTING => Some(WorldState::Connecting),
        proto::WorldState::WORLD_STATE_CONNECTED => Some(WorldState::Connected),
        proto::WorldState::WORLD_STATE_DISCONNECTED => Some(WorldState::Disconnected),
        proto::WorldState::WORLD_STATE_RECONNECTING => Some(WorldState::Reconnecting),
        proto::WorldState::WORLD_STATE_UNSPECIFIED => None,
    }
}

/// The milliseconds of `time` since the Unix epoch, as the schema gives a time.
#[must_use]
pub fn time_ms(time: SystemTime) -> i64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |since| {
        i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
    })
}

/// The text of the id of a world, as the schema gives it. It is empty for no id.
#[must_use]
pub fn world_id(id: Option<Ulid>) -> String {
    id.map_or_else(String::new, |id| id.to_string())
}

/// The schema message of a world with its id and its status.
#[must_use]
pub fn world(
    world: &WorldName,
    id: Option<Ulid>,
    status: WorldStatus,
    line_break: Option<&LineBreak>,
    name_commands: &[String],
    reply_form: &str,
    quote: &Quote,
) -> proto::World {
    proto::World {
        name: world.to_string(),
        id: world_id(id),
        state: state(status.state).into(),
        next_attempt_ms: status.next_attempt.map(time_ms),
        line_break: line_break.map(|line_break| line_break.as_str().to_owned()),
        name_commands: name_commands.to_vec(),
        reply_form: reply_form.to_owned(),
        quote: Some(quote_values(quote)).into(),
        ..Default::default()
    }
}

/// The schema message of the line rules that decide the styles of the lines of a world.
#[must_use]
pub fn line_styles(styles: &StyleRules) -> proto::LineStyles {
    proto::LineStyles {
        match_kib: styles.match_kib,
        rules: styles
            .rules
            .iter()
            .map(|rule| proto::StyleRule {
                name: rule.name.clone(),
                pattern: rule.pattern.as_str().to_owned(),
                stop: rule.stop,
                style: rule.style.as_ref().map_or_else(Default::default, |style| {
                    style.to_reply().into_iter().collect()
                }),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// The schema message of the quote values of a world. It leaves out the exclude patterns, which
/// only the server reads.
fn quote_values(quote: &Quote) -> proto::QuoteValues {
    proto::QuoteValues {
        prefix: quote.prefix().to_owned(),
        escape: quote
            .escape()
            .iter()
            .map(|(character, text)| (character.to_string(), text.clone()))
            .collect(),
        max_bytes: quote.max_bytes(),
        wait_ms: quote.wait_ms(),
        header: quote.header().to_owned(),
        footer: quote.footer().to_owned(),
        ..Default::default()
    }
}

/// The schema message of an event with the names of players and the other persons of a page that
/// `found` holds, the URLs of its pictures, and the id of its world that the event holds.
#[must_use]
pub fn event(event: &Event, found: &Found, image_urls: Vec<String>) -> proto::Event {
    let time_ms = time_ms(event.time);
    proto::Event {
        seq: event.seq.0,
        world: event.world.to_string(),
        world_id: world_id(event.world_id),
        kind: kind(event.kind).into(),
        source: source(event.source).into(),
        text: event.text.clone(),
        time_ms,
        id: event.id.to_string(),
        streams: event.streams.to_wire(),
        ways: event.ways.iter().map(|each| way(each).into()).collect(),
        player_names: texts(&found.names),
        listed_names: texts(&found.listed),
        page_names: texts(&found.pages),
        image_urls,
        typed_to: event
            .metadata
            .destination()
            .map(|names| proto::TypedTo {
                names,
                ..Default::default()
            })
            .into(),
        ..Default::default()
    }
}

fn texts(names: &[PlayerName]) -> Vec<String> {
    names.iter().map(|name| name.as_str().to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use connectrpc::ErrorCode;
    use mu_core::{LineBreakError, Seq, WorldName};

    use super::*;

    #[test]
    fn portal_errors_map_to_codes() {
        let world: WorldName = "alpha/aria".parse().unwrap();
        let cases = [
            (
                PortalError::UnknownWorld(world.clone()),
                ErrorCode::NotFound,
            ),
            (
                PortalError::NotConnected(world.clone()),
                ErrorCode::FailedPrecondition,
            ),
            (
                PortalError::NoTransport(world.clone()),
                ErrorCode::FailedPrecondition,
            ),
            (
                PortalError::NoSecret(world, "env:PW is not set".to_owned()),
                ErrorCode::FailedPrecondition,
            ),
            (
                PortalError::LineBreak(LineBreakError::NotJoined),
                ErrorCode::InvalidArgument,
            ),
            (
                PortalError::PastEnd {
                    from: Seq(8),
                    first: Seq(1),
                    last: Seq(6),
                    streams_version: mu_core::Ulid::nil(),
                },
                ErrorCode::OutOfRange,
            ),
            (PortalError::Stopped, ErrorCode::Unavailable),
            (
                PortalError::Journal("the disk is full".to_owned()),
                ErrorCode::Unavailable,
            ),
            (
                PortalError::SentNotRecorded("the disk is full".to_owned()),
                ErrorCode::Internal,
            ),
        ];
        for (error, code) in cases {
            assert_eq!(status(&error).code, code, "{error:?}");
        }
    }

    #[test]
    fn each_kind_and_source_has_a_schema_value() {
        let kinds = [
            (EventKind::Connected, proto::EventKind::EVENT_KIND_CONNECTED),
            (
                EventKind::Disconnected,
                proto::EventKind::EVENT_KIND_DISCONNECTED,
            ),
            (EventKind::Line, proto::EventKind::EVENT_KIND_LINE),
            (EventKind::Prompt, proto::EventKind::EVENT_KIND_PROMPT),
            (EventKind::Message, proto::EventKind::EVENT_KIND_MESSAGE),
            (EventKind::Input, proto::EventKind::EVENT_KIND_INPUT),
            (EventKind::Echo, proto::EventKind::EVENT_KIND_ECHO),
            (EventKind::Login, proto::EventKind::EVENT_KIND_LOGIN),
            (EventKind::Custom, proto::EventKind::EVENT_KIND_CUSTOM),
            (
                EventKind::ScriptError,
                proto::EventKind::EVENT_KIND_SCRIPT_ERROR,
            ),
            (EventKind::Typed, proto::EventKind::EVENT_KIND_TYPED),
        ];
        assert_eq!(kinds.len(), EventKind::ALL.len());
        for (each, value) in kinds {
            assert_eq!(kind(each), value, "{each:?}");
        }
        let sources = [
            (Source::Game, proto::Source::SOURCE_GAME),
            (Source::Player, proto::Source::SOURCE_PLAYER),
            (Source::Script, proto::Source::SOURCE_SCRIPT),
            (Source::System, proto::Source::SOURCE_SYSTEM),
            (Source::Credential, proto::Source::SOURCE_CREDENTIAL),
        ];
        for (each, value) in sources {
            assert_eq!(source(each), value, "{each:?}");
        }
    }
}
