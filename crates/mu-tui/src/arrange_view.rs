//! The overlay of arrange mode: where each element of the mode is on the screen. The draw code
//! and the mouse code both read it, so a click acts on what the screen shows. No function here
//! draws.

use std::ops::Range;

use mu_config::KeyContext;
use mu_config::layout::{Area, Block, BlockKind, BlockName, Layout, Place, Placed, Side, Solved};
use mu_config::theme::Part;
use unicode_width::UnicodeWidthStr;

use crate::arrange::{
    Arrange, Drop, Pick, Slot, addable, drop_area, edge_cells, mark_of, neighbor, pick_key, shown,
};
use crate::geometry::{content, title_cells_of};
use crate::keymap::{Keymap, first_key};
use crate::model::Model;
use crate::text_row::ELLIPSIS;
use crate::update::ArrangeAct;
use crate::width::Profile;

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
    /// The mark in one row. The badge in the center of a pane has one cell on each side, and a
    /// mark of a title row has none.
    Badge,
}

/// The columns and the rows of one character of a large mark.
pub const LARGE: (u16, u16) = (8, 4);

/// The least rows below the title row of a pane that shows a large mark.
const LARGE_ROWS: u16 = 6;

/// The columns that a pane with a large mark has more than the mark.
const LARGE_MARGIN: u16 = 4;

/// The least rows and columns below the title row of a pane with a frame.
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
    /// Whether the mark is the one of the picked block.
    pub picked: bool,
    /// Whether the mark is the one of the second block.
    pub second: bool,
}

/// What a touch point does with the picked block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointKind {
    /// It places the block on this side.
    Arrow(Side),
    /// It stacks the block with the block of the pane.
    Stack,
}

impl PointKind {
    /// The character of the point.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Arrow(Side::Above) => "▲",
            Self::Arrow(Side::Below) => "▼",
            Self::Arrow(Side::Left) => "◀",
            Self::Arrow(Side::Right) => "▶",
            Self::Stack => "◆",
        }
    }
}

/// A touch point: one cell that a click runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    /// What the point does.
    pub kind: PointKind,
    /// The column and the row of the cell of the point.
    pub cell: (u16, u16),
    /// The columns of the cells in the row of the point where a click runs it: its own cell, and
    /// each cell beside it in the pane that is beside no other point.
    pub hit: Vec<u16>,
    /// Whether the mouse is on a hit cell, with no button down.
    pub lit: bool,
    /// The cells where the picked block lands.
    pub landing: Area,
    /// Where a click puts the picked block.
    pub place: Place,
}

/// The least columns of a pane with no frame that shows arrows.
const ARROWS_COLUMNS: u16 = 18;

/// A row of a pane that lists the streams that the picked output shows or leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRow {
    /// The text, with a space on each side if the pane has the columns. A list that is too wide
    /// ends with `…`.
    pub text: String,
    /// The cells of the text, one row.
    pub area: Area,
}

/// A pane in arrange mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneView {
    /// The blocks of the pane, the first block of its stack first.
    pub blocks: Vec<BlockName>,
    /// The block in front.
    pub front: Option<BlockName>,
    /// Each block of the title row, with the columns of its mark and its name. A pane with no
    /// title row has none.
    pub names: Vec<(BlockName, Range<u16>)>,
    /// The touch points, while a block is picked.
    pub points: Vec<Point>,
    /// The rectangle of the pane, its title row included.
    pub area: Area,
    /// The rectangle below the title row, which holds each element of the overlay but the marks
    /// of the title row.
    pub inner: Area,
    /// The part of the first row of `area`, if that row is a pane tab row, the world tab row or a
    /// statusline.
    pub row: Option<Part>,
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
    /// The rows `shows` and `omits` of a picked output, below the mark, or from the middle of a
    /// pane with no mark.
    pub lists: Vec<ListRow>,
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
        on_frame
            || self.mark.as_ref().is_some_and(|mark| mark.area.holds(x, y))
            || self.points.iter().any(|point| point.cell == (x, y))
            || self.lists.iter().any(|row| row.area.holds(x, y))
    }

    /// Whether the cell is in the title row of the pane.
    fn title_holds(&self, column: u16, row: u16) -> bool {
        self.inner.y > self.area.y && row == self.area.y && self.area.holds(column, row)
    }
}

