//! Arrange mode: the player moves, stacks, adds, hides, resizes and names the blocks of the
//! screen, and sets what an output shows and leaves out, with keys or with a drag, and sees each
//! step. Ctrl+S
//! saves, `w` saves under another name, and Esc restores.

use mu_config::layout::{
    Area, BLOCKS, Block, BlockKind, BlockName, Border, Change, Changed, LINES_MAX, Layout,
    LayoutError, LostSize, Place, Placed, REWRITTEN, Side, Solved, Step, TableChange,
    UnshownStream, leftover_notice, lost_notice, new_block_name,
};
use mu_config::stream::Patterns;
use mu_config::{KeyContext, LayoutName, PICK_PREFIX, PICK_SLOTS};
use mu_model::rank::rank_words;
use mu_model::{Command, EditKind, LayoutInfo};
use ratatui_textarea::CursorMove;
use termina::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};

use crate::arrange_view::{Hit, overlay, shown_key};
use crate::editor::EditorState;
use crate::keymap::{Bound, Keymap, first_key};
use crate::modal::{Modal, ModalKind};
use crate::model::{Level, Model, Release};
use crate::registry::EntryId;
use crate::update::{Action, ArrangeAct, Effect, edit_line, input_key, printable};

/// A pick slot of arrange mode: a number from 1 to [`PICK_SLOTS`]. The blocks of the screen take
/// the slots in their order, and a pick entry picks the block of its slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Slot(u8);

impl Slot {
    /// The slot `number`, if a pick entry has that number.
    #[must_use]
    pub const fn new(number: u8) -> Option<Self> {
        if number >= 1 && number <= PICK_SLOTS {
            Some(Self(number))
        } else {
            None
        }
    }

    /// The slot of the block at `index` in the order of the screen, from 0.
    #[must_use]
    pub fn at(index: usize) -> Option<Self> {
        u8::try_from(index.checked_add(1)?).ok().and_then(Self::new)
    }

    /// Each slot, from the first.
    pub fn all() -> impl Iterator<Item = Self> {
        (1..=PICK_SLOTS).map(Self)
    }

    /// The number of the slot, from 1.
    #[must_use]
    pub const fn number(self) -> u8 {
        self.0
    }

    /// The place of the block of the slot in the order of the screen, from 0.
    #[must_use]
    pub fn index(self) -> usize {
        usize::from(self.0).saturating_sub(1)
    }

    /// The name of the entry that picks the block of the slot.
    #[must_use]
    pub fn entry(self) -> String {
        format!("{PICK_PREFIX}{}", self.0)
    }
}

/// What the player picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
    /// A block of the screen.
    Shown(BlockName),
    /// A new block of this kind, with this name.
    New(BlockKind, BlockName),
}

impl Pick {
    /// The name of the block.
    pub(crate) const fn block(&self) -> &BlockName {
        match self {
            Self::Shown(block) | Self::New(_, block) => block,
        }
    }
}

/// The part of a block where a dragged block lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drop {
    /// On this side of the block.
    Beside(Side),
    /// In the pane of the block, as a stack.
    Stack,
}

/// The state before one change of the mode.
#[derive(Clone, Debug)]
struct Before {
    layout: Layout,
    /// Whether mu had written the whole plan again.
    rewritten: bool,
    /// The count of the renames of the mode.
    renames: usize,
    /// The count of the sizes dropped up to this state.
    lost: usize,
}

/// What the text of a line of the last row is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LineKind {
    /// The new name of this block.
    Name(BlockName),
    /// The patterns of `show` of this output.
    Show(BlockName),
    /// The patterns of `omit` of this output.
    Omit(BlockName),
    /// The name under which the layout is saved.
    SaveAs,
}

impl LineKind {
    /// The label of the last row while the line is open.
    pub(crate) fn label(&self) -> String {
        match self {
            Self::Name(block) => format!("NAME {block}"),
            Self::Show(block) => format!("SHOW {block}"),
            Self::Omit(block) => format!("OMIT {block}"),
            Self::SaveAs => "SAVE AS".to_owned(),
        }
    }
}

/// The text line of the last row.
#[derive(Clone, Debug)]
pub(crate) struct TextLine {
    pub(crate) kind: LineKind,
    /// The text and its cursor.
    pub(crate) editor: EditorState,
    /// The streams that the lines of `show` and `omit` list and complete.
    pub(crate) streams: Vec<String>,
    /// Why the last accept was refused, until the next key.
    pub(crate) reason: Option<String>,
}

impl TextLine {
    /// Completes the last pattern of the text from the streams.
    fn complete(&mut self) {
        let text = self.editor.text();
        let part = text.rsplit([' ', ',']).next().unwrap_or_default();
        if part.is_empty() {
            return;
        }
        let streams: Vec<&str> = self.streams.iter().map(String::as_str).collect();
        let Some((at, _)) = rank_words(part, &streams).into_iter().next() else {
            return;
        };
        let textarea = self.editor.textarea();
        textarea.move_cursor(CursorMove::End);
        for _ in part.chars() {
            textarea.delete_char();
        }
        textarea.insert_str(streams[at]);
    }
}

/// What the accept of a text line did.
enum Accepted {
    /// The text was refused, and the line stays open with its reason.
    Refused,
    /// The line closed. The layout goes on the screen, if the text changed it, with the notice.
    Closed(Option<Layout>, Option<String>),
    /// The mode ends, and the layout is saved under this name.
    SaveAs(LayoutName),
}

/// The layout with the patterns of `text` in the field of the table of `block` that `change`
/// sets, or why it is refused.
fn with_patterns(
    layout: &Layout,
    block: &BlockName,
    text: &str,
    change: fn(Patterns) -> TableChange,
) -> Result<Changed, String> {
    let patterns = Patterns::read(text).map_err(|(word, reason)| format!("{word}: {reason}"))?;
    layout
        .apply(Change::Output(block.clone(), change(patterns)))
        .map_err(|error| error.to_string())
}

