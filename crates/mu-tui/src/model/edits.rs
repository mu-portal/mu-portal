//! The edits on the screen: arrange mode, the drag of a border, the press of the mouse on a pane
//! or on a world tab, the cell of the mouse, and the edit that a small screen ended.

use mu_config::layout::{Border, Dir, Layout};
use mu_model::WorldId;

use super::PaneId;
use crate::arrange::Arrange;

/// An edit of the layout that ended with no save.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Ended {
    /// No edit was on.
    #[default]
    Nothing,
    /// A drag of a border that had moved.
    Drag,
    /// Arrange mode.
    Arrange,
}

/// The drag of a border between two panes.
#[derive(Clone, Debug)]
pub(crate) struct Drag {
    /// The layout at the press. Each report of the mouse resizes this layout, so the result
    /// does not drift.
    from: Layout,
    /// The border. A press on a title row with no border above it has none, and can only be a
    /// click.
    border: Option<Border>,
    /// The column and the row of the press.
    pressed: (u16, u16),
    /// Whether the mouse left the line of the press, also if the layout rules refused the move.
    moved: bool,
    /// The reason that the layout rules refused the last report of the drag.
    refused: Option<String>,
}

impl Drag {
    /// The border that the drag moves, with its line at the press. A click has none.
    pub(crate) const fn border(&self) -> Option<&Border> {
        self.border.as_ref()
    }

    /// The layout at the press.
    pub(crate) const fn from(&self) -> &Layout {
        &self.from
    }

    /// Whether the mouse left the line of the press.
    pub(crate) const fn moved(&self) -> bool {
        self.moved
    }

    /// Moves the border with the mouse at the cell, and gives the new layout. A cell that moves
    /// nothing gives none, and so does a size that the layout rules refuse.
    pub(crate) fn move_to(&mut self, column: u16, row: u16) -> Option<Layout> {
        let border = self.border.as_ref()?;
        let (at, from, line) = match border.dir {
            Dir::Columns => (column, self.pressed.0, border.line.x),
            Dir::Rows => (row, self.pressed.1, border.line.y),
        };
        if at == from && !self.moved {
            return None;
        }
        // The rule keeps its offset from the cell of the press.
        let at = (i32::from(line) + i32::from(at) - i32::from(from)).max(0);
        let at = u16::try_from(at).unwrap_or(u16::MAX);
        let resized = self
            .from
            .resize_border(&border.owner, border.cells_at(at), border.total);
        self.moved = true;
        // A resize changes one line of the plan, so mu never writes the plan again here.
        match resized {
            Ok(changed) => {
                self.refused = None;
                Some(changed.layout)
            }
            Err(error) => {
                self.refused = Some(error.to_string());
                None
            }
        }
    }
}

/// What the release of a drag is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Release {
    /// The mouse did not move the border, so this is a click at the column and the row.
    Click(u16, u16),
    /// The drag moved the border. If it ended on the layout of its start, a border that the layout
    /// rules do not let move gives the reason.
    Moved(Option<String>),
}

/// The edits of the layout, and the state of the mouse.
#[derive(Debug, Default)]
pub(crate) struct Edits {
    /// The state of arrange mode, while the mode is on.
    arrange: Option<Arrange>,
    /// The drag of a border, from its press to its release.
    drag: Option<Drag>,
    /// The cell of the last report of the mouse, as column and row.
    hover: Option<(u16, u16)>,
    /// The pane that took the last press of the mouse, for its drag and its release.
    pressed_pane: Option<PaneId>,
    /// The world whose tab took the last press of the mouse, for its release.
    pressed_tab: Option<WorldId>,
    /// The edit that a screen under the minimum ended, to say at the next frame that is big
    /// enough.
    ended_small: Ended,
}

impl Edits {
    /// Starts arrange mode on `layout`, the layout on the screen.
    pub(crate) fn start_arrange(&mut self, layout: Layout) {
        self.arrange = Some(Arrange::new(layout));
    }

    /// The state of arrange mode, while the mode is on.
    pub(crate) const fn arrange(&self) -> Option<&Arrange> {
        self.arrange.as_ref()
    }

