//! The writes of the layouts: the saves and the choices that go to the server one after the other,
//! and the calls for the configuration that must wait for them.

use std::collections::VecDeque;

use mu_client::LayoutVersion;
use mu_config::LayoutName;
use mu_config::layout::Layout;

use crate::input::SurfaceChoice;
use crate::state::renames::Rename;

/// A write of a layout, in the order in which the user made it.
#[derive(Clone, Debug)]
pub(crate) enum Write {
    /// A save of a layout.
    Save(Save),
    /// A choice of a layout: the name, or none to remove the entry, and the choice that takes it.
    Use {
        name: Option<String>,
        choice: SurfaceChoice,
    },
}

/// What a save says about the change that it saves.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SaveFrom {
    /// The name of the layout that was on the screen.
    started_from: String,
    /// The renames of blocks, each chain still in its steps.
    renames: Vec<Rename>,
}

impl SaveFrom {
    pub(crate) const fn new(started_from: String, renames: Vec<Rename>) -> Self {
        Self {
            started_from,
            renames,
        }
    }

    /// The name of the layout that was on the screen.
    pub(crate) fn started_from(&self) -> &str {
        &self.started_from
    }

    /// The renames of blocks, in their order.
    pub(crate) fn renames(&self) -> &[Rename] {
        &self.renames
    }
}

/// A save of a layout.
#[derive(Clone, Debug)]
pub(crate) struct Save {
    name: LayoutName,
    layout: Layout,
    then: Option<SurfaceChoice>,
    start: Start,
    from: SaveFrom,
}

impl Save {
    /// The name of the layout file.
    pub(crate) fn name(&self) -> &str {
        self.name.as_str()
    }

    /// The content of the file.
    pub(crate) const fn layout(&self) -> &Layout {
        &self.layout
    }

    /// The choice that then names the layout, or none if the layers stay as they are.
    pub(crate) const fn then(&self) -> Option<&SurfaceChoice> {
        self.then.as_ref()
    }

    /// The renames that the save carries.
    pub(crate) const fn from(&self) -> &SaveFrom {
        &self.from
    }

    /// What the change started from.
    pub(crate) const fn start(&self) -> &Start {
        &self.start
    }
}

/// What the change of a save started from. The core records it at the change, because the screen
/// can show another layout when the save goes out or when its result comes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Start {
    /// The layout on the screen, which had the name of the save.
    Shown,
    /// A layout with another name. The save makes a new layout, or replaces the version that the
    /// user confirmed.
    New { replaces: Option<LayoutVersion> },
}

/// A save that the server refused because its name is taken. The same save again confirms it.
#[derive(Clone, Debug)]
struct Refused {
    name: LayoutName,
    layout: Layout,
    then: Option<SurfaceChoice>,
    /// The version that the user was warned about.
    existing: LayoutVersion,
}

/// The writes of the layouts. At most one is with the server.
#[derive(Debug, Default)]
pub(crate) struct LayoutWrites {
    /// The write that is with the server.
    out: Option<Write>,
    /// The writes that wait, the oldest first.
    waiting: VecDeque<Write>,
    /// The save that waits for a confirmation.
    refused: Option<Refused>,
    /// The count of the calls for the configuration that are with the server.
    asked: usize,
    /// Whether each of those calls began before the last write, or for the surface that the client
    /// ran before. While it is true, no new call begins.
    old: bool,
    /// Whether a write went out, or the client got another surface, since the last call for the
    /// configuration.
    wants: bool,
}

impl LayoutWrites {
    /// Adds a save of `layout` under `name`, behind the writes that wait. `shown` says whether the
    /// layout on the screen has that name.
    pub(crate) fn save(
        &mut self,
        name: LayoutName,
        layout: Layout,
        then: Option<SurfaceChoice>,
        shown: bool,
        from: SaveFrom,
    ) {
        let confirmed = self
            .refused
            .take()
            .filter(|last| last.name == name && last.layout == layout && last.then == then);
        let start = if shown {
            Start::Shown
        } else {
            Start::New {
                replaces: confirmed.map(|last| last.existing),
            }
        };
        self.waiting.push_back(Write::Save(Save {
            name,
            layout,
            then,
            start,
            from,
        }));
    }

    /// The count of the renames of the layout `started_from` that a write holds.
    pub(crate) fn renames_of(&self, started_from: &str) -> usize {
        let writes = self.out.iter().chain(&self.waiting);
        writes
            .filter_map(|write| match write {
                Write::Save(save) if save.from.started_from == started_from => {
                    Some(save.from.renames.len())
                }
                _ => None,
            })
            .sum()
    }