/// The state of arrange mode.
#[derive(Clone, Debug)]
pub(crate) struct Arrange {
    /// The layout from before the mode, which Esc restores.
    before: Layout,
    /// The state before each change of the mode, for the undo.
    undo: Vec<Before>,
    /// Each rename of the mode up to the layout on the screen, in order.
    renames: Vec<(BlockName, BlockName)>,
    /// The open text line.
    line: Option<TextLine>,
    /// Whether a change of the mode made mu write the whole plan again.
    rewritten: bool,
    /// The picked block.
    picked: Option<Pick>,
    /// The second block, which the picked block goes beside.
    second: Option<BlockName>,
    /// Whether the last row lists the blocks that the layout can take.
    adding: bool,
    /// The message of the last step: why it did nothing or was refused, or which sizes it
    /// dropped.
    message: Option<String>,
    /// Each size that the changes of the mode up to the layout on the screen dropped.
    lost: Vec<LostSize>,
    /// The streams that no pane shows, as [`Model::follow_unshown`] last computed them.
    unshown: Vec<UnshownStream>,
    /// The block of a drag, and the cell of the mouse.
    drag: Option<(BlockName, u16, u16)>,
    /// What the press of the left button was on, until its release.
    press: Option<(Hit, (u16, u16))>,
    /// The cell of the mouse, while no button is down.
    mouse: Option<(u16, u16)>,
}

/// The message of the last row while the box has nothing to list.
const EACH_SHOWS: &str = "each stream shows in a pane";

/// The key name of the first key that picks the block of `slot`, or else the name of its first
/// wheel step.
pub(crate) fn pick_key(keymap: &Keymap, slot: Slot) -> Option<String> {
    first_key(keymap, &slot.entry())
}

/// The blocks of the screen in the order of their pick slots.
pub(crate) fn shown(layout: &Layout) -> Vec<Block> {
    layout.tree().blocks().cloned().collect()
}

/// Each kind of block that the layout can still take, with the name of a new block of it.
pub(crate) fn addable(layout: &Layout) -> Vec<(BlockKind, BlockName)> {
    BLOCKS
        .iter()
        .filter(|row| layout.names_of(row.kind).count() < row.max)
        .filter_map(|row| {
            let taken = |name: &str| layout.steps().iter().any(|step| step.name.as_str() == name);
            // A plan has at most `LINES_MAX` names, so one of these candidates is free.
            let name = (1..=LINES_MAX + 2)
                .map(|number| new_block_name(row.kind, number))
                .find(|name| !taken(name))?;
            BlockName::new(&name).ok().map(|block| (row.kind, block))
        })
        .collect()
}

/// The mark of the block `block`, as the screen shows it: the first key or else the first wheel
/// step that picks the slot of the block, by its name in uppercase. `order` holds the blocks in the
/// order of their slots. A block whose slot has neither has no mark.
pub(crate) fn mark_of(order: &[Block], block: &BlockName, keymap: &Keymap) -> Option<String> {
    let index = order.iter().position(|each| &each.name == block)?;
    pick_key(keymap, Slot::at(index)?).map(|key| key.to_uppercase())
}

/// The cells of the part at one edge of a pane of `extent` cells, where a drop goes beside
/// the pane: a third, and one cell at least.
fn third(extent: u16) -> u16 {
    (extent / 3).max(1)
}

/// The part of `area` at the cell: the outer third of a side, or the middle.
pub(crate) fn drop_at(area: Area, column: u16, row: u16) -> Drop {
    let (x, y) = (column.saturating_sub(area.x), row.saturating_sub(area.y));
    if x < third(area.width) && area.width >= 3 {
        Drop::Beside(Side::Left)
    } else if x >= area.width.saturating_sub(third(area.width)) && area.width >= 3 {
        Drop::Beside(Side::Right)
    } else if y < third(area.height) && area.height >= 3 {
        Drop::Beside(Side::Above)
    } else if y >= area.height.saturating_sub(third(area.height)) && area.height >= 3 {
        Drop::Beside(Side::Below)
    } else {
        Drop::Stack
    }
}

/// The cells of `area` that the mark of `drop` covers.
pub(crate) fn drop_area(area: Area, drop: Drop) -> Area {
    match drop {
        Drop::Stack => area,
        Drop::Beside(Side::Left) => Area {
            width: third(area.width),
            ..area
        },
        Drop::Beside(Side::Right) => Area {
            x: area.x + area.width.saturating_sub(third(area.width)),
            width: third(area.width),
            ..area
        },
        Drop::Beside(Side::Above) => Area {
            height: third(area.height),
            ..area
        },
        Drop::Beside(Side::Below) => Area {
            y: area.y + area.height.saturating_sub(third(area.height)),
            height: third(area.height),
            ..area
        },
    }
}

/// The pane under the cell that a dragged block can land on, and the part of it.
fn drop_target(solved: &Solved, from: &BlockName, column: u16, row: u16) -> Option<(Placed, Drop)> {
    let pane = solved.pane_at(column, row)?;
    if pane.blocks.iter().any(|block| &block.name == from) {
        return None;
    }
    Some((pane.clone(), drop_at(pane.area, column, row)))
}

/// The cells of the edge of `from` on `side` that `other` lies along, if `other` is beside `from`
/// on that side with at most one cell between them. That cell is a rule or a divider.
pub(crate) fn edge_cells(from: Area, other: Area, side: Side) -> u16 {
    let shared = |start: u16, len: u16, other_start: u16, other_len: u16| {
        (start + len)
            .min(other_start + other_len)
            .saturating_sub(start.max(other_start))
    };
    let rows = shared(from.y, from.height, other.y, other.height);
    let columns = shared(from.x, from.width, other.x, other.width);
    let (gap, cells) = match side {
        Side::Left => (from.x.checked_sub(other.x + other.width), rows),
        Side::Right => (other.x.checked_sub(from.x + from.width), rows),
        Side::Above => (from.y.checked_sub(other.y + other.height), columns),
        Side::Below => (other.y.checked_sub(from.y + from.height), columns),
    };
    if gap.is_some_and(|gap| gap <= 1) {
        cells
    } else {
        0
    }
}