/// What a cell of the screen holds in arrange mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hit {
    /// A hit cell of a touch point.
    Point {
        /// The first block of the pane of the point.
        pane: BlockName,
        /// What the point does.
        kind: PointKind,
        /// Where the point puts the picked block.
        place: Place,
    },
    /// The last row, and what its part or its key name in the cell runs.
    Row(Option<ArrangeAct>),
    /// The row of the streams that no pane shows.
    Unshown,
    /// A title row.
    Title {
        /// The first block of the pane.
        pane: BlockName,
        /// The block whose mark or name is in the cell.
        block: Option<BlockName>,
    },
    /// A pane, off its touch points and its title row.
    Pane {
        /// The first block of the pane.
        pane: BlockName,
    },
    /// A rule, a divider, or a cell outside the screen.
    Nothing,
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
    /// The message of the last step, or the reason of a refused text. The row shows it alone.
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

    /// What a click on the cell of `column` runs: the entry of a part that names one entry, or
    /// the entry of the key name in the cell.
    #[must_use]
    pub fn act_at(&self, column: u16) -> Option<ArrangeAct> {
        let part = self
            .parts
            .iter()
            .find(|part| part.columns.contains(&column))?;
        part.act.or_else(|| {
            let key = part.keys.iter().find(|key| key.columns.contains(&column))?;
            key.act
        })
    }

    /// The columns of the label, with the space on each side of it.
    #[must_use]
    pub fn label_columns(&self) -> Range<u16> {
        0..columns_of(&self.label).saturating_add(2)
    }
}

/// The key name as the last row shows it: the character for `plus` and `period`.
pub(crate) fn shown_key(name: String) -> String {
    match name.as_str() {
        "plus" => "+".to_owned(),
        "period" => ".".to_owned(),
        _ => name,
    }
}

/// The part of the entries `entries`, each with what it runs: the first key of each entry, or
/// else its first wheel step, and then `word`. `None` if no entry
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
                text: shown_key(name),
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
    let mark = |block: &BlockName| mark_of(order, block, keymap);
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
                    word: kind.word().to_owned(),
                    act,
                    keep: false,
                    columns: 0..0,
                })
            })
            .collect();
        parts.push(cancel_part(keymap, "cancel"));
        return ("ADD".to_owned(), parts);
    }
    // A part of the marks shows only if a pick entry has a key or a wheel step.
    let marked = Slot::all().any(|slot| pick_key(keymap, slot).is_some());
    let Some(pick) = mode.picked() else {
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
            part_of(
                keymap,
                &[("arrange-save-as", ArrangeAct::SaveAs)],
                "save as",
                false,
            ),
            part_of(keymap, &[("arrange-save", ArrangeAct::Save)], "save", true),
            cancel_part(keymap, "cancel"),
        ];
        return (format!("ARRANGE {}", scene.name), parts);
    };
    let picked = match pick {
        Pick::Shown(block) => named(mark(block), block.as_str()),
        Pick::New(kind, name) => {
            let at = addable(scene.layout).iter().position(|new| &new.1 == name);
            let slot = at.and_then(|at| Slot::at(order.len() + at));
            let mark = slot.and_then(|slot| pick_key(keymap, slot));
            named(mark.map(|mark| mark.to_uppercase()), kind.word())
        }
    };
    let onto = marked.then(|| note("mark", "onto"));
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
        Pick::Shown(block) => shown_parts(scene, block, onto, drop),
    };
    (picked, parts)
}

