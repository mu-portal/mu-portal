//! The overlay of arrange mode: where each element of the mode is on the screen. The draw code
//! and the mouse code both read it, so a click acts on what the screen shows. No function here
//! draws.

use mu_config::KeyContext;
use mu_config::layout::{Area, BlockId, Layout, Placed, Side, Solved};
use mu_config::theme::Part;
use unicode_width::UnicodeWidthStr;

use crate::arrange::{Arrange, Pick, edge_cells, mark_of, shown};
use crate::geometry::title_cells_of;
use crate::keymap::Keymap;
use crate::model::Model;

/// The lines of the frame of a pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameKind {
    /// A pane with no state.
    Light,
    /// The pane of the picked block.
    Heavy,
    /// The pane of the second block.
    Double,
}

/// What the mode holds of a pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneState {
    /// Nothing.
    Plain,
    /// The picked block.
    Picked,
    /// The second block, and not the picked block.
    Second,
}

/// The form of the mark of a pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Each character is [`LARGE`] cells.
    Large,
    /// The mark in one row, with one cell on each side.
    Badge,
}

/// The columns and the rows of one character of a large mark.
pub const LARGE: (u16, u16) = (8, 4);

/// The least rows of a pane that shows a large mark.
const LARGE_ROWS: u16 = 6;

/// The columns that a pane with a large mark has more than the mark.
const LARGE_MARGIN: u16 = 4;

/// The least rows and columns of a pane with a frame.
const FRAME: (u16, u16) = (3, 5);

/// The mark of a block on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The name of the key in uppercase.
    pub text: String,
    /// The cells of the mark. A badge wider than its pane ends at the edge of the pane.
    pub area: Area,
    /// The form.
    pub form: Form,
}

/// A pane in arrange mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneView {
    /// The rectangle of the pane, its title row included.
    pub area: Area,
    /// The rectangle below the title row, which holds each element of the overlay but the marks
    /// of the title row.
    pub inner: Area,
    /// The part of the theme that gives the pane its color.
    pub part: Part,
    /// The frame over the outer cells of `inner`, if the pane has room for one.
    pub frame: Option<FrameKind>,
    /// What the mode holds of the pane.
    pub state: PaneState,
    /// The mark of the block in front.
    pub mark: Option<Mark>,
    /// The mark of each block of a stack, in the title row.
    pub titles: Vec<Mark>,
}

impl PaneView {
    /// Whether the overlay draws an element of its own in the cell, so the text there is not
    /// dim.
    #[must_use]
    pub fn covers(&self, x: u16, y: u16) -> bool {
        let inner = self.inner;
        let on_frame = self.frame.is_some()
            && inner.holds(x, y)
            && (x == inner.x
                || y == inner.y
                || x + 1 == inner.x + inner.width
                || y + 1 == inner.y + inner.height);
        on_frame || self.mark.as_ref().is_some_and(|mark| mark.area.holds(x, y))
    }
}

/// Each element of arrange mode on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overlay {
    /// The panes, in the order of the pick slots of their first blocks.
    pub panes: Vec<PaneView>,
}

/// Whether at most one cell lies between the two areas in a row or in a column.
fn touches(one: Area, other: Area) -> bool {
    Side::ALL
        .into_iter()
        .any(|side| edge_cells(one, other, side) > 0)
}

/// The part of each area, for panes in the order of their slots. A pane takes the part of its
/// turn. If a pane that touches it and comes before it has that part, it takes the next part in
/// turn that no such pane has. With none free, it keeps the part of its turn.
#[must_use]
pub fn parts_of(areas: &[Area]) -> Vec<Part> {
    let count = Part::ARRANGE_PANES.len();
    let mut taken: Vec<usize> = Vec::with_capacity(areas.len());
    for (at, area) in areas.iter().enumerate() {
        let turn = at % count;
        let near: Vec<usize> = areas
            .iter()
            .zip(&taken)
            .filter(|(other, _)| touches(*area, **other))
            .map(|(_, part)| *part)
            .collect();
        let free = (0..count)
            .map(|step| (turn + step) % count)
            .find(|part| !near.contains(part));
        taken.push(free.unwrap_or(turn));
    }
    taken
        .into_iter()
        .map(|part| Part::ARRANGE_PANES[part])
        .collect()
}

/// The area of `width` columns and `height` rows in the center of `inner`. An odd free cell is
/// right of it or below it.
const fn centered(inner: Area, width: u16, height: u16) -> Area {
    Area {
        x: inner.x + inner.width.saturating_sub(width) / 2,
        y: inner.y + inner.height.saturating_sub(height) / 2,
        width,
        height,
    }
}