/// The neighbor of `pane` on `side`: of the panes of `solved` that touch it on that side, the one
/// along the most cells of that edge, and of two with the same count the one whose first block
/// comes first in `order`, the blocks in the order of their slots.
pub(crate) fn neighbor<'a>(
    solved: &'a Solved,
    order: &[Block],
    pane: &Placed,
    side: Side,
) -> Option<&'a Placed> {
    let place = |pane: &Placed| {
        let first = pane.blocks.first()?;
        order.iter().position(|block| block.name == first.name)
    };
    solved
        .panes
        .iter()
        .map(|other| (edge_cells(pane.area, other.area, side), other))
        .filter(|(cells, _)| *cells > 0)
        .max_by(|(cells, pane), (other_cells, other)| {
            cells
                .cmp(other_cells)
                .then_with(|| place(other).cmp(&place(pane)))
        })
        .map(|(_, other)| other)
}

/// The change of `layout` that places `pick` with `place`, and the size of the block of the
/// screen that the new line cannot keep. A move keeps the `max` of the block. The size of its
/// part moves with it only if no other block stays in that part, and only if the new line splits
/// in the direction of the old one.
fn place_change(layout: &Layout, pick: &Pick, place: Place) -> Option<(Change, Option<LostSize>)> {
    let old = match pick {
        Pick::New(..) => None,
        Pick::Shown(block) => Some(layout.steps().iter().find(|step| &step.name == block)?),
    };
    let kind = match pick {
        Pick::New(kind, _) => *kind,
        Pick::Shown(_) => old?.kind,
    };
    let mut step = Step::new(kind, pick.block().clone(), place);
    let mut lost = None;
    if let Some(old) = old {
        step.max = old.max;
        let size = layout.moving_size(&old.name);
        if old.place.dir() == step.place.dir() {
            step.size = size;
        } else {
            lost = size.map(|size| (old.name.clone(), size));
        }
    }
    Some((Change::Place(step), lost))
}

/// Each step that changes the layout gives the layout that goes on the screen, and each one but
/// [`Arrange::undo`] takes `layout`, the layout on the screen now. It gives none for a step that
/// does nothing, and for a change that the layout rules refuse. After a refused change, the last
/// row shows the reason.
impl Arrange {
    /// The state at the start of the mode on `before`, the layout on the screen.
    pub(crate) const fn new(before: Layout) -> Self {
        Self {
            before,
            undo: Vec::new(),
            renames: Vec::new(),
            line: None,
            rewritten: false,
            picked: None,
            second: None,
            adding: false,
            message: None,
            lost: Vec::new(),
            unshown: Vec::new(),
            drag: None,
            press: None,
            mouse: None,
        }
    }

    /// The cell of the mouse, while no button is down.
    pub(crate) const fn mouse(&self) -> Option<(u16, u16)> {
        self.mouse
    }

    /// The picked block.
    pub(crate) const fn picked(&self) -> Option<&Pick> {
        self.picked.as_ref()
    }

    /// The second block, which the picked block goes beside.
    pub(crate) const fn second(&self) -> Option<&BlockName> {
        self.second.as_ref()
    }

    /// Whether the last row lists the blocks that the layout can take.
    pub(crate) const fn adding(&self) -> bool {
        self.adding
    }

    /// The message of the last step, until the next key or click: why it did nothing or was
    /// refused, or which sizes it dropped.
    pub(crate) fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// Whether the mode holds a change that `editor-undo` can take back.
    pub(crate) const fn undoes(&self) -> bool {
        !self.undo.is_empty()
    }

    /// The open text line.
    pub(crate) const fn line(&self) -> Option<&TextLine> {
        self.line.as_ref()
    }

    /// The open text line, for its drawing and its keys.
    pub(crate) const fn line_mut(&mut self) -> Option<&mut TextLine> {
        self.line.as_mut()
    }

    /// Each rename of the mode up to the layout on the screen.
    pub(crate) fn renames(&self) -> &[(BlockName, BlockName)] {
        &self.renames
    }

    /// The picked block of the screen, if the pick can take a name or a text. If not, the last
    /// row says why.
    fn placed_pick(&mut self) -> Option<BlockName> {
        match &self.picked {
            Some(Pick::Shown(block)) => Some(block.clone()),
            Some(Pick::New(kind, _)) => {
                self.message = Some(format!("place the {} first", kind.word()));
                None
            }
            None => {
                self.message = Some("pick a block first".to_owned());
                None
            }
        }
    }

    /// The streams that no pane shows.
    pub(crate) fn unshown(&self) -> &[UnshownStream] {
        &self.unshown
    }

    /// Adds `layout`, the state before a change, to the undo list.
    fn keep(&mut self, layout: Layout) {
        self.undo.push(Before {
            layout,
            rewritten: self.rewritten,
            renames: self.renames.len(),
            lost: self.lost.len(),
        });
    }

