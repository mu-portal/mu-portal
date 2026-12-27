//! Hooks and handlers: code that changes lines and reacts to events. The binary registers
//! none.

use mu_config::stream::Streams;

use std::sync::Arc;

use crate::command::{Command, Origin};
use crate::event::Event;
use crate::framer::has_line_break;

/// The longest chain of handler commands. A command past it is dropped.
pub const DEPTH_LIMIT: u8 = 8;

/// The commands from handlers that a world accepts in one second, and its burst.
pub const RATE_PER_SECOND: u32 = 20;

/// What a hook does with a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HookAction {
    /// The line goes on as it is.
    Pass,
    /// The line goes on with a new text, new streams, or both. A field of none keeps what the
    /// line has. The streams of a line from the game win over the rules. A line from the
    /// player always has the one stream `main`, so the session drops its streams.
    Change {
        /// The new text.
        text: Option<String>,
        /// The new streams.
        streams: Option<Streams>,
    },
    /// The line stops here: it makes no event and does not reach the game.
    Gag,
    /// The line from the player stops here, and the player gets the text and then the line. For
    /// a line from the game, a refusal is a pass.
    Refuse {
        /// Why the hook refused the line.
        text: String,
    },
}

/// A line from the player, as a hook gets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerLine<'a> {
    /// The text of the line, with no line end.
    pub text: &'a str,
    /// Who made the line.
    pub origin: Origin,
}

/// The kind of an error note, which is its value of `mu.script.error.kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteKind {
    /// A call of a script ended with an error.
    Error,
    /// A call of a script passed a limit.
    Limit,
    /// A call of a script was slow.
    Slow,
    /// A script did not load.
    Load,
}

impl NoteKind {
    /// The value of `mu.script.error.kind`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Error => "lua-error",
            Self::Limit => "lua-limit",
            Self::Slow => "lua-slow",
            Self::Load => "lua-load",
        }
    }
}

/// The level of a log note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    /// For the owner of a script, while the owner writes it.
    Debug,
    /// What a script did.
    Info,
    /// Something that the owner of the world must know.
    Warn,
    /// Something that is wrong.
    Error,
}

impl LogLevel {
    /// The name of the level, in small letters.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

/// The value of `mu.script.error.kind` for a log note of the level `warn` or `error`.
pub const LOG_KIND: &str = "lua-log";

/// What a hook tells its caller beside its action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// An error of a script.
    Error {
        /// The kind of the error.
        kind: NoteKind,
        /// The whole text, which names the script.
        text: String,
    },
    /// A line that a script wrote to the log.
    Log {
        /// The name of the script.
        script: String,
        /// The level of the line.
        level: LogLevel,
        /// The text of the line.
        text: String,
    },
}

/// Changes a line before the journal records it. A hook does no I/O.
pub trait Hook: Send + Sync + 'static {
    /// Runs on each line from the game.
    fn on_game_line(&self, _line: &str) -> HookAction {
        HookAction::Pass
    }

    /// Runs on each line from the player. The hook can add to `notes`.
    fn on_player_line(&self, _line: PlayerLine<'_>, _notes: &mut Vec<Note>) -> HookAction {
        HookAction::Pass
    }

    /// Runs on the anti-idle line at each anti-idle deadline, and for `mu world input --idle`.
    /// The hook can add to `notes`. A refusal is a skip, the same as a gag: no line goes out,
    /// and the engine adds no note, so the hook adds its own note when it wants one.
    fn on_idle(&self, _line: &str, _notes: &mut Vec<Note>) -> HookAction {
        HookAction::Pass
    }

    /// Runs at the start of each connect of the world, before the connection opens.
    fn on_connect(&self) {}
}

/// Reacts to a recorded event with commands. A handler does no I/O.
pub trait Handler: Send + Sync + 'static {
    /// The commands for `event`.
    fn on_event(&self, event: &Event) -> Vec<Command>;
}

/// A line after the hooks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Hooked {
    /// The text after the hooks. For a line that a hook gagged or refused, the text that the
    /// hook received.
    pub(crate) text: String,
    /// The streams that the hooks set, the last one winning, or none.
    pub(crate) streams: Option<Streams>,
    /// Whether a hook gagged the line.
    pub(crate) gagged: bool,
    /// The text of the hook that refused the line, or none.
    pub(crate) refused: Option<String>,
}

/// Runs each hook in order. A change applies for the next hook, and a gag or a refusal stops.
pub(crate) fn run_hooks(
    hooks: &[Arc<dyn Hook>],
    line: &str,
    mut apply: impl FnMut(&dyn Hook, &str) -> HookAction,
) -> Hooked {
    let mut hooked = Hooked {
        text: line.to_owned(),
        streams: None,
        gagged: false,
        refused: None,
    };
    for hook in hooks {
        match apply(hook.as_ref(), &hooked.text) {
            HookAction::Pass => {}
            HookAction::Change { text, streams } => {
                if let Some(text) = text {
                    hooked.text = text;
                }
                if streams.is_some() {
                    hooked.streams = streams;
                }
            }
            HookAction::Gag => {
                hooked.gagged = true;
                break;
            }
            HookAction::Refuse { text } => {
                hooked.refused = Some(text);
                break;
            }
        }
    }
    hooked
}

