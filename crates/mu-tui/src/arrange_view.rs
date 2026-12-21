//! The overlay of arrange mode: where each element of the mode is on the screen. The draw code
//! and the mouse code both read it, so a click acts on what the screen shows. No function here
//! draws.

use std::ops::Range;

use mu_config::KeyContext;
use mu_config::layout::{Area, Block, BlockId, Layout, Placed, Side, Solved};
use mu_config::theme::Part;
use unicode_width::UnicodeWidthStr;

use crate::arrange::{
    Arrange, Pick, Slot, addable, edge_cells, first_key, mark_of, pick_key, shown,
};
use crate::geometry::title_cells_of;
use crate::keymap::Keymap;
use crate::model::Model;
use crate::update::ArrangeAct;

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

/// A key name of a part of the last row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowKey {
    /// The name as the row shows it.
    pub text: String,
    /// What a click on the name runs.
    pub act: Option<ArrangeAct>,
    /// The columns of the name on the screen.
    pub columns: Range<u16>,
}

/// A part of the last row: its key names, joined with `/`, and a word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowPart {
    /// The key names.
    pub keys: Vec<RowKey>,
    /// The word after the key names.
    pub word: String,
    /// What a click on the part runs, for a part that names one entry.
    pub act: Option<ArrangeAct>,
    /// Whether the part stays on a screen that is too narrow for the row.
    pub keep: bool,
    /// The columns of the part on the screen.
    pub columns: Range<u16>,
}

/// The columns of `text` on the screen.
fn columns_of(text: &str) -> u16 {
    u16::try_from(text.width()).unwrap_or(u16::MAX)
}

impl RowPart {
    /// The text of the part.
    #[must_use]
    pub fn text(&self) -> String {
        let keys: Vec<&str> = self.keys.iter().map(|key| key.text.as_str()).collect();
        if keys.is_empty() {
            self.word.clone()
        } else {
            format!("{} {}", keys.join(KEY_GAP), self.word)
        }
    }

    /// The columns that the part takes.
    #[must_use]
    pub fn width(&self) -> u16 {
        columns_of(&self.text())
    }
}

/// The text between two parts of the last row.
pub const SEPARATOR: &str = " · ";

/// The text between two key names of a part.
pub const KEY_GAP: &str = "/";

/// The last row of arrange mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The label, which names the state. The row shows it with one space on each side.
    pub label: String,
    /// The part of the theme under the label: `arrange-row`, or the part of the pane of the
    /// picked block.
    pub label_part: Part,
    /// The parts that show, joined with [`SEPARATOR`].
    pub parts: Vec<RowPart>,
    /// The parts that the screen has no room for, in the order in which the fit dropped them.
    pub dropped: Vec<RowPart>,
    /// The reason of a refused change. The row shows it alone.
    pub reason: Option<String>,
}

/// The columns of a row with a label of `label` columns and `parts`.
fn row_width<'a>(label: u16, parts: impl IntoIterator<Item = &'a RowPart>) -> u16 {
    let separator = columns_of(SEPARATOR);
    let mut width = label.saturating_add(2);
    for (at, part) in parts.into_iter().enumerate() {
        let gap = if at == 0 { 1 } else { separator };
        width = width.saturating_add(gap).saturating_add(part.width());
    }
    width
}

impl Row {
    /// The text of the row.
    #[must_use]
    pub fn text(&self) -> String {
        if let Some(reason) = &self.reason {
            return format!(" {reason}");
        }
        let parts: Vec<String> = self.parts.iter().map(RowPart::text).collect();
        if parts.is_empty() {
            format!(" {} ", self.label)
        } else {
            format!(" {}  {}", self.label, parts.join(SEPARATOR))
        }
    }

    /// The columns that the row takes.
    #[must_use]
    pub fn width(&self) -> u16 {
        columns_of(&self.text())
    }

    /// The columns that the row takes with `part` more.
    #[must_use]
    pub fn width_with(&self, part: &RowPart) -> u16 {
        row_width(
            columns_of(&self.label),
            self.parts.iter().chain(std::iter::once(part)),
        )
    }