/// The parts of the last row for the picked block `block` of the screen, with no second block.
/// `onto` and `drop` are the parts that each pick has.
fn shown_parts(
    scene: &Scene,
    block: &BlockName,
    onto: Option<RowPart>,
    drop: Option<RowPart>,
) -> Vec<Option<RowPart>> {
    let keymap = scene.keymap;
    let output = scene.layout.holds(BlockKind::Output, block);
    let streams = |entry: &str, act: ArrangeAct, word: &str| {
        output
            .then(|| part_of(keymap, &[(entry, act)], word, false))
            .flatten()
    };
    let sizes = [
        ("arrange-shrink", ArrangeAct::Shrink),
        ("arrange-grow", ArrangeAct::Grow),
    ];
    vec![
        part_of(keymap, &MOVES, "move", false),
        onto,
        part_of(
            keymap,
            &[("arrange-rename", ArrangeAct::Rename)],
            "name",
            false,
        ),
        streams("arrange-show", ArrangeAct::Show, "shows"),
        streams("arrange-omit", ArrangeAct::Omit, "omits"),
        part_of(keymap, &[("arrange-hide", ArrangeAct::Hide)], "hide", false),
        part_of(keymap, &sizes, "size", false),
        drop,
    ]
}

/// The last row of `scene`. `label_part` is the part of the theme under its label. While the
/// row is wider than the screen, the fit drops the last part that can go.
fn row_of(scene: &Scene, order: &[Block], label_part: Part) -> Row {
    // The text line takes the row. Its text is drawn after the label.
    if let Some(line) = scene.mode.line() {
        let mut label = line.kind.label();
        // A long name gets shorter, so the text keeps columns.
        let needed = columns_of(&label).saturating_add(LINE_ROOM);
        shorten(&mut label, needed, scene.screen.0);
        return Row {
            label,
            label_part,
            parts: Vec::new(),
            dropped: Vec::new(),
            reason: None,
        };
    }
    if let Some(reason) = scene.mode.message() {
        return Row {
            label: String::new(),
            label_part: Part::ArrangeRow,
            parts: Vec::new(),
            dropped: Vec::new(),
            reason: Some(reason.to_owned()),
        };
    }
    let (mut label, parts) = row_parts(scene, order);
    let mut parts: Vec<RowPart> = parts.into_iter().flatten().collect();
    let dropped = fit(scene, &mut label, &mut parts);
    let label_width = columns_of(&label);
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

/// The columns that the label of the text line leaves for its text.
const LINE_ROOM: u16 = 16;

/// Drops parts of the last row until it fits the screen, and gives them in that order. With no
/// pick, the undo part goes first and the name of the layout second. With a pick, `mark onto` goes
/// first. After that, the last part that can go goes first. If no part can go, the names of the
/// label get shorter.
fn fit(scene: &Scene, label: &mut String, parts: &mut Vec<RowPart>) -> Vec<RowPart> {
    let undo = |part: &RowPart| part.act == Some(ArrangeAct::Undo);
    let onto = |part: &RowPart| part.word == "onto";
    let mut named = scene.mode.picked().is_none() && !scene.mode.adding();
    let mut dropped = Vec::new();
    while row_width(columns_of(label), parts.iter()) > scene.screen.0 {
        let first = parts.iter().position(|part| undo(part) || onto(part));
        let at = match first {
            Some(at) => at,
            None if named => {
                named = false;
                "ARRANGE".clone_into(label);
                continue;
            }
            None => match parts.iter().rposition(|part| !part.keep) {
                Some(at) => at,
                None => break,
            },
        };
        dropped.push(parts.remove(at));
    }
    shorten(
        label,
        row_width(columns_of(label), parts.iter()),
        scene.screen.0,
    );
    dropped
}

/// Cuts the longest words of `label`, most often the names, until a row of `width` columns fits
/// `screen` columns. Each word that it cuts ends with `…`.
fn shorten(label: &mut String, width: u16, screen: u16) {
    let mut over = width.saturating_sub(screen);
    let mut words: Vec<(String, bool)> = label
        .split(' ')
        .map(|word| (word.to_owned(), false))
        .collect();
    while over > 0 {
        let longest = words
            .iter_mut()
            .max_by_key(|(word, cut)| columns_of(word) + u16::from(*cut));
        let Some((word, cut)) = longest.filter(|(word, _)| word.chars().count() > 2) else {
            break;
        };
        word.pop();
        // The first cut of a word takes one more character, for the column of the `…`.
        if !*cut {
            word.pop();
            *cut = true;
        }
        over -= 1;
    }
    *label = words
        .into_iter()
        .map(|(word, cut)| if cut { word + "…" } else { word })
        .collect::<Vec<_>>()
        .join(" ");
}

/// The start of the row of the streams that no pane shows.
const UNSHOWN_LABEL: &str = " No pane shows: ";

/// The word after the key on the row of the streams that no pane shows.
pub(crate) const UNSHOWN_WORD: &str = " list";

/// The row above the last row, while a stream shows in no pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnshownRow {
    /// The start of the row and the names. Names with no room are counted as `+N`.
    pub names: String,
    /// The key that opens the box, if one is bound.
    pub key: Option<String>,
}