    /// Takes the text of the open line.
    fn accept(&mut self, seen: &LayoutInfo) -> Accepted {
        let layout = &seen.layout;
        let Some(line) = &self.line else {
            return Accepted::Closed(None, None);
        };
        let text = line.editor.text();
        let text = text.trim();
        let accepted = match &line.kind {
            LineKind::Name(old) => {
                BlockName::new(text)
                    .map_err(ToString::to_string)
                    .and_then(|name| {
                        layout
                            .apply(Change::Rename(old.clone(), name.clone()))
                            .map(|changed| (changed, Some((old.clone(), name))))
                            .map_err(|error| error.to_string())
                    })
            }
            LineKind::Show(block) => with_patterns(layout, block, text, |show| TableChange {
                show: Some(show),
                ..TableChange::default()
            })
            .map(|changed| (changed, None)),
            LineKind::Omit(block) => with_patterns(layout, block, text, |omit| TableChange {
                omit: Some(omit),
                ..TableChange::default()
            })
            .map(|changed| (changed, None)),
            LineKind::SaveAs => match LayoutName::new(text) {
                Ok(name) => {
                    let taken = name.as_str() != seen.name
                        && seen.names.iter().any(|each| each == name.as_str());
                    if !taken {
                        return Accepted::SaveAs(name);
                    }
                    // A refused save drops each change of the mode, so the line stays instead.
                    Err(format!("a layout {name} exists", name = name.as_str()))
                }
                Err(error) => Err(error.to_string()),
            },
        };
        match accepted {
            Ok((changed, rename)) => {
                self.line = None;
                if changed.layout == *layout {
                    return Accepted::Closed(None, None);
                }
                self.keep(layout.clone());
                let mut notice = None;
                if let Some((old, new)) = rename {
                    notice = changed
                        .leftover
                        .map(|leftover| leftover_notice(&new, leftover));
                    self.picked = Some(Pick::Shown(new.clone()));
                    self.renames.push((old, new));
                }
                Accepted::Closed(Some(changed.layout), notice)
            }
            Err(reason) => {
                if let Some(line) = &mut self.line {
                    line.reason = Some(reason);
                }
                Accepted::Refused
            }
        }
    }

    /// Forgets the reason of a refused change, which a key or a click does.
    fn forget_message(&mut self) {
        self.message = None;
    }

    /// Applies `change` to `layout`. A good change also ends the pick and the list of
    /// `arrange-add`.
    fn change(&mut self, layout: &Layout, change: Change) -> Option<Layout> {
        self.finish(layout, layout.apply(change))
    }

    /// Takes a change of the pick, and ends the pick after a good one.
    fn finish(&mut self, layout: &Layout, changed: Result<Changed, LayoutError>) -> Option<Layout> {
        let shown = self.take(layout, changed)?;
        self.picked = None;
        self.second = None;
        self.adding = false;
        Some(shown)
    }

    /// Applies the change of [`place_change`], as [`Self::change`] does, and names the size
    /// of the moved block that the change lost.
    fn moved(
        &mut self,
        layout: &Layout,
        (change, own): (Change, Option<LostSize>),
    ) -> Option<Layout> {
        let changed = layout.apply(change).map(|mut changed| {
            if let Some(own) = own
                && !changed.lost.contains(&own)
            {
                changed.lost.push(own);
            }
            changed
        });
        self.finish(layout, changed)
    }

    /// Takes the result of a change to `layout`. After a good change, `layout` goes on the undo
    /// list. A refused change changes nothing but the message.
    fn take(&mut self, layout: &Layout, changed: Result<Changed, LayoutError>) -> Option<Layout> {
        match changed {
            Ok(changed) => {
                // A change at a limit can leave the layout as it is, and that is no step.
                if changed.layout != *layout {
                    self.keep(layout.clone());
                }
                self.rewritten |= changed.rewritten;
                self.message = lost_notice(&changed.lost);
                self.lost.extend(changed.lost);
                Some(changed.layout)
            }
            Err(error) => {
                self.message = Some(error.to_string());
                None
            }
        }
    }

    /// Picks the block of `slot`, or names it as the second block. In the list of `arrange-add`,
    /// the slots after the blocks of the screen are the new blocks.
    fn pick(&mut self, slot: Slot, layout: &Layout, keymap: &Keymap) {
        let blocks = shown(layout);
        let key =
            pick_key(keymap, slot).map_or_else(|| format!("slot {}", slot.number()), shown_key);
        self.message = None;
        let index = slot.index();
        if self.adding {
            self.adding = false;
            let new = index
                .checked_sub(blocks.len())
                .and_then(|at| addable(layout).into_iter().nth(at));
            match new {
                Some((kind, name)) => self.picked = Some(Pick::New(kind, name)),
                None => self.message = Some(format!("{key} is no block of the list")),
            }
            return;
        }
        let Some(block) = blocks.get(index) else {
            self.message = Some(format!("{key} is no block of the screen"));
            return;
        };
        if self.picked.is_none() {
            self.picked = Some(Pick::Shown(block.name.clone()));
        } else {
            self.second = Some(block.name.clone());
        }
    }

    /// Places the pick by the second block, as `place` says for that block. With no pick or no
    /// second block, it does nothing.
    fn place(&mut self, layout: &Layout, place: impl FnOnce(BlockName) -> Place) -> Option<Layout> {
        let (pick, second) = (self.picked.as_ref()?, self.second.clone()?);
        let change = place_change(layout, pick, place(second))?;
        self.place_pick(layout, change)
    }

    /// Places the pick on `side` of the second block. With no second block, a block of the
    /// screen goes to that side of `neighbor`, the block in front of its neighbor there. A side
    /// with no neighbor changes nothing, and neither does a new block, which has no pane.
    fn place_on(
        &mut self,
        layout: &Layout,
        side: Side,
        neighbor: Option<BlockName>,
    ) -> Option<Layout> {
        let beside = |anchor| Place::Beside {
            side,
            anchors: vec![anchor],
        };
        if self.second.is_some() {
            return self.place(layout, beside);
        }
        let pick = self.picked.as_ref()?;
        let Pick::Shown(block) = pick else {
            self.message = Some(format!(
                "{} is a new block, so name a second block with its mark first",
                pick.block()
            ));
            return None;
        };
        let Some(neighbor) = neighbor else {
            self.message = Some(format!("no pane is {} {block}", side.words()));
            return None;
        };
        let change = place_change(layout, pick, beside(neighbor))?;
        self.place_pick(layout, change)
    }

