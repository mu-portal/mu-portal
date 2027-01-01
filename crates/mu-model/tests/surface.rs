//! The surface of a client: its start, its layouts, its other name and its loss.

mod support;

use mu_client::{ClientEvent, SurfaceNews};
use mu_config::Kind;
use mu_config::layout::Layout;
use mu_model::{
    Changed, Command, EditKind, Effect, Input, Level, OpenedSurface, Setup, StatePart, Surface,
    SurfaceId,
};
use mu_proto::GetClientConfigResponse;
use support::{ARIA, BRYN, Rig, SURFACE, chosen, id, named, opened, plan, reply};

/// The id of a surface that is not [`SURFACE`].
const OTHER: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAW";

/// Why the client of [`with_none`] runs no surface.
const REFUSAL: &str = "the server cannot read desk.devices";

/// A client with the worlds `alpha/aria` and `beta/bryn`.
fn setup() -> Setup {
    Setup {
        configuration: Some(reply("1")),
        worlds: Some(vec![named(ARIA), named(BRYN)]),
        ..Setup::new(Kind::Tui)
    }
}

/// The info notices of a client that starts with `surface`.
fn first_notices(surface: OpenedSurface) -> Vec<String> {
    Rig::with_surface(setup(), Ok(surface)).notices(ARIA, Level::Info)
}

fn runs(id: &str, name: &str) -> Input {
    Input::Surface(SurfaceNews::Runs(Surface {
        id: SurfaceId::parse(id).expect("an id"),
        name: name.to_owned(),
    }))
}

#[test]
fn only_a_new_surface_with_a_name_gives_a_notice() {
    let new = |name: &str| OpenedSurface {
        is_new: true,
        ..opened(SURFACE, name)
    };
    assert_eq!(first_notices(new("chat")), ["new surface chat"]);
    assert_eq!(first_notices(new("default")), [""; 0]);
    assert_eq!(first_notices(opened(SURFACE, "chat")), [""; 0]);
}

/// A surface whose last current world is `world`.
fn last_in(world: &str) -> OpenedSurface {
    OpenedSurface {
        last_world: Some(id(world)),
        ..opened(SURFACE, "chat")
    }
}

#[test]
fn a_client_starts_with_the_last_world_of_its_surface() {
    let rig = Rig::with_surface(setup(), Ok(last_in(BRYN)));
    assert_eq!(rig.snapshot().focus, Some(id(BRYN)));
}

#[test]
fn the_first_list_brings_the_last_world() {
    let waiting = Setup {
        worlds: None,
        ..setup()
    };
    let rig = Rig::with_surface(waiting, Ok(last_in(BRYN)));
    assert_eq!(rig.port.presence().current_world, None);
    rig.list(&[ARIA, BRYN]);
    assert_eq!(rig.snapshot().focus, Some(id(BRYN)));
}

#[test]
fn a_last_world_that_is_gone_gives_the_first_world() {
    let rig = Rig::with_surface(setup(), Ok(last_in("gamma/gil")));
    assert_eq!(rig.snapshot().focus, Some(id(ARIA)));
}

/// The names of the saved layouts since the last call.
fn saved(rig: &Rig) -> Vec<String> {
    let effects = rig.take().0.into_iter();
    effects
        .filter_map(|effect| match effect {
            Effect::SaveLayout { name, .. } => Some(name),
            _ => None,
        })
        .collect()
}

#[test]
fn another_name_of_the_surface_names_the_next_new_layout() {
    let rig = Rig::with_surface(setup(), Ok(opened(SURFACE, "chat")));
    rig.port.feed(runs(SURFACE, "pages"));
    // The configuration of the surface did not change.
    assert_eq!(rig.take().0, []);
    rig.run(Command::PaneHide("tabs".to_owned()));
    assert_eq!(saved(&rig), ["laptop-pages"]);
}

#[test]
fn another_surface_brings_its_own_configuration() {
    let rig = Rig::with_surface(setup(), Ok(opened(SURFACE, "chat")));
    // The server gave the hash of the configuration that the client has.
    rig.feed(ClientEvent::StoreHash(reply("1").store_hash.into()));
    rig.take();
    rig.port.feed(runs(OTHER, "chat"));
    let surface = SurfaceId::parse(OTHER);
    assert_eq!(rig.take().0, [Effect::FetchConfig { surface }]);
    let own = GetClientConfigResponse {
        store_hash: reply("1").store_hash,
        layout_name: "mine".to_owned(),
        layout: plan(MINE, &[]).into(),
        ..reply("2")
    };
    rig.port.feed(Input::Config(Ok(Box::new(own))));
    assert_eq!(rig.layout().lines(), MINE);
}