    /// The columns of the label, with the space on each side of it.
    #[must_use]
    pub fn label_columns(&self) -> Range<u16> {
        0..columns_of(&self.label).saturating_add(2)
    }
}

/// The part of the entries `entries`, each with what it runs: the first key of each entry, or
/// else its first wheel step, and then `word`. A plain `plus` shows as `+`. `None` if no entry
/// has a key or a wheel step.
fn part_of(
    keymap: &Keymap,
    entries: &[(&str, ArrangeAct)],
    word: &str,
    keep: bool,
) -> Option<RowPart> {
    let keys: Vec<RowKey> = entries
        .iter()
        .filter_map(|(entry, act)| {
            let name = first_key(keymap, entry)?;
            Some(RowKey {
                text: if name == "plus" { "+".to_owned() } else { name },
                act: Some(*act),
                columns: 0..0,
            })
        })
        .collect();
    let act = match entries {
        [(_, act)] => Some(*act),
        _ => None,
    };
    (!keys.is_empty()).then(|| RowPart {
        keys,
        word: word.to_owned(),
        act,
        keep,
        columns: 0..0,
    })
}

/// A part that runs nothing: `name` in the place of a key name, and then `word`.
fn note(name: &str, word: &str) -> RowPart {
    RowPart {
        keys: vec![RowKey {
            text: name.to_owned(),
            act: None,
            columns: 0..0,
        }],
        word: word.to_owned(),
        act: None,
        keep: false,
        columns: 0..0,
    }
}

/// The entries that move the pick, in the order of the keys `h`, `j`, `k` and `l`.
const MOVES: [(&str, ArrangeAct); 4] = [
    ("arrange-left", ArrangeAct::Place(Side::Left)),
    ("arrange-below", ArrangeAct::Place(Side::Below)),
    ("arrange-above", ArrangeAct::Place(Side::Above)),
    ("arrange-right", ArrangeAct::Place(Side::Right)),
];

/// The part of `arrange-cancel` with `word`, which says what the entry does now.
fn cancel_part(keymap: &Keymap, word: &str) -> Option<RowPart> {
    part_of(
        keymap,
        &[("arrange-cancel", ArrangeAct::Cancel)],
        word,
        true,
    )
}

/// The mark and the name of a block, as a label shows them.
fn named(mark: Option<String>, name: &str) -> String {
    mark.map_or_else(|| name.to_owned(), |mark| format!("{mark} {name}"))
}