    /// Applies the change that places the pick. A new block stays picked.
    fn place_pick(
        &mut self,
        layout: &Layout,
        change: (Change, Option<LostSize>),
    ) -> Option<Layout> {
        let new = match &self.picked {
            Some(Pick::New(_, block)) => Some(block.clone()),
            _ => None,
        };
        let shown = self.moved(layout, change)?;
        self.picked = new.map(Pick::Shown);
        Some(shown)
    }

    /// Puts the pick where `place` says, which a click on a touch point does.
    fn place_with(&mut self, layout: &Layout, place: Place) -> Option<Layout> {
        let change = place_change(layout, self.picked.as_ref()?, place)?;
        self.place_pick(layout, change)
    }

    /// Takes the end of a drag of a border that started on `from`, with `now` on the screen. A
    /// drag that changed the layout is one step of the undo list. `refused` is the reason of a
    /// drag that the layout rules let move nothing.
    fn resized(&mut self, from: Layout, now: &Layout, refused: Option<String>) {
        if &from != now {
            self.keep(from);
        }
        self.message = refused;
    }

    /// A click on the block `block`. If `ends` is true, the click is on the pick, so the pick ends.
    /// Else the block is the pick, with no second block. While the list of `arrange-add` shows,
    /// the click ends the list as a mark of a block of the screen does, with its reason.
    fn click(&mut self, block: BlockName, ends: bool) {
        if self.adding {
            self.adding = false;
            self.message = Some(format!("{block} is no block of the list"));
            return;
        }
        self.second = None;
        self.picked = (!ends).then_some(Pick::Shown(block));
    }

    /// Whether the picked block of the screen is one of `blocks`.
    fn picks_one_of(&self, blocks: &[BlockName]) -> bool {
        matches!(&self.picked, Some(Pick::Shown(block)) if blocks.contains(block))
    }

    /// Makes the picked block larger or smaller by `steps` steps. `borders` are the borders of
    /// the screen.
    fn size(&mut self, layout: &Layout, borders: &[Border], steps: i32) -> Option<Layout> {
        let Some(Pick::Shown(block)) = &self.picked else {
            return None;
        };
        let Some(border) = borders.iter().find(|border| border.owner == *block) else {
            // A neighbor can own each rule beside a block whose line takes a size, and then
            // `/block-size` still sets that size.
            let takes = layout
                .steps()
                .iter()
                .any(|step| step.name == *block && step.takes_size());
            self.message = Some(if takes {
                format!("no rule beside {block} sets its size: save, then use /block-size")
            } else {
                format!("{block} takes no size")
            });
            return None;
        };
        let cells = border.owner_end.saturating_sub(border.owner_start);
        let changed = layout.resize_by(block, steps, cells, border.total);
        self.take(layout, changed)
    }

    /// Hides the picked block of the screen.
    fn hide(&mut self, layout: &Layout) -> Option<Layout> {
        let Some(Pick::Shown(block)) = &self.picked else {
            return None;
        };
        let change = Change::Hide(block.clone());
        self.change(layout, change)
    }

    /// Lists the blocks that the layout can take, unless a block is picked.
    fn add(&mut self) {
        if self.picked.is_none() {
            self.adding = true;
            self.message = None;
        }
    }

    /// Takes back the last change of the mode, and gives the layout from before it.
    fn undo(&mut self) -> Option<Layout> {
        let before = self.undo.pop()?;
        self.rewritten = before.rewritten;
        self.renames.truncate(before.renames);
        self.lost.truncate(before.lost);
        // The pick can name a block that the older layout does not hold.
        self.picked = None;
        self.second = None;
        Some(before.layout)
    }

    /// Drops the pick or closes the list of `arrange-add`. `false` if the mode had neither, so
    /// the mode ends.
    fn cancel(&mut self) -> bool {
        let drops = self.picked.is_some() || self.adding;
        if drops {
            self.picked = None;
            self.second = None;
            self.adding = false;
            self.message = None;
        }
        drops
    }

    /// Starts a drag of the block `from` at the cell.
    fn start_drag(&mut self, from: BlockName, column: u16, row: u16) {
        self.drag = Some((from, column, row));
        self.message = None;
    }

    /// Moves the drag of a block to the cell, if one is on.
    fn drag_to(&mut self, column: u16, row: u16) {
        if let Some((_, at_column, at_row)) = &mut self.drag {
            (*at_column, *at_row) = (column, row);
        }
    }

    /// The pane where the dragged block lands now, and the part of it.
    pub(crate) fn landing(&self, solved: &Solved) -> Option<(Placed, Drop)> {
        let (from, column, row) = self.drag.as_ref()?;
        drop_target(solved, from, *column, *row)
    }

    /// Ends the drag, and places its block with `place`.
    fn drop(&mut self, layout: &Layout, place: Place) -> Option<Layout> {
        let (from, _, _) = self.drag.take()?;
        let change = place_change(layout, &Pick::Shown(from), place)?;
        self.moved(layout, change)
    }

    /// Ends the drag with no change.
    fn end_drag(&mut self) {
        self.drag = None;
    }
}

impl Model {
    /// Starts arrange mode. A drag of a border ends first, as a release ends it: the size on
    /// the screen stays, and the client saves it. So the mode starts from that layout, and the
    /// edit of the drag is not the edit of the mode.
    pub(crate) fn start_arrange(&mut self) {
        if let Some(Release::Moved(refused)) = self.edits.release(&self.seen.layout.layout) {
            self.end_edit(true);
            if let Some(reason) = refused {
                self.say(Level::Warning, &reason, false);
            }
        }
        if self.begin_edit(EditKind::Arrange) {
            let layout = self.layout().clone();
            self.edits.start_arrange(layout);
        }
    }

    /// Whether arrange mode is on.
    #[must_use]
    pub const fn arranges(&self) -> bool {
        self.edits.arrange().is_some()
    }