#[test]
fn a_late_configuration_of_the_surface_before_changes_nothing() {
    let rig = Rig::with_surface(setup(), Ok(opened(SURFACE, "chat")));
    rig.feed(ClientEvent::StoreHash(reply("2").store_hash.into()));
    let fetch = |id: &str| Effect::FetchConfig {
        surface: SurfaceId::parse(id),
    };
    assert_eq!(rig.take().0, [fetch(SURFACE)]);
    let lines = rig.layout().lines();
    rig.port.feed(runs(OTHER, "chat"));
    rig.take();
    // The answer for the surface before, with the hash that the answer for the new one has too.
    let old = GetClientConfigResponse {
        layout_name: "mine".to_owned(),
        layout: plan(MINE, &[]).into(),
        ..reply("2")
    };
    rig.port.feed(Input::Config(Ok(Box::new(old))));
    assert_eq!(rig.layout().lines(), lines);
    assert_eq!(rig.take().0, [fetch(OTHER)]);
}

#[test]
fn a_lost_surface_is_a_change() {
    let rig = Rig::new();
    rig.take();
    rig.port
        .feed(Input::Surface(SurfaceNews::Lost("chat".to_owned())));
    let changes = rig.take().1;
    let what: Vec<_> = changes.into_iter().map(|change| change.what).collect();
    assert_eq!(what, [Changed::Parts(vec![StatePart::Surface])]);
    assert_eq!(rig.snapshot().lost_surface.as_deref(), Some("chat"));
}

/// The lines of the player layout `mine`.
const MINE: &[&str] = &["output", "tabs above main", "editor below main"];

/// A client with no surface and the configuration `configuration`.
fn with_none(configuration: GetClientConfigResponse) -> Rig {
    let setup = Setup {
        configuration: Some(configuration),
        ..setup()
    };
    let rig = Rig::with_surface(setup, Err(REFUSAL.to_owned()));
    rig.take();
    rig
}

#[test]
fn a_client_with_no_surface_chooses_no_layout() {
    let name = || "bare".to_owned();
    for command in [
        Command::LayoutUse(name()),
        Command::LayoutUseWorld(name()),
        Command::LayoutForget,
        Command::LayoutSave(name()),
        Command::LayoutNext,
        Command::PaneHide("tabs".to_owned()),
    ] {
        let rig = with_none(reply("1"));
        let before = rig.layout().lines();
        rig.run(command.clone());
        assert_eq!(rig.take().0, [], "{command:?}");
        assert_eq!(rig.layout().lines(), before, "{command:?}");
        assert_eq!(
            rig.notices(ARIA, Level::Warning),
            [format!(
                "this client runs no surface, so it chooses no layout: {REFUSAL}"
            )],
            "{command:?}"
        );
    }
}

#[test]
fn an_edit_of_a_built_in_layout_with_no_surface_goes_back() {
    let rig = with_none(reply("1"));
    let before = rig.layout();
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let changed = Layout::parse(MINE).expect("a layout");
    rig.core.show_edit(edit, changed, Vec::new());
    rig.core.end_edit(edit, true);
    assert_eq!(rig.take().0, []);
    assert_eq!(rig.layout(), before);
    assert_eq!(rig.notices(ARIA, Level::Warning).len(), 1);
}

#[test]
fn a_client_with_no_surface_saves_a_layout_of_the_player() {
    let rig = with_none(GetClientConfigResponse {
        layout_name: "mine".to_owned(),
        layout: plan(MINE, &[]).into(),
        ..reply("1")
    });
    rig.run(Command::PaneHide("tabs".to_owned()));
    assert_eq!(saved(&rig), ["mine"]);
    assert_eq!(rig.notices(ARIA, Level::Warning), [""; 0]);
}

#[test]
fn a_choice_goes_to_the_settings_of_the_surface() {
    let rig = Rig::new();
    rig.take();
    rig.run(Command::LayoutUse("bare".to_owned()));
    let expected = Effect::UseLayout {
        name: Some("bare".to_owned()),
        choice: chosen(mu_config::Choice::Default),
    };
    assert_eq!(rig.take().0, [expected]);
}