/// The label and the parts of the last row for the state of `scene`, before the fit. `order`
/// holds the blocks of the screen in the order of their slots.
fn row_parts(scene: &Scene, order: &[Block]) -> (String, Vec<Option<RowPart>>) {
    let (mode, keymap) = (scene.mode, scene.keymap);
    let mark = |id: &BlockId| mark_of(order, id, keymap);
    if mode.adding() {
        let blocks = addable(scene.layout).into_iter().enumerate();
        let mut parts: Vec<Option<RowPart>> = blocks
            .map(|(at, (kind, _))| {
                let slot = Slot::at(order.len() + at)?;
                let act = Some(ArrangeAct::Pick(slot));
                let key = pick_key(keymap, slot).map(|key| RowKey {
                    text: key.to_uppercase(),
                    act,
                    columns: 0..0,
                });
                Some(RowPart {
                    keys: key.into_iter().collect(),
                    word: kind.name().to_owned(),
                    act,
                    keep: false,
                    columns: 0..0,
                })
            })
            .collect();
        parts.push(cancel_part(keymap, "cancel"));
        return ("ADD".to_owned(), parts);
    }
    let Some(pick) = mode.picked() else {
        let marked = Slot::all().any(|slot| pick_key(keymap, slot).is_some());
        let unmarked = (0..order.len())
            .filter_map(Slot::at)
            .find(|slot| pick_key(keymap, *slot).is_none());
        let undo = [("editor-undo", ArrangeAct::Undo)];
        let parts = vec![
            marked.then(|| note("mark", "pick")),
            unmarked.map(|slot| note(&slot.entry(), "no key")),
            part_of(keymap, &[("arrange-add", ArrangeAct::Add)], "add", false),
            mode.undoes()
                .then(|| part_of(keymap, &undo, "undo", false))
                .flatten(),
            part_of(keymap, &[("arrange-save", ArrangeAct::Save)], "save", true),
            cancel_part(keymap, "cancel"),
        ];
        return ("ARRANGE".to_owned(), parts);
    };
    let picked = match pick {
        Pick::Shown(id) => named(mark(id), id.as_str()),
        Pick::New(kind, id) => {
            let at = addable(scene.layout).iter().position(|(_, new)| new == id);
            let slot = at.and_then(|at| Slot::at(order.len() + at));
            let mark = slot.and_then(|slot| pick_key(keymap, slot));
            named(mark.map(|mark| mark.to_uppercase()), kind.name())
        }
    };
    let onto = Some(note("mark", "onto"));
    let drop = cancel_part(keymap, "drop");
    if let Some(second) = mode.second() {
        let label = format!("{picked} → {}", named(mark(second), second.as_str()));
        let stack = [("arrange-stack", ArrangeAct::Stack)];
        let parts = vec![
            part_of(keymap, &MOVES, "side", false),
            part_of(keymap, &stack, "stack", false),
            drop,
        ];
        return (label, parts);
    }
    let parts = match pick {
        Pick::New(..) => vec![onto, drop],
        Pick::Shown(_) => {
            let sizes = [
                ("arrange-shrink", ArrangeAct::Shrink),
                ("arrange-grow", ArrangeAct::Grow),
            ];
            vec![
                part_of(keymap, &MOVES, "move", false),
                onto,
                part_of(keymap, &sizes, "size", false),
                part_of(keymap, &[("arrange-hide", ArrangeAct::Hide)], "hide", false),
                drop,
            ]
        }
    };
    (picked, parts)
}

/// The last row of `scene`. `label_part` is the part of the theme under its label. While the
/// row is wider than the screen, the fit drops the last part that can go.
fn row_of(scene: &Scene, order: &[Block], label_part: Part) -> Row {
    if let Some(reason) = scene.mode.message() {
        return Row {
            label: String::new(),
            label_part: Part::ArrangeRow,
            parts: Vec::new(),
            dropped: Vec::new(),
            reason: Some(reason.to_owned()),
        };
    }
    let (label, parts) = row_parts(scene, order);
    let mut parts: Vec<RowPart> = parts.into_iter().flatten().collect();
    let label_width = columns_of(&label);
    let mut dropped = Vec::new();
    while row_width(label_width, &parts) > scene.width {
        let Some(last) = parts.iter().rposition(|part| !part.keep) else {
            break;
        };
        dropped.push(parts.remove(last));
    }
    let mut column = label_width.saturating_add(2);
    for (at, part) in parts.iter_mut().enumerate() {
        let gap = if at == 0 { 1 } else { columns_of(SEPARATOR) };
        let start = column.saturating_add(gap);
        let mut at_key = start;
        for key in &mut part.keys {
            let end = at_key.saturating_add(columns_of(&key.text));
            key.columns = at_key..end;
            at_key = end.saturating_add(columns_of(KEY_GAP));
        }
        column = start.saturating_add(part.width());
        part.columns = start..column;
    }
    Row {
        label,
        label_part,
        parts,
        dropped,
        reason: None,
    }
}

/// Each element of arrange mode on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overlay {
    /// The panes, in the order of the pick slots of their first blocks.
    pub panes: Vec<PaneView>,
    /// The last row.
    pub row: Row,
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
    /// The columns of the screen.
    pub(crate) width: u16,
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
    let panes: Vec<PaneView> = placed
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
    let label_part = panes
        .iter()
        .find(|pane| pane.state == PaneState::Picked)
        .map_or(Part::ArrangeRow, |pane| pane.part);
    let row = row_of(scene, &order, label_part);
    Overlay { panes, row }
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
        width: model.screen.unwrap_or_default().0,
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