/// Runs each hook on a line from the game. A refusal is a pass, so the hooks after it run.
pub(crate) fn run_game_hooks(hooks: &[Arc<dyn Hook>], line: &str) -> Hooked {
    run_hooks(hooks, line, |hook, line| match hook.on_game_line(line) {
        HookAction::Refuse { .. } => HookAction::Pass,
        action => action,
    })
}

/// The text of the script error for a line that [`PlayerSend::LineBreak`] drops.
pub const LINE_BREAK_ERROR: &str =
    "a hook replaced a line with text that holds a line break, so the engine dropped the line";

/// The text of the script error for an anti-idle line that [`IdleSend::LineBreak`] drops.
pub const IDLE_LINE_BREAK_ERROR: &str = "the idle functions gave an anti-idle line that holds a \
     line break, so the engine sent no anti-idle line at this deadline";

/// What the hooks make of one line from the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlayerSend {
    /// The game gets this text.
    Line(String),
    /// A hook gagged the line: the game gets nothing, and no event of the line is recorded.
    Gagged,
    /// A hook refused the line.
    Refused {
        /// Why the hook refused the line.
        reason: String,
        /// The line that the hook refused.
        line: String,
    },
    /// A hook gave a text that holds a CR or an LF, so the line is dropped with a script error
    /// of the kind `line-break` and the text [`LINE_BREAK_ERROR`].
    LineBreak,
}

/// Runs each hook on a line from the player, and decides what the game gets.
pub fn run_player_hooks(
    hooks: &[Arc<dyn Hook>],
    line: PlayerLine<'_>,
    notes: &mut Vec<Note>,
) -> PlayerSend {
    let hooked = run_hooks(hooks, line.text, |hook, text| {
        let line = PlayerLine {
            text,
            origin: line.origin,
        };
        hook.on_player_line(line, notes)
    });
    player_send(hooked)
}

/// What the game gets of a line from the player after the hooks.
fn player_send(hooked: Hooked) -> PlayerSend {
    if let Some(reason) = hooked.refused {
        return PlayerSend::Refused {
            reason,
            line: hooked.text,
        };
    }
    if hooked.gagged {
        return PlayerSend::Gagged;
    }
    if has_line_break(&hooked.text) {
        return PlayerSend::LineBreak;
    }
    PlayerSend::Line(hooked.text)
}

/// What the hooks make of the anti-idle line at one deadline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdleSend {
    /// The game gets this line. It is not empty and holds no CR and no LF.
    Line(String),
    /// No line goes out at this deadline: a hook gagged or refused the line, or gave `""`.
    Skip,
    /// A hook gave a text that holds a CR or an LF, so no line goes out, with a script error of
    /// the kind `line-break` and the text [`IDLE_LINE_BREAK_ERROR`].
    LineBreak,
}

/// Runs each hook on the anti-idle line `command`, and decides what the game gets.
pub fn run_idle_hooks(hooks: &[Arc<dyn Hook>], command: &str, notes: &mut Vec<Note>) -> IdleSend {
    let hooked = run_hooks(hooks, command, |hook, line| hook.on_idle(line, notes));
    idle_send(hooked)
}

/// What the game gets of the anti-idle line after the hooks: the checks of a line from the
/// player, then a skip for a gag, a refusal or an empty line.
fn idle_send(hooked: Hooked) -> IdleSend {
    match player_send(hooked) {
        PlayerSend::Line(text) if text.is_empty() => IdleSend::Skip,
        PlayerSend::Line(text) => IdleSend::Line(text),
        PlayerSend::Gagged | PlayerSend::Refused { .. } => IdleSend::Skip,
        PlayerSend::LineBreak => IdleSend::LineBreak,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// A hook whose idle function gives the text that it holds.
    struct Idle(&'static str);

    impl Hook for Idle {
        fn on_idle(&self, _line: &str, _notes: &mut Vec<Note>) -> HookAction {
            HookAction::Change {
                text: Some(self.0.to_owned()),
                streams: None,
            }
        }
    }

    fn idle(text: &'static str) -> IdleSend {
        let hooks: Vec<Arc<dyn Hook>> = vec![Arc::new(Idle(text))];
        run_idle_hooks(&hooks, "@@", &mut Vec::new())
    }

    #[test]
    fn an_empty_idle_line_is_a_skip() {
        assert_eq!(idle(""), IdleSend::Skip);
    }

    #[test]
    fn an_idle_line_break_is_refused() {
        assert_eq!(idle("a\nb"), IdleSend::LineBreak);
    }

    proptest! {
        #[test]
        fn idle_send_gives_one_line_or_nothing(
            // With `(?s)`, `.` also takes a CR and an LF.
            text in "(?s).{0,8}",
            gagged in any::<bool>(),
            refused in proptest::option::of(any::<String>()),
        ) {
            let hooked = Hooked { text, streams: None, gagged, refused };
            if let IdleSend::Line(line) = idle_send(hooked) {
                prop_assert!(!line.is_empty());
                prop_assert!(!line.contains(['\r', '\n']), "{line:?}");
            }
        }
    }
}