/// The row of the streams that no pane shows, fit to the width of the screen.
fn unshown_row(scene: &Scene) -> Option<UnshownRow> {
    let unshown = scene.mode.unshown();
    if unshown.is_empty() {
        return None;
    }
    let names: Vec<&str> = unshown.iter().map(|each| each.name.as_str()).collect();
    let width = scene.screen.0.saturating_sub(columns_of(UNSHOWN_LABEL));
    // The key goes first: the label and the count stay whole.
    let count = columns_of(&format!("+{}", names.len()));
    let (key, room) = first_key(scene.keymap, "arrange-list-unshown")
        .map(shown_key)
        .map(|key| {
            let tail = columns_of(SEPARATOR) + columns_of(&key) + columns_of(UNSHOWN_WORD);
            (key, width.saturating_sub(tail))
        })
        .filter(|(_, room)| *room >= count)
        .map_or((None, width), |(key, room)| (Some(key), room));
    // The first `count` names, and the count of the others.
    let text = |count: usize| match (count, names.len() - count) {
        (_, 0) => names.join(", "),
        (0, rest) => format!("+{rest}"),
        (_, rest) => format!("{} +{rest}", names[..count].join(", ")),
    };
    Some(UnshownRow {
        names: format!("{UNSHOWN_LABEL}{}", text(fitting(&names, room))),
        key,
    })
}

/// The most of the first `names` that fit in `room` columns with the count of the others. It adds
/// each width one time, so a long list costs no text for each shorter start.
fn fitting(names: &[&str], room: u16) -> usize {
    let mut used = 0_u16;
    let mut fits = 0;
    for (at, name) in names.iter().enumerate() {
        let gap = if at == 0 { 0 } else { columns_of(", ") };
        used = used.saturating_add(gap).saturating_add(columns_of(name));
        if used > room {
            break;
        }
        let rest = names.len() - at - 1;
        let count = if rest == 0 {
            0
        } else {
            columns_of(&format!(" +{rest}"))
        };
        if used.saturating_add(count) <= room {
            fits = at + 1;
        }
    }
    fits
}

/// Each element of arrange mode on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overlay {
    /// The panes, in the order of the pick slots of their first blocks.
    pub panes: Vec<PaneView>,
    /// The cells where the block of a drag lands, or the block of the touch point under the
    /// mouse.
    pub landing: Option<Area>,
    /// The row above the last row, while a stream shows in no pane.
    pub unshown: Option<UnshownRow>,
    /// The last row.
    pub row: Row,
    /// The row of the screen that shows [`Overlay::row`].
    pub last: u16,
}

impl Overlay {
    /// The pane whose first block is `first`.
    #[must_use]
    pub fn pane(&self, first: &BlockName) -> Option<&PaneView> {
        self.panes
            .iter()
            .find(|pane| pane.blocks.first() == Some(first))
    }

    /// What the cell holds. The draw code and the mouse code both read it, so a click acts on
    /// the element that the screen shows there.
    #[must_use]
    pub fn hit(&self, column: u16, row: u16) -> Hit {
        if row == self.last {
            return Hit::Row(self.row.act_at(column));
        }
        if self.unshown.is_some() && row.checked_add(1) == Some(self.last) {
            return Hit::Unshown;
        }
        let Some((pane, first)) = self.panes.iter().find_map(|pane| {
            let first = pane.blocks.first()?;
            pane.area.holds(column, row).then_some((pane, first))
        }) else {
            return Hit::Nothing;
        };
        let pane_name = first.clone();
        let point = pane
            .points
            .iter()
            .find(|point| point.cell.1 == row && point.hit.contains(&column));
        if let Some(point) = point {
            return Hit::Point {
                pane: pane_name,
                kind: point.kind,
                place: point.place.clone(),
            };
        }
        if pane.title_holds(column, row) {
            let named = pane.names.iter().find(|(_, at)| at.contains(&column));
            return Hit::Title {
                pane: pane_name,
                block: named.map(|(block, _)| block.clone()),
            };
        }
        Hit::Pane { pane: pane_name }
    }
}