    /// The state of arrange mode, for a step of it. [`Arrange`] holds the rules of the steps.
    pub(crate) const fn arrange_mut(&mut self) -> Option<&mut Arrange> {
        self.arrange.as_mut()
    }

    /// Ends arrange mode alone, and gives its state.
    pub(crate) const fn take_arrange(&mut self) -> Option<Arrange> {
        self.arrange.take()
    }

    /// Ends arrange mode and the drag of a border. The result is what ended. A press that moved no
    /// border is no edit.
    pub(crate) fn end(&mut self) -> Ended {
        let drag = self.drag.take().filter(Drag::moved);
        match (self.arrange.take(), drag) {
            (Some(_), _) => Ended::Arrange,
            (None, Some(_)) => Ended::Drag,
            (None, None) => Ended::Nothing,
        }
    }

    /// Forgets a press on a border that moved nothing.
    pub(crate) fn forget_still_drag(&mut self) {
        self.drag = self.drag.take().filter(Drag::moved);
    }

    /// Records the cell of a report of the mouse.
    pub(crate) const fn hover_at(&mut self, column: u16, row: u16) {
        self.hover = Some((column, row));
    }

    /// The cell of the last report of the mouse, as column and row.
    pub(crate) const fn hover(&self) -> Option<(u16, u16)> {
        self.hover
    }

    /// Forgets the press before a new one: its drag, its pane and its world tab.
    pub(crate) fn forget_press(&mut self) {
        self.drag = None;
        self.pressed_pane = None;
        self.pressed_tab = None;
    }

    /// Starts a drag of `border` on `layout` by a press at the cell, so the press is on no pane.
    /// With no border, the press can only be a click.
    pub(crate) fn start_drag(
        &mut self,
        layout: Layout,
        border: Option<Border>,
        column: u16,
        row: u16,
    ) {
        self.pressed_pane = None;
        self.drag = Some(Drag {
            from: layout,
            border,
            pressed: (column, row),
            moved: false,
            refused: None,
        });
    }

    /// The drag of a border, from its press to its release.
    pub(crate) const fn drag(&self) -> Option<&Drag> {
        self.drag.as_ref()
    }

    /// The drag, for a move of the mouse.
    pub(crate) const fn drag_mut(&mut self) -> Option<&mut Drag> {
        self.drag.as_mut()
    }

    /// Ends the drag at the release of the button, with `layout` on the screen. `None` if no drag
    /// was on.
    pub(crate) fn release(&mut self, layout: &Layout) -> Option<Release> {
        let drag = self.drag.take()?;
        Some(if drag.moved {
            Release::Moved(drag.refused.filter(|_| *layout == drag.from))
        } else {
            Release::Click(drag.pressed.0, drag.pressed.1)
        })
    }

    /// Takes `pane` as the pane of the press, so the press is on no border.
    pub(crate) fn press_pane(&mut self, pane: PaneId) {
        self.drag = None;
        self.pressed_pane = Some(pane);
    }

    /// The pane that took the press, until the release.
    pub(crate) const fn pressed_pane(&self) -> Option<PaneId> {
        self.pressed_pane
    }

    /// Ends the press on a pane, and gives that pane.
    pub(crate) const fn take_pressed_pane(&mut self) -> Option<PaneId> {
        self.pressed_pane.take()
    }

    /// Keeps `world` as the world whose tab took the press.
    pub(crate) const fn press_tab(&mut self, world: WorldId) {
        self.pressed_tab = Some(world);
    }

    /// Ends the press on a world tab, and gives its world.
    pub(crate) const fn take_pressed_tab(&mut self) -> Option<WorldId> {
        self.pressed_tab.take()
    }

    /// Keeps the press on the tab of the world `from` as a press on the tab of `to`, after a move
    /// of that world to another id.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        if self.pressed_tab == Some(from) {
            self.pressed_tab = Some(to);
        }
    }

    /// Keeps `ended`, the edit that a screen under the minimum ended, for
    /// [`Self::take_ended_small`].
    pub(crate) const fn keep_ended_small(&mut self, ended: Ended) {
        self.ended_small = ended;
    }

    /// The edit that a screen under the minimum ended, once.
    pub(crate) fn take_ended_small(&mut self) -> Ended {
        std::mem::take(&mut self.ended_small)
    }
}