/// The mark `text` in the center of `inner`. It is large in a pane with a frame and the room,
/// for a mark of printable ASCII characters. Else it is a badge.
fn mark_in(inner: Area, framed: bool, text: String) -> Option<Mark> {
    if inner.width == 0 || inner.height == 0 || text.is_empty() {
        return None;
    }
    let ascii = text
        .chars()
        .all(|each| each == ' ' || each.is_ascii_graphic());
    let large = u16::try_from(text.chars().count())
        .unwrap_or(u16::MAX)
        .saturating_mul(LARGE.0);
    if framed
        && ascii
        && inner.height >= LARGE_ROWS
        && inner.width >= large.saturating_add(LARGE_MARGIN)
    {
        return Some(Mark {
            text,
            area: centered(inner, large, LARGE.1),
            form: Form::Large,
        });
    }
    let badge = u16::try_from(text.width())
        .unwrap_or(u16::MAX)
        .saturating_add(2)
        .min(inner.width);
    Some(Mark {
        text,
        area: centered(inner, badge, 1),
        form: Form::Badge,
    })
}

/// The area of `pane` below its title row.
const fn inner_of(pane: &Placed) -> Area {
    crate::view::content(pane)
}

/// What the overlay is built from.
pub(crate) struct Scene<'a> {
    /// The rectangle of each pane.
    pub(crate) solved: &'a Solved,
    /// The layout on the screen.
    pub(crate) layout: &'a Layout,
    /// The state of the mode.
    pub(crate) mode: &'a Arrange,
    /// The arrange keymap.
    pub(crate) keymap: &'a Keymap,
    /// The block in front of a pane.
    pub(crate) front: &'a dyn Fn(&Placed) -> Option<BlockId>,
}

/// The overlay of `scene`.
pub(crate) fn build(scene: &Scene) -> Overlay {
    let order = shown(scene.layout);
    let slot = |pane: &Placed| {
        let first = pane.blocks.first()?;
        order.iter().position(|block| block.id == first.id)
    };
    let mut placed: Vec<&Placed> = scene.solved.panes.iter().collect();
    placed.sort_by_key(|pane| slot(pane));
    let areas: Vec<Area> = placed.iter().map(|pane| pane.area).collect();
    let picked = match scene.mode.picked() {
        Some(Pick::Shown(id)) => Some(id),
        _ => None,
    };
    let panes = placed
        .iter()
        .zip(parts_of(&areas))
        .map(|(pane, part)| {
            let holds = |id: Option<&BlockId>| {
                id.is_some_and(|id| pane.blocks.iter().any(|block| &block.id == id))
            };
            let state = if holds(picked) {
                PaneState::Picked
            } else if holds(scene.mode.second()) {
                PaneState::Second
            } else {
                PaneState::Plain
            };
            let inner = inner_of(pane);
            let framed = inner.height >= FRAME.0 && inner.width >= FRAME.1;
            let front = (scene.front)(pane);
            let mark = front
                .as_ref()
                .and_then(|id| mark_of(&order, id, scene.keymap))
                .and_then(|text| mark_in(inner, framed, text));
            let titles = if pane.title && pane.blocks.len() > 1 {
                title_cells_of(pane, front.as_ref(), &|id| {
                    mark_of(&order, id, scene.keymap)
                })
                .into_iter()
                .filter_map(|cell| {
                    let text = cell.mark?;
                    let end = pane.area.x.saturating_add(pane.area.width);
                    let width = u16::try_from(text.width())
                        .unwrap_or(u16::MAX)
                        .min(end.saturating_sub(cell.columns.start));
                    (width > 0).then_some(Mark {
                        text,
                        area: Area {
                            x: cell.columns.start,
                            y: pane.area.y,
                            width,
                            height: 1,
                        },
                        form: Form::Badge,
                    })
                })
                .collect()
            } else {
                Vec::new()
            };
            PaneView {
                area: pane.area,
                inner,
                part,
                frame: framed.then_some(match state {
                    PaneState::Picked => FrameKind::Heavy,
                    PaneState::Second => FrameKind::Double,
                    PaneState::Plain => FrameKind::Light,
                }),
                state,
                mark,
                titles,
            }
        })
        .collect();
    Overlay { panes }
}

/// The overlay of arrange mode on the screen of the last frame, or `None` while the mode is
/// off.
#[must_use]
pub fn overlay(model: &Model) -> Option<Overlay> {
    let mode = model.edits.arrange()?;
    let solved = crate::geometry::solved_now(model);
    Some(build(&Scene {
        solved: &solved,
        layout: model.layout(),
        mode,
        keymap: model.keys.keymap(KeyContext::Arrange),
        front: &|pane| crate::geometry::front(model, pane).map(|block| block.id.clone()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_color_wraps_to_the_first() {
        // Two columns of six areas, with one cell between two areas.
        let areas: Vec<Area> = (0..12u16)
            .map(|at| Area {
                x: (at / 6) * 11,
                y: (at % 6) * 4,
                width: 10,
                height: 3,
            })
            .collect();
        let parts = parts_of(&areas);
        assert_eq!(
            (parts[0], parts[5], parts[6], parts[11]),
            (
                Part::ArrangePane1,
                Part::ArrangePane6,
                Part::ArrangePane2,
                Part::ArrangePane1
            )
        );
    }
}