    /// Computes again the streams that no pane shows, while arrange mode is on: from the layout
    /// on the screen and the lines of the current world.
    pub(crate) fn follow_unshown(&mut self) {
        if !self.arranges() {
            return;
        }
        let sets = self.core().stream_sets();
        let unshown = self.layout().unshown_streams(self.focused(), &sets);
        let Some(mode) = self.edits.arrange_mut() else {
            return;
        };
        if let Some(open) = self
            .modal
            .as_mut()
            .filter(|open| open.kind() == ModalKind::Unshown)
        {
            if unshown.is_empty() {
                self.modal = None;
                mode.message = Some(EACH_SHOWS.to_owned());
            } else {
                open.set_unshown(&unshown);
            }
        }
        mode.unshown = unshown;
    }

    /// Leaves the mode and saves the layout, if the mode changed it.
    fn arrange_save(&mut self) {
        let Some(mode) = self.edits.take_arrange() else {
            return;
        };
        // A drag of a border ends with the mode.
        self.edits.forget_press();
        self.say_saved(&mode);
        self.end_edit(true);
    }

    /// The notices of a save of the layout of `mode`: that mu wrote the whole plan again, and
    /// which sizes went away.
    fn say_saved(&mut self, mode: &Arrange) {
        if &mode.before == self.layout() {
            return;
        }
        if mode.rewritten {
            self.say(Level::Info, REWRITTEN, true);
        }
        if let Some(notice) = lost_notice(&mode.lost) {
            self.say(Level::Info, &notice, true);
        }
    }