/// The cell of each arrow of a pane whose area below the title row is `inner`: in the middle of
/// each side of a frame, or in the first row of a pane with no frame and the room.
fn arrow_cells(inner: Area, framed: bool) -> Vec<(Side, (u16, u16))> {
    let (x, y) = (inner.x, inner.y);
    let (right, bottom) = (
        x + inner.width.saturating_sub(1),
        y + inner.height.saturating_sub(1),
    );
    if framed {
        let (column, row) = (
            x + inner.width.saturating_sub(1) / 2,
            y + inner.height.saturating_sub(1) / 2,
        );
        vec![
            (Side::Above, (column, y)),
            (Side::Below, (column, bottom)),
            (Side::Left, (x, row)),
            (Side::Right, (right, row)),
        ]
    } else if inner.width >= ARROWS_COLUMNS && inner.height > 0 {
        vec![
            (Side::Left, (x + 1, y)),
            (Side::Above, (x + 4, y)),
            (Side::Below, (right - 4, y)),
            (Side::Right, (right - 1, y)),
        ]
    } else {
        Vec::new()
    }
}

/// Gives each point of `points` its hit cells in `inner`, and lights the point under `mouse`. A
/// cell beside two points is a hit cell of neither.
fn with_hits(mut points: Vec<Point>, inner: Area, mouse: Option<(u16, u16)>) -> Vec<Point> {
    let cells: Vec<(u16, u16)> = points.iter().map(|point| point.cell).collect();
    for point in &mut points {
        let (column, row) = point.cell;
        let sides = [column.checked_sub(1), column.checked_add(1)];
        let free = sides.into_iter().flatten().filter(|at| {
            // The point itself is beside the cell, so one point is near it.
            let near = cells
                .iter()
                .filter(|cell| cell.1 == row && cell.0.abs_diff(*at) <= 1)
                .count();
            inner.holds(*at, row) && near == 1
        });
        point.hit = std::iter::once(column).chain(free).collect();
        point.lit = mouse.is_some_and(|(at, at_row)| at_row == row && point.hit.contains(&at));
    }
    points
}

/// The touch points of `pane` while a block is picked. The pane of the pick has an arrow on each
/// side with a neighbor, which moves the pick past that neighbor. Each other pane has four
/// arrows, which place the pick beside its block in front, and the stack point after its mark.
fn points_of(scene: &Scene, order: &[Block], pane: &Placed, view: &PaneView) -> Vec<Point> {
    let beside = |side, anchor: BlockName, area: Area| {
        let place = Place::Beside {
            side,
            anchors: vec![anchor],
        };
        (place, drop_area(area, Drop::Beside(side)))
    };
    let framed = view.frame.is_some();
    let arrows = arrow_cells(view.inner, framed).into_iter();
    let mut points: Vec<Point> = arrows
        .filter_map(|(side, cell)| {
            let (place, landing) = if view.state == PaneState::Picked {
                let other = neighbor(scene.solved, order, pane, side)?;
                beside(side, (scene.front)(other)?, other.area)
            } else {
                beside(side, view.front.clone()?, pane.area)
            };
            Some(Point {
                kind: PointKind::Arrow(side),
                cell,
                hit: Vec::new(),
                lit: false,
                landing,
                place,
            })
        })
        .collect();
    if view.state != PaneState::Picked
        && let (Some(mark), Some(front)) = (&view.mark, &view.front)
    {
        let inner = view.inner;
        let cell = (
            mark.area.x + mark.area.width + 1,
            mark.area.y + mark.area.height.saturating_sub(1),
        );
        let edge = u16::from(framed);
        let inside = Area {
            x: inner.x + edge,
            y: inner.y + edge,
            width: inner.width.saturating_sub(2 * edge),
            height: inner.height.saturating_sub(2 * edge),
        };
        if inside.holds(cell.0, cell.1) && points.iter().all(|point| point.cell != cell) {
            points.push(Point {
                kind: PointKind::Stack,
                cell,
                hit: Vec::new(),
                lit: false,
                landing: pane.area,
                place: Place::With(front.clone()),
            });
        }
    }
    with_hits(points, view.inner, scene.mouse)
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
            picked: false,
            second: false,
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
        picked: false,
        second: false,
    })
}

