//! Arrange mode: the player moves, stacks, adds, hides and resizes the blocks of the screen
//! with keys or with a drag, and sees each step. Enter saves, and Esc restores.

use mu_config::KeyContext;
use mu_config::layout::{
    Area, BLOCKS, Block, BlockId, BlockKind, Border, Change, Changed, LINES_MAX, Layout,
    LayoutError, Place, Placed, REWRITTEN, Side, Solved, Step,
};
use termina::event::{KeyEvent, MouseButton, MouseEvent, MouseEventKind};

use crate::keymap::{Chord, Keymap};
use crate::model::{Level, Model, World};
use crate::registry::EntryId;
use crate::update::{ArrangeAct, Effect};

/// The count of slots that a pick entry can name: `arrange-pick-1` to `arrange-pick-26`.
const SLOTS: usize = 26;

/// What the player picked.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Pick {
    /// A block of the screen.
    Shown(BlockId),
    /// A new block of this kind, with this id.
    New(BlockKind, BlockId),
}

impl Pick {
    fn id(&self) -> &BlockId {
        match self {
            Self::Shown(id) | Self::New(_, id) => id,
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

/// The state of arrange mode.
#[derive(Clone, Debug)]
pub(crate) struct Arrange {
    /// The layout from before the mode, which Esc restores.
    before: Layout,
    /// The layout before each change of the mode, and whether mu wrote the plan again before
    /// it, for the undo.
    undo: Vec<(Layout, bool)>,
    /// Whether a change of the mode made mu write the whole plan again.
    rewritten: bool,
    /// The picked block.
    picked: Option<Pick>,
    /// The second block, which the picked block goes beside.
    second: Option<BlockId>,
    /// Whether the last row lists the blocks that the layout can take.
    adding: bool,
    /// The reason of the last move that the layout rules refused.
    message: Option<String>,
    /// The block of a drag, and the cell of the mouse.
    drag: Option<(BlockId, u16, u16)>,
}

/// The key name of the first key of the entry `name` in `keymap`, if a key has it.
fn first_key(keymap: &Keymap, name: &str) -> Option<String> {
    let entry = EntryId::named(name)?;
    keymap
        .keys_of(entry)
        .into_iter()
        .find_map(Chord::name)
        .map(|name| name.to_string())
}

/// The key name of the first key that picks slot `slot`, from 1, if a key has it.
fn pick_key(keymap: &Keymap, slot: usize) -> Option<String> {
    first_key(keymap, &format!("arrange-pick-{slot}"))
}

/// The first key of each entry of `names` that has one, joined with `/`, or `None` if no entry
/// has a key.
fn keys_part(keymap: &Keymap, names: &[&str]) -> Option<String> {
    let keys: Vec<String> = names
        .iter()
        .filter_map(|name| first_key(keymap, name))
        .collect();
    (!keys.is_empty()).then(|| keys.join("/"))
}

/// The name of the pick keys: `a-z` if slots 1 to 26 are the letters `a` to `z`, else `marks`,
/// or `None` if no slot has a key.
fn picks_part(keymap: &Keymap) -> Option<&'static str> {
    let keys: Vec<Option<String>> = (1..=SLOTS).map(|slot| pick_key(keymap, slot)).collect();
    let letters = keys
        .iter()
        .zip('a'..='z')
        .all(|(key, letter)| key.as_deref() == Some(letter.encode_utf8(&mut [0; 4])));
    if letters {
        Some("a-z")
    } else if keys.iter().any(Option::is_some) {
        Some("marks")
    } else {
        None
    }
}

/// The last row of the mode with no pick: the keys and the word of each part. A part with
/// several entries, such as place, joins their first keys with `/`. The pick part says `a-z` or
/// `marks`. A part with no key is left out.
fn keys_row(keymap: &Keymap) -> String {
    let parts = [
        (keys_part(keymap, &["arrange-save"]), "save"),
        (keys_part(keymap, &["arrange-cancel"]), "cancel"),
        (picks_part(keymap).map(str::to_owned), "pick"),
        (keys_part(keymap, &PLACES), "place"),
        (keys_part(keymap, &["arrange-stack"]), "stack"),
        (
            keys_part(keymap, &["arrange-shrink", "arrange-grow"]),
            "size",
        ),
        (keys_part(keymap, &["arrange-hide"]), "hide"),
        (keys_part(keymap, &["arrange-add"]), "add"),
    ];
    joined(parts, "  ")
}

/// Each part of `parts` that has keys, as the keys and its words, joined with `separator`.
fn joined<const N: usize>(parts: [(Option<String>, &str); N], separator: &str) -> String {
    let shown: Vec<String> = parts
        .into_iter()
        .filter_map(|(keys, words)| Some(format!("{} {words}", keys?)))
        .collect();
    shown.join(separator)
}

/// The entries that place the pick beside the second block.
const PLACES: [&str; 4] = [
    "arrange-above",
    "arrange-below",
    "arrange-left",
    "arrange-right",
];

/// The blocks of the screen in the order of their pick slots.
pub(crate) fn shown(layout: &Layout) -> Vec<Block> {
    layout.tree().blocks().cloned().collect()
}

/// Each kind of block that the layout can still take, with the id of a new block of it.
pub(crate) fn addable(layout: &Layout) -> Vec<(BlockKind, BlockId)> {
    BLOCKS
        .iter()
        .filter(|row| layout.ids_of(row.kind).count() < row.max)
        .filter_map(|row| {
            let taken = |id: &str| layout.steps().iter().any(|step| step.id.as_str() == id);
            // A plan has at most `LINES_MAX` ids, so one of these candidates is free.
            let id = std::iter::once(row.id.to_owned())
                .chain((2..=LINES_MAX + 2).map(|number| format!("{}-{number}", row.id)))
                .find(|id| !taken(id))?;
            BlockId::new(&id).ok().map(|id| (row.kind, id))
        })
        .collect()
}

/// The mark of each block of `pane`, as the screen shows it: the first key that picks the slot
/// of the block, by its key name in uppercase. A block whose slot has no key has no mark.
pub(crate) fn marks(layout: &Layout, pane: &Placed, keymap: &Keymap) -> String {
    let all = shown(layout);
    pane.blocks
        .iter()
        .filter_map(|block| {
            let index = all.iter().position(|each| each.id == block.id)?;
            pick_key(keymap, index + 1).map(|key| key.to_uppercase())
        })
        .collect()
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
fn drop_target(solved: &Solved, from: &BlockId, column: u16, row: u16) -> Option<(Placed, Drop)> {
    let pane = solved.pane_at(column, row)?;
    if pane.blocks.iter().any(|block| &block.id == from) {
        return None;
    }
    Some((pane.clone(), drop_at(pane.area, column, row)))
}

/// The change of `layout` that places `pick` with `place`.
fn place_change(layout: &Layout, pick: &Pick, place: Place) -> Option<Change> {
    let kind = match pick {
        Pick::New(kind, _) => *kind,
        Pick::Shown(id) => layout.steps().iter().find(|step| &step.id == id)?.kind,
    };
    let step = Step::new(kind, pick.id().clone(), place, None);
    Some(Change::Place(step))
}

/// Each step that changes the layout gives the layout that goes on the screen, and each one but
/// `undo` takes `layout`, the layout on the screen now. It gives none for a step that does nothing,
/// and for a change that the layout rules refuse. After a refused change, the last row shows the
/// reason.
impl Arrange {
    /// The state at the start of the mode on `before`, the layout on the screen.
    pub(crate) const fn new(before: Layout) -> Self {
        Self {
            before,
            undo: Vec::new(),
            rewritten: false,
            picked: None,
            second: None,
            adding: false,
            message: None,
            drag: None,
        }
    }

    /// The layout from before the mode.
    pub(crate) fn into_before(self) -> Layout {
        self.before
    }

    /// The last row of the screen in arrange mode: the reason of a refused move, the blocks
    /// that `layout` can take, the pick, or the keys of the mode in `keymap`.
    fn row(&self, layout: &Layout, keymap: &Keymap) -> String {
        if let Some(message) = &self.message {
            return message.clone();
        }
        if self.adding {
            let count = shown(layout).len();
            let list: Vec<String> = addable(layout)
                .iter()
                .enumerate()
                .filter_map(|(index, (kind, _))| {
                    Some(format!(
                        "{} {}",
                        pick_key(keymap, count + index + 1)?,
                        kind.name()
                    ))
                })
                .collect();
            return format!("add: {}", list.join("  "));
        }
        match (&self.picked, &self.second) {
            (Some(pick), Some(second)) => {
                let text = joined(
                    [
                        (keys_part(keymap, &PLACES), "places it"),
                        (keys_part(keymap, &["arrange-stack"]), "stacks it"),
                    ],
                    ", ",
                );
                format!("{} to {second}: {text}", pick.id())
            }
            (Some(pick), None) => {
                let first = if picks_part(keymap) == Some("a-z") {
                    "a letter"
                } else {
                    "a mark"
                };
                let text = joined(
                    [
                        (
                            keys_part(keymap, &PLACES).map(|keys| format!("{first} and {keys}")),
                            "place it",
                        ),
                        (
                            keys_part(keymap, &["arrange-shrink", "arrange-grow"]),
                            "size it",
                        ),
                        (keys_part(keymap, &["arrange-hide"]), "hides it"),
                        (keys_part(keymap, &["arrange-cancel"]), "drops it"),
                    ],
                    ", ",
                );
                format!("{}: {text}", pick.id())
            }
            _ => keys_row(keymap),
        }
    }

    /// Applies `change` to `layout`. A good change also ends the pick and the list of
    /// `arrange-add`.
    fn change(&mut self, layout: &Layout, change: Change) -> Option<Layout> {
        let shown = self.take(layout, layout.apply(change))?;
        self.picked = None;
        self.second = None;
        self.adding = false;
        Some(shown)
    }

    /// Takes the result of a change to `layout`. After a good change, `layout` goes on the undo
    /// list. A refused change changes nothing but the message.
    fn take(&mut self, layout: &Layout, changed: Result<Changed, LayoutError>) -> Option<Layout> {
        match changed {
            Ok(changed) => {
                self.undo.push((layout.clone(), self.rewritten));
                self.rewritten |= changed.rewritten;
                self.message = None;
                Some(changed.layout)
            }
            Err(error) => {
                self.message = Some(error.to_string());
                None
            }
        }
    }

    /// Picks the block of slot `slot`, from 1, or names it as the second block. In the list of
    /// `arrange-add`, the slots after the blocks of the screen are the new blocks.
    fn pick(&mut self, slot: u8, layout: &Layout, keymap: &Keymap) {
        let blocks = shown(layout);
        let key = pick_key(keymap, usize::from(slot)).unwrap_or_else(|| format!("slot {slot}"));
        self.message = None;
        let index = usize::from(slot.saturating_sub(1));
        if self.adding {
            self.adding = false;
            let new = index
                .checked_sub(blocks.len())
                .and_then(|at| addable(layout).into_iter().nth(at));
            match new {
                Some((kind, id)) => self.picked = Some(Pick::New(kind, id)),
                None => self.message = Some(format!("{key} is no block of the list")),
            }
            return;
        }
        let Some(block) = blocks.get(index) else {
            self.message = Some(format!("{key} is no block of the screen"));
            return;
        };
        if self.picked.is_none() {
            self.picked = Some(Pick::Shown(block.id.clone()));
        } else {
            self.second = Some(block.id.clone());
        }
    }

    /// Places the pick by the second block, as `place` says for that block. With no pick or no
    /// second block, it does nothing.
    fn place(&mut self, layout: &Layout, place: impl FnOnce(BlockId) -> Place) -> Option<Layout> {
        let (pick, second) = (self.picked.as_ref()?, self.second.clone()?);
        let change = place_change(layout, pick, place(second))?;
        self.change(layout, change)
    }

    /// Makes the picked block larger or smaller by `steps` steps. `borders` are the borders of
    /// the screen.
    fn size(&mut self, layout: &Layout, borders: &[Border], steps: i32) -> Option<Layout> {
        let Some(Pick::Shown(id)) = &self.picked else {
            return None;
        };
        let Some(border) = borders.iter().find(|border| border.owner == *id) else {
            self.message = Some(format!("{id} takes no size"));
            return None;
        };
        let cells = border.owner_end.saturating_sub(border.owner_start);
        let changed = layout.resize_by(id, steps, cells, border.total);
        self.take(layout, changed)
    }

    /// Hides the picked block of the screen.
    fn hide(&mut self, layout: &Layout) -> Option<Layout> {
        let Some(Pick::Shown(id)) = &self.picked else {
            return None;
        };
        let change = Change::Hide(id.clone());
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
        let (layout, rewritten) = self.undo.pop()?;
        self.rewritten = rewritten;
        // The pick can name a block that the older layout does not hold.
        self.picked = None;
        self.second = None;
        Some(layout)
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
    fn start_drag(&mut self, from: BlockId, column: u16, row: u16) {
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
        self.change(layout, change)
    }

    /// Ends the drag with no change.
    fn end_drag(&mut self) {
        self.drag = None;
    }
}

impl Model {
    /// Starts arrange mode.
    pub(crate) fn start_arrange(&mut self) {
        let layout = self.layout().clone();
        self.edits.start_arrange(layout);
    }

    /// Whether arrange mode is on.
    #[must_use]
    pub const fn arranges(&self) -> bool {
        self.edits.arrange().is_some()
    }

    /// The last row of the screen in arrange mode.
    pub(crate) fn arrange_row(&self) -> String {
        self.edits.arrange().map_or_else(String::new, |mode| {
            mode.row(self.layout(), self.keys.keymap(KeyContext::Arrange))
        })
    }

    /// Leaves the mode and saves the layout, if the mode changed it.
    fn arrange_save(&mut self) -> Vec<Effect> {
        let Some(mode) = self.edits.take_arrange() else {
            return Vec::new();
        };
        if &mode.before == self.layout() {
            return Vec::new();
        }
        if mode.rewritten {
            self.notice(Level::Info, REWRITTEN);
        }
        self.save_shown()
    }

    /// A key in arrange mode. The arrange keymap gives its entry, and no key reaches the editor.
    /// A key with no entry cancels a quit that a key armed.
    pub(crate) fn arrange_key(&mut self, key: KeyEvent) -> Vec<Effect> {
        if let Some(entry) = self.keys.keymap(KeyContext::Arrange).get(&key) {
            return self.arrange_entry(entry);
        }
        self.keys.disarm_key();
        Vec::new()
    }

    /// Runs `entry` in arrange mode. `undo` undoes the last change of the mode, and not the text
    /// of the editor. Each entry but `quit` and `leader` cancels a quit that a key armed, and
    /// `undo` does it here because it does not run through `run_entry`.
    pub(crate) fn arrange_entry(&mut self, entry: EntryId) -> Vec<Effect> {
        if entry == EntryId::of("undo") {
            self.keys.disarm_key();
            return self.arrange_act(ArrangeAct::Undo);
        }
        crate::update::run_entry(self, entry, None)
    }

    /// Runs one step of arrange mode. The screen shows its result, and only
    /// [`ArrangeAct::Save`] saves it.
    pub(crate) fn arrange_act(&mut self, step: ArrangeAct) -> Vec<Effect> {
        let borders = match step {
            ArrangeAct::Grow | ArrangeAct::Shrink => crate::geometry::solved_now(self).borders,
            _ => Vec::new(),
        };
        let layout = self.layouts.of(self.session.focused().map(World::id));
        let Some(mode) = self.edits.arrange_mut() else {
            return Vec::new();
        };
        let shown = match step {
            ArrangeAct::Save => return self.arrange_save(),
            ArrangeAct::Pick(slot) => {
                mode.pick(slot, layout, self.keys.keymap(KeyContext::Arrange));
                None
            }
            ArrangeAct::Cancel if mode.cancel() => None,
            ArrangeAct::Cancel => self.edits.take_arrange().map(Arrange::into_before),
            ArrangeAct::Place(side) => mode.place(layout, |second| Place::Beside {
                side,
                anchors: vec![second],
            }),
            ArrangeAct::Stack => mode.place(layout, Place::With),
            ArrangeAct::Grow => mode.size(layout, &borders, 1),
            ArrangeAct::Shrink => mode.size(layout, &borders, -1),
            ArrangeAct::Hide => mode.hide(layout),
            ArrangeAct::Add => {
                mode.add();
                None
            }
            ArrangeAct::Undo => mode.undo(),
        };
        if let Some(shown) = shown {
            self.show_layout(shown);
        }
        Vec::new()
    }

    /// A mouse event in arrange mode: a drag from one block onto another moves the first.
    pub(crate) fn arrange_mouse(&mut self, mouse: MouseEvent) {
        let solved = crate::geometry::solved_now(self);
        let (column, row) = (mouse.column, mouse.row);
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                let from = solved
                    .pane_at(column, row)
                    .and_then(|pane| crate::geometry::front(self, pane))
                    .map(|block| block.id.clone());
                if let (Some(mode), Some(from)) = (self.edits.arrange_mut(), from) {
                    mode.start_drag(from, column, row);
                }
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                if let Some(mode) = self.edits.arrange_mut() {
                    mode.drag_to(column, row);
                }
            }
            MouseEventKind::Up(MouseButton::Left) => self.arrange_drop(&solved, column, row),
            _ => {}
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
            let target = crate::geometry::front(self, &pane)?.id.clone();
            Some(match drop {
                Drop::Stack => Place::With(target),
                Drop::Beside(side) => Place::Beside {
                    side,
                    anchors: vec![target],
                },
            })
        });
        let layout = self.layouts.of(self.session.focused().map(World::id));
        let Some(mode) = self.edits.arrange_mut() else {
            return;
        };
        let Some(place) = place else {
            mode.end_drag();
            return;
        };
        if let Some(shown) = mode.drop(layout, place) {
            self.show_layout(shown);
        }
    }
}