    /// A key in arrange mode. The arrange keymap gives its entry, and no key reaches the editor.
    pub(crate) fn arrange_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        if self.edits.arrange().is_some_and(|mode| mode.line.is_some()) {
            return self.line_key(key);
        }
        if let Some(bound) = self.keys.keymap(KeyContext::Arrange).get(&key) {
            return self.arrange_entry(&bound);
        }
        let save = (key.code == KeyCode::Enter && key.modifiers.is_empty())
            .then(|| first_key(self.keys.keymap(KeyContext::Arrange), "arrange-save"))
            .flatten();
        if let Some(mode) = self.edits.arrange_mut() {
            mode.message = save.map(|key| format!("press {} to save", shown_key(key)));
        }
        Vec::new()
    }

    /// A key while the text line is open. The key of `editor-send` accepts the line, and the key
    /// of `editor-complete` completes a stream name. A key that types a character adds it. Else a
    /// key of `arrange-save`, `arrange-cancel` or `client-quit` runs that entry, and each other
    /// key edits the line as it edits an editor.
    fn line_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        if let Some(line) = self.edits.arrange_mut().and_then(Arrange::line_mut) {
            line.reason = None;
        }
        if printable(&key).is_none()
            && let Some(bound) = self.keys.keymap(KeyContext::Arrange).get(&key)
            && ["arrange-save", "arrange-cancel", "client-quit"].contains(&bound.entry.entry().name)
        {
            return self.arrange_entry(&bound);
        }
        let action = (printable(&key).is_none())
            .then(|| self.keymap().get(&key))
            .flatten()
            .map(|bound| bound.entry.entry().action(bound.arg_text()));
        let silent = self.keymap().silences(&key);
        let Some(line) = self.edits.arrange_mut().and_then(Arrange::line_mut) else {
            return Vec::new();
        };
        match action {
            Some(Action::Submit) => self.accept_line(),
            Some(Action::Complete) => line.complete(),
            Some(action) => edit_line(line.editor.textarea(), &action),
            // A name is one line, so no key breaks it.
            None if silent || key.code == KeyCode::Enter => {}
            None => {
                line.editor.textarea().input(input_key(key));
            }
        }
        Vec::new()
    }

    /// Accepts the text of the line.
    fn accept_line(&mut self) {
        let Some(mode) = self.edits.arrange_mut() else {
            return;
        };
        match mode.accept(&self.seen.layout) {
            Accepted::Refused => {}
            Accepted::Closed(shown, notice) => {
                if let Some(shown) = shown {
                    self.show_edit(shown);
                }
                if let Some(notice) = notice {
                    self.say(Level::Info, &notice, false);
                }
            }
            Accepted::SaveAs(name) => self.arrange_save_as(&name),
        }
    }

    /// Leaves the mode and saves the layout on the screen under `name`, as `/layout-save` does.
    fn arrange_save_as(&mut self, name: &LayoutName) {
        let Some(mode) = self.edits.take_arrange() else {
            return;
        };
        self.edits.forget_press();
        self.say_saved(&mode);
        self.run(Command::LayoutSave(name.as_str().to_owned()));
        // The save is the last one of the edit, so its end puts back nothing older.
        self.end_edit(false);
    }

    /// Opens a text line of `kind` that holds `text`.
    fn open_line(&mut self, kind: LineKind, text: &str) {
        let mut editor = EditorState::with_caps(std::sync::Arc::clone(&self.caps));
        editor.set_text(text);
        let streams = match kind {
            LineKind::Show(_) | LineKind::Omit(_) => self.core().snapshot().streams,
            _ => Vec::new(),
        };
        if let Some(mode) = self.edits.arrange_mut() {
            mode.line = Some(TextLine {
                kind,
                editor,
                streams,
                reason: None,
            });
        }
    }

    /// Opens the line of `arrange-rename`, `arrange-show`, `arrange-omit` or `arrange-save-as`,
    /// if the pick can take it. If not, the last row says why.
    fn start_line(&mut self, step: ArrangeAct) {
        let layout = &self.seen.layout.layout;
        let Some(mode) = self.edits.arrange_mut() else {
            return;
        };
        let (kind, text) = match step {
            ArrangeAct::SaveAs => (LineKind::SaveAs, String::new()),
            ArrangeAct::Show | ArrangeAct::Omit => {
                let Some(block) = mode.placed_pick() else {
                    return;
                };
                if !layout.holds(BlockKind::Output, &block) {
                    mode.message = Some(format!("{block} shows no streams"));
                    return;
                }
                let table = layout.table(&block);
                if step == ArrangeAct::Omit {
                    (LineKind::Omit(block), table.omit.to_texts().join(" "))
                } else {
                    let text = table.show.map(|show| show.to_texts().join(" "));
                    (LineKind::Show(block), text.unwrap_or_default())
                }
            }
            _ => {
                let Some(block) = mode.placed_pick() else {
                    return;
                };
                (LineKind::Name(block), String::new())
            }
        };
        self.open_line(kind, &text);
        if step == ArrangeAct::SaveAs {
            // The names that the server has now, to refuse a taken one.
            self.core().learn_layouts();
            self.sync();
        }
    }

    /// Runs the entry of `bound` in arrange mode, with its argument. `editor-undo` undoes the last
    /// change of the mode, and not the text of the editor.
    pub(crate) fn arrange_entry(&mut self, bound: &Bound) -> Vec<Effect> {
        if let Some(mode) = self.edits.arrange_mut() {
            mode.forget_message();
        }
        if bound.entry == EntryId::of("editor-undo") {
            self.arrange_act(ArrangeAct::Undo);
            return Vec::new();
        }
        let arg = bound.arg_text();
        crate::update::run_entry(self, bound.entry, arg)
    }

    /// The block in front of the neighbor on `side` of the pane of the picked block.
    fn neighbor_front(&self, side: Side) -> Option<BlockName> {
        let Some(Pick::Shown(name)) = self.edits.arrange()?.picked.as_ref() else {
            return None;
        };
        let solved = crate::geometry::solved_now(self);
        let pane = solved.pane_of(name)?;
        let other = neighbor(&solved, &shown(self.layout()), pane, side)?;
        crate::geometry::front(self, other).map(|block| block.name.clone())
    }

    /// Runs one step of arrange mode. The screen shows its result, and only
    /// [`ArrangeAct::Save`] or the accept of a save-as line saves it.
    pub(crate) fn arrange_act(&mut self, step: ArrangeAct) {
        if self.edits.arrange().is_some_and(|mode| mode.line.is_some()) {
            match step {
                ArrangeAct::Save => {
                    self.accept_line();
                    // A refused text keeps the line, and so the mode.
                    if self.edits.arrange().is_some_and(|mode| mode.line.is_some()) {
                        return;
                    }
                }
                ArrangeAct::Cancel => {
                    if let Some(mode) = self.edits.arrange_mut() {
                        mode.line = None;
                    }
                    return;
                }
                _ => return,
            }
        }
        self.end_border_drag();
        let borders = match step {
            ArrangeAct::Grow | ArrangeAct::Shrink => crate::geometry::solved_now(self).borders,
            _ => Vec::new(),
        };
        let neighbor = match step {
            ArrangeAct::Place(side) => self.neighbor_front(side),
            _ => None,
        };
        let layout = &self.seen.layout.layout;
        let Some(mode) = self.edits.arrange_mut() else {
            return;
        };
        let shown = match step {
            ArrangeAct::Save => return self.arrange_save(),
            ArrangeAct::Pick(slot) => {
                mode.pick(slot, layout, self.keys.keymap(KeyContext::Arrange));
                None
            }
            ArrangeAct::Cancel if mode.cancel() => None,
            ArrangeAct::Cancel => {
                self.edits.take_arrange();
                // A drag of a border ends with the mode.
                self.edits.forget_press();
                return self.end_edit(false);
            }
            ArrangeAct::Place(side) => mode.place_on(layout, side, neighbor),
            ArrangeAct::Stack => mode.place(layout, Place::With),
            ArrangeAct::Grow => mode.size(layout, &borders, 1),
            ArrangeAct::Shrink => mode.size(layout, &borders, -1),
            ArrangeAct::Hide => mode.hide(layout),
            ArrangeAct::Add => {
                mode.add();
                None
            }
            ArrangeAct::Undo => mode.undo(),
            ArrangeAct::ListUnshown => {
                if mode.unshown.is_empty() {
                    mode.message = Some(EACH_SHOWS.to_owned());
                } else {
                    // The box takes the release of a drag, so the drag ends here.
                    mode.end_drag();
                    mode.press = None;
                    self.modal = Some(Modal::unshown(&mode.unshown));
                }
                None
            }
            ArrangeAct::Rename | ArrangeAct::Show | ArrangeAct::Omit | ArrangeAct::SaveAs => {
                return self.start_line(step);
            }
        };
        if let Some(shown) = shown {
            self.show_edit(shown);
        }
    }

    /// A mouse event in arrange mode. The press keeps what it was on, and the release decides:
    /// on the same touch point or the same part of the last row, it runs it. In the same pane,
    /// it is a click, which picks. In another pane, it is the drop of a drag, which moves the
    /// block of the press: the block in front of the pane, or the block of the pressed name of
    /// a title row. A press on a rule, a divider or a title row below a rule starts the drag of
    /// that border, as outside the mode, and its release saves nothing.
    pub(crate) fn arrange_mouse(&mut self, mouse: MouseEvent) {
        let (column, row) = (mouse.column, mouse.row);
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let Some(overlay) = overlay(self) else {
                    return;
                };
                let hit = overlay.hit(column, row);
                self.edits.forget_press();
                let on_title = matches!(hit, Hit::Title { .. });
                let solved = crate::geometry::solved_now(self);
                let border = crate::geometry::border_at(&solved, column, row, on_title);
                // A press that takes no border can drag a block, also from a touch point or a
                // title row.
                let from = match &hit {
                    _ if border.is_some() => None,
                    Hit::Title {
                        block: Some(block), ..
                    } => Some(block.clone()),
                    Hit::Pane { pane } | Hit::Point { pane, .. } | Hit::Title { pane, .. } => {
                        overlay.pane(pane).and_then(|pane| pane.front.clone())
                    }
                    _ => None,
                };
                if border.is_some() {
                    let layout = self.layout().clone();
                    self.edits.start_drag(layout, border, column, row);
                }
                let Some(mode) = self.edits.arrange_mut() else {
                    return;
                };
                mode.forget_message();
                // A click ends the text line.
                mode.line = None;
                mode.mouse = None;
                mode.end_drag();
                if let Some(from) = from {
                    mode.start_drag(from, column, row);
                }
                mode.press = Some((hit, (column, row)));
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                if let Some(drag) = self.edits.drag_mut() {
                    // The edit of the mode is open, so the drag starts no edit of its own.
                    if let Some(layout) = drag.move_to(column, row) {
                        self.show_edit(layout);
                    }
                } else if let Some(mode) = self.edits.arrange_mut() {
                    mode.drag_to(column, row);
                }
            }
            MouseEventKind::Up(MouseButton::Left) => self.arrange_release(column, row),
            MouseEventKind::Moved => {
                if let Some(mode) = self.edits.arrange_mut() {
                    mode.mouse = Some((column, row));
                }
            }
            _ => {}
        }
    }

    /// Ends a drag of a border before a step of the mode, as a release does: a drag that
    /// changed the layout is one step of the undo list. The later reports of that press then
    /// move nothing.
    fn end_border_drag(&mut self) {
        let layout = &self.seen.layout.layout;
        let Some(from) = self.edits.drag().map(|drag| drag.from().clone()) else {
            return;
        };
        let released = self.edits.release(layout);
        let Some(mode) = self.edits.arrange_mut() else {
            return;
        };
        mode.press = None;
        if let Some(Release::Moved(refused)) = released {
            mode.resized(from, layout, refused);
        }
    }

    /// The release of the left button at the cell.
    fn arrange_release(&mut self, column: u16, row: u16) {
        let Some(overlay) = overlay(self) else {
            return;
        };
        let at = overlay.hit(column, row);
        let layout = &self.seen.layout.layout;
        let from = self.edits.drag().map(|drag| drag.from().clone());
        let released = self.edits.release(layout);
        let Some(mode) = self.edits.arrange_mut() else {
            return;
        };
        mode.mouse = Some((column, row));
        let Some((press, pressed)) = mode.press.take() else {
            return mode.end_drag();
        };
        // A release on the cell of the press is a click, also if the panes moved since then.
        let at = if pressed == (column, row) {
            press.clone()
        } else {
            at
        };
        // A border that moved is one step of the undo list, and the mode saves nothing.
        if let (Some(Release::Moved(refused)), Some(from)) = (released, from) {
            return mode.resized(from, layout, refused);
        }
        match (press, at) {
            (
                Hit::Point { pane, kind, place },
                Hit::Point {
                    pane: at,
                    kind: at_kind,
                    ..
                },
            ) if pane == at && kind == at_kind => {
                mode.end_drag();
                if let Some(shown) = mode.place_with(layout, place) {
                    self.show_edit(shown);
                }
            }
            (Hit::Row(Some(act)), Hit::Row(Some(at))) if act == at => self.arrange_act(act),
            (Hit::Unshown, Hit::Unshown) => self.arrange_act(ArrangeAct::ListUnshown),
            (Hit::Title { pane, block }, Hit::Title { pane: at, .. }) if pane == at => {
                mode.end_drag();
                let Some(view) = overlay.pane(&pane) else {
                    return;
                };
                // A click on a name picks that block. A click on another cell of the title row
                // is a click on the pane.
                if let Some(name) = block {
                    let ends = mode.picked.as_ref().map(Pick::block) == Some(&name);
                    mode.click(name, ends);
                } else if let Some(front) = view.front.clone() {
                    let ends = mode.picks_one_of(&view.blocks);
                    mode.click(front, ends);
                }
            }
            // A release in the pane of the press and on no point is a click on the pane, also
            // after a press on a point and for a release on the title row.
            (
                Hit::Pane { pane } | Hit::Point { pane, .. } | Hit::Title { pane, .. },
                Hit::Pane { pane: at } | Hit::Title { pane: at, .. },
            ) if pane == at => {
                mode.end_drag();
                if let Some(view) = overlay.pane(&pane)
                    && let Some(front) = view.front.clone()
                {
                    let ends = mode.picks_one_of(&view.blocks);
                    mode.click(front, ends);
                }
            }
            // A release off the place of the press is the drop of a drag, if the press started
            // one.
            (Hit::Pane { .. } | Hit::Point { .. } | Hit::Title { .. }, _) => {
                let solved = crate::geometry::solved_now(self);
                self.arrange_drop(&solved, column, row);
            }
            _ => mode.end_drag(),
        }
    }

    /// The release of a dragged block at the cell: the block goes to the pane there.
    fn arrange_drop(&mut self, solved: &Solved, column: u16, row: u16) {
        let Some(mode) = self.edits.arrange_mut() else {
            return;
        };
        mode.drag_to(column, row);
        let landing = mode.landing(solved);
        let place = landing.and_then(|(pane, drop)| {
            let target = crate::geometry::front(self, &pane)?.name.clone();
            Some(match drop {
                Drop::Stack => Place::With(target),
                Drop::Beside(side) => Place::Beside {
                    side,
                    anchors: vec![target],
                },
            })
        });
        let layout = &self.seen.layout.layout;
        let Some(mode) = self.edits.arrange_mut() else {
            return;
        };
        let Some(place) = place else {
            mode.end_drag();
            return;
        };
        if let Some(shown) = mode.drop(layout, place) {
            self.show_edit(shown);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_is_in_its_range() {
        let made = [0, 1, PICK_SLOTS, PICK_SLOTS + 1].map(|number| Slot::new(number).is_some());
        assert_eq!(made, [false, true, true, false]);
    }
}