/// What the overlay is built from.
pub(crate) struct Scene<'a> {
    /// The rectangle of each pane.
    pub(crate) solved: &'a Solved,
    /// The layout on the screen.
    pub(crate) layout: &'a Layout,
    /// The name of the layout.
    pub(crate) name: &'a str,
    /// The state of the mode.
    pub(crate) mode: &'a Arrange,
    /// The arrange keymap.
    pub(crate) keymap: &'a Keymap,
    /// The columns and the rows of the screen.
    pub(crate) screen: (u16, u16),
    /// The cell of the mouse, while no button is down.
    pub(crate) mouse: Option<(u16, u16)>,
    /// The block in front of a pane.
    pub(crate) front: &'a dyn Fn(&Placed) -> Option<BlockName>,
    /// The widths of the characters on the terminal.
    pub(crate) profile: &'a Profile,
}

/// The part of the first row of `pane`, if it has one.
fn row_part(pane: &Placed) -> Option<Part> {
    match pane.blocks.first()?.kind {
        BlockKind::Tabs => Some(Part::WorldTabRow),
        BlockKind::Statusline => Some(Part::Statusline),
        BlockKind::Output => pane.title.then_some(Part::PaneTabRow),
        BlockKind::Editor => None,
    }
}

/// The rows of the lists of the output `block` in its pane `view`: below the mark, or from the
/// middle with no mark, inside the frame, in the center of the row. A block that is no output has none, and so does a pane with
/// no room for each row.
fn list_rows(scene: &Scene, block: &BlockName, view: &PaneView) -> Vec<ListRow> {
    if !scene.layout.holds(BlockKind::Output, block) {
        return Vec::new();
    }
    let table = scene.layout.table(block);
    let mut texts = vec![format!("shows {}", table.shown_patterns(block).join(" "))];
    if !table.omit.is_empty() {
        texts.push(format!("omits {}", table.omit.to_texts().join(" ")));
    }
    let inner = view.inner;
    let edge = u16::from(view.frame.is_some());
    let width = inner.width.saturating_sub(2 * edge);
    let bottom = (inner.y + inner.height).saturating_sub(edge);
    let top = view.mark.as_ref().map_or_else(
        || inner.y + inner.height / 2,
        |mark| mark.area.y + mark.area.height,
    );
    let count = u16::try_from(texts.len()).unwrap_or(u16::MAX);
    if width == 0 || bottom.saturating_sub(top) < count {
        return Vec::new();
    }
    texts
        .into_iter()
        .zip(top..)
        .map(|(mut text, y)| {
            if columns_of(&text) > width {
                let room = usize::from(width).saturating_sub(scene.profile.width(ELLIPSIS));
                let (kept, _) = scene.profile.cut(&text, room, false);
                text = format!("{kept}{ELLIPSIS}");
            } else if columns_of(&text).saturating_add(2) <= width {
                text = format!(" {text} ");
            }
            let columns = columns_of(&text).min(width);
            let area = Area {
                x: inner.x + edge + (width - columns) / 2,
                y,
                width: columns,
                height: 1,
            };
            ListRow { text, area }
        })
        .collect()
}