    /// Adds a choice of a layout, behind the writes that wait.
    pub(crate) fn choose(&mut self, name: Option<String>, choice: SurfaceChoice) {
        self.refused = None;
        self.waiting.push_back(Write::Use { name, choice });
    }

    /// The next write, which goes to the server now. None while one is there. Each call for the
    /// configuration that is out began before this write.
    pub(crate) fn release(&mut self) -> Option<&Write> {
        if self.out.is_some() {
            return None;
        }
        self.out = Some(self.waiting.pop_front()?);
        self.outdate();
        self.out.as_ref()
    }

    /// Makes each call for the configuration that is out an old one, so that its reply does not
    /// count and the core must ask again.
    pub(crate) fn outdate(&mut self) {
        self.old = self.asked > 0;
        self.wants = true;
    }

    /// Takes the end of the write that is with the server.
    pub(crate) fn ended(&mut self) -> Option<Write> {
        self.out.take()
    }

    /// Drops each save that waits. The choices stay, because a choice names no content.
    pub(crate) fn drop_saves(&mut self) {
        self.waiting
            .retain(|write| matches!(write, Write::Use { .. }));
    }

    /// Keeps `save`, whose name the layout with the version `existing` has, so that the same save
    /// again replaces that version. Only a save that started from a layout with another name
    /// ([`Start::New`]) can be confirmed. A choice that waits comes between the two saves, so with
    /// one it keeps nothing.
    pub(crate) fn await_confirmation(&mut self, save: Save, existing: LayoutVersion) {
        let chosen = |write: &Write| matches!(write, Write::Use { .. });
        if save.start == Start::Shown || self.waiting.iter().any(chosen) {
            return;
        }
        self.refused = Some(Refused {
            name: save.name,
            layout: save.layout,
            then: save.then,
            existing,
        });
    }

    /// Whether no configuration applies now: a write runs or waits, or a call for the
    /// configuration from before the last write or for another surface is out.
    pub(crate) fn holds(&self) -> bool {
        self.out.is_some() || !self.waiting.is_empty() || self.old
    }

    /// Counts a call for the configuration, unless something holds the configuration. The result
    /// is whether the call goes to the server now.
    #[must_use]
    pub(crate) fn ask(&mut self) -> bool {
        if self.holds() {
            return false;
        }
        self.asked += 1;
        self.wants = false;
        true
    }

    /// Takes the end of a call for the configuration. The result is whether its reply counts: no
    /// write went out after the call, none waits, and the client still runs the same surface.
    pub(crate) fn answered(&mut self) -> bool {
        let counts = !self.holds();
        self.asked = self.asked.saturating_sub(1);
        self.old &= self.asked > 0;
        counts
    }

    /// Whether the core must ask for the configuration now: since the last call, a write went out or
    /// the client got another surface, and nothing holds the configuration any more.
    pub(crate) fn must_ask(&self) -> bool {
        self.wants && !self.holds()
    }
}

#[cfg(test)]
mod tests {
    use mu_client::SurfaceId;
    use mu_config::Choice;

    use super::*;

    /// A save of the layout `mine`, after it went to the server and its write ended.
    fn sent(writes: &mut LayoutWrites, shown: bool) -> Save {
        let name = LayoutName::new("mine").expect("a layout name");
        let layout = Layout::parse(&["output", "editor below main"]).expect("a layout");
        writes.save(name, layout, None, shown, SaveFrom::default());
        writes.release();
        match writes.ended() {
            Some(Write::Save(save)) => save,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_save_from_the_screen_awaits_no_confirmation() {
        let mut writes = LayoutWrites::default();
        let shown = sent(&mut writes, true);
        let version = LayoutVersion::named("v1".to_owned()).expect("a version");
        writes.await_confirmation(shown, version);

        let again = sent(&mut writes, false);

        assert_eq!(again.start(), &Start::New { replaces: None });
    }

    #[test]
    fn no_call_for_the_configuration_begins_while_an_older_one_is_out() {
        let mut writes = LayoutWrites::default();
        assert!(writes.ask());
        writes.choose(
            None,
            SurfaceChoice {
                surface: SurfaceId::parse("01ARZ3NDEKTSV4RRFFQ69G5FAV").expect("an id"),
                choice: Choice::Default,
            },
        );
        writes.release();
        writes.ended();

        assert!(!writes.ask());

        writes.answered();
        assert!(writes.ask());
    }
}