/// The view of `pane`, which has the part `part` of the theme. `order` holds the blocks of the
/// screen in the order of their slots.
fn pane_view(scene: &Scene, order: &[Block], pane: &Placed, part: Part) -> PaneView {
    let picked = match scene.mode.picked() {
        Some(Pick::Shown(name)) => Some(name),
        _ => None,
    };
    let second = scene.mode.second();
    let holds = |name: Option<&BlockName>| {
        name.is_some_and(|wanted| pane.blocks.iter().any(|block| &block.name == wanted))
    };
    let state = if holds(picked) {
        PaneState::Picked
    } else if holds(second) {
        PaneState::Second
    } else {
        PaneState::Plain
    };
    let inner = content(pane);
    let framed = inner.height >= FRAME.0 && inner.width >= FRAME.1;
    let front = (scene.front)(pane);
    let mark = front
        .as_ref()
        .and_then(|name| mark_of(order, name, scene.keymap))
        .and_then(|text| mark_in(inner, framed, text))
        .map(|mark| Mark {
            picked: picked.is_some() && front.as_ref() == picked,
            second: second.is_some() && front.as_ref() == second,
            ..mark
        });
    let stack = pane.blocks.len() > 1;
    let cells = if pane.title {
        title_cells_of(pane, front.as_ref(), &|name| {
            stack.then(|| mark_of(order, name, scene.keymap)).flatten()
        })
    } else {
        Vec::new()
    };
    let names = cells
        .iter()
        .map(|cell| (cell.block.name.clone(), cell.columns.clone()))
        .collect();
    let titles = cells
        .into_iter()
        .filter_map(|cell| {
            let text = cell.mark?;
            let end = pane.area.x.saturating_add(pane.area.width);
            let width = columns_of(&text).min(end.saturating_sub(cell.columns.start));
            (width > 0).then_some(Mark {
                text,
                area: Area {
                    x: cell.columns.start,
                    y: pane.area.y,
                    width,
                    height: 1,
                },
                form: Form::Badge,
                picked: picked == Some(&cell.block.name),
                second: second == Some(&cell.block.name),
            })
        })
        .collect();
    let mut view = PaneView {
        blocks: pane.blocks.iter().map(|block| block.name.clone()).collect(),
        front,
        names,
        points: Vec::new(),
        area: pane.area,
        inner,
        row: row_part(pane),
        part,
        frame: framed.then_some(match state {
            PaneState::Picked => FrameKind::Heavy,
            PaneState::Second => FrameKind::Double,
            PaneState::Plain => FrameKind::Light,
        }),
        state,
        mark,
        titles,
        lists: Vec::new(),
    };
    if state == PaneState::Picked
        && let Some(block) = picked
    {
        view.lists = list_rows(scene, block, &view);
    }
    if scene.mode.picked().is_some() {
        view.points = points_of(scene, order, pane, &view);
    }
    view
}

/// The overlay of `scene`.
pub(crate) fn build(scene: &Scene) -> Overlay {
    let order = shown(scene.layout);
    let slot = |pane: &Placed| {
        let first = pane.blocks.first()?;
        order.iter().position(|block| block.name == first.name)
    };
    let mut placed: Vec<&Placed> = scene.solved.panes.iter().collect();
    placed.sort_by_key(|pane| slot(pane));
    let areas: Vec<Area> = placed.iter().map(|pane| pane.area).collect();
    let panes: Vec<PaneView> = placed
        .iter()
        .zip(parts_of(&areas))
        .map(|(pane, part)| pane_view(scene, &order, pane, part))
        .collect();
    let label_part = panes
        .iter()
        .find(|pane| pane.state == PaneState::Picked)
        .map_or(Part::ArrangeRow, |pane| pane.part);
    let row = row_of(scene, &order, label_part);
    let landing = scene.mode.landing(scene.solved).map_or_else(
        || {
            let mut points = panes.iter().flat_map(|pane| &pane.points);
            points.find(|point| point.lit).map(|point| point.landing)
        },
        |(pane, drop)| Some(drop_area(pane.area, drop)),
    );
    Overlay {
        panes,
        landing,
        unshown: unshown_row(scene),
        row,
        last: scene.screen.1.saturating_sub(1),
    }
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
        name: &model.seen.layout.name,
        mode,
        keymap: model.keys.keymap(KeyContext::Arrange),
        screen: model.screen.unwrap_or_default(),
        mouse: mode.mouse(),
        front: &|pane| crate::geometry::front(model, pane).map(|block| block.name.clone()),
        profile: &model.caps.profile,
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
