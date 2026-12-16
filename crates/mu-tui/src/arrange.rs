//! Arrange mode: the player moves, stacks, adds, hides and resizes the blocks of the screen
//! with keys or with a drag, and sees each step. Enter saves, and Esc restores.

use mu_config::KeyContext;
use mu_config::layout::{
    Area, BLOCKS, Block, BlockId, BlockKind, Change, LINES_MAX, Layout, Place, Placed, REWRITTEN,
    Side, Solved, Step,
};
use termina::event::{KeyEvent, MouseButton, MouseEvent, MouseEventKind};

use crate::keymap::{Chord, Keymap};
use crate::model::{Level, Model};
use crate::registry::EntryId;
use crate::update::{ArrangeAct, Effect};

/// The count of slots that a pick entry can name: `arrange-pick-1` to `arrange-pick-26`.
const SLOTS: usize = 26;

/// What the player picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Pick {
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
    pub(crate) before: Layout,
    /// The layout before each change of the mode, and whether mu wrote the plan again before
    /// it, for the undo.
    undo: Vec<(Layout, bool)>,
    /// Whether a change of the mode made mu write the whole plan again.
    rewritten: bool,
    /// The picked block.
    pub(crate) picked: Option<Pick>,
    /// The second block, which the picked block goes beside.
    pub(crate) second: Option<BlockId>,
    /// Whether the last row lists the blocks that the layout can take.
    pub(crate) adding: bool,
    /// The reason of the last move that the layout rules refused.
    pub(crate) message: Option<String>,
    /// The block of a drag, and the cell of the mouse.
    pub(crate) drag: Option<(BlockId, u16, u16)>,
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
pub(crate) fn drop_target(
    solved: &Solved,
    from: &BlockId,
    column: u16,
    row: u16,
) -> Option<(Placed, Drop)> {
    let pane = solved.pane_at(column, row)?;
    if pane.blocks.iter().any(|block| &block.id == from) {
        return None;
    }
    Some((pane.clone(), drop_at(pane.area, column, row)))
}

impl Model {
    /// Starts arrange mode.
    pub(crate) fn start_arrange(&mut self) {
        self.arrange = Some(Arrange {
            before: self.layout().clone(),
            undo: Vec::new(),
            rewritten: false,
            picked: None,
            second: None,
            adding: false,
            message: None,
            drag: None,
        });
    }

    /// Whether arrange mode is on.
    #[must_use]
    pub fn arranges(&self) -> bool {
        self.arrange.is_some()
    }

    /// The last row of the screen in arrange mode: the reason of a refused move, the blocks
    /// that the layout can take, the pick, or the keys of the mode.
    pub(crate) fn arrange_row(&self) -> String {
        let Some(mode) = &self.arrange else {
            return String::new();
        };
        if let Some(message) = &mode.message {
            return message.clone();
        }
        let keymap = self.keys.keymap(KeyContext::Arrange);
        let count = shown(self.layout()).len();
        if mode.adding {
            let list: Vec<String> = addable(self.layout())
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
        match (&mode.picked, &mode.second) {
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

    /// Applies `change` in arrange mode. The screen shows the result, and nothing is saved. A
    /// change that the layout rules refuse changes nothing, and the last row shows the reason.
    fn arrange_change(&mut self, change: Change) {
        let before = self.layout().clone();
        let changed = before.apply(change);
        if self.arrange_show(before, changed)
            && let Some(mode) = &mut self.arrange
        {
            mode.picked = None;
            mode.second = None;
            mode.adding = false;
        }
    }

    /// Shows the result of a change of the mode to the layout `before`, and returns whether
    /// the change is good. A good change goes on the screen, and `before` goes on the undo
    /// list. A refused change changes nothing and shows its reason.
    fn arrange_show(
        &mut self,
        before: Layout,
        changed: Result<mu_config::layout::Changed, mu_config::layout::LayoutError>,
    ) -> bool {
        let (shown, rewritten, message) = match changed {
            Ok(changed) => (Some(changed.layout), changed.rewritten, None),
            Err(error) => (None, false, Some(error.to_string())),
        };
        let good = shown.is_some();
        if let Some(layout) = shown {
            self.show_layout(layout);
        }
        if let Some(mode) = &mut self.arrange {
            if good {
                mode.undo.push((before, mode.rewritten));
                mode.rewritten |= rewritten;
            }
            mode.message = message;
        }
        good
    }

    /// The change that places the pick with `place`.
    fn arrange_step(&self, pick: &Pick, place: Place) -> Option<Change> {
        match pick {
            Pick::New(kind, _) => Some(Change::Place(Step::new(
                *kind,
                pick.id().clone(),
                place,
                None,
            ))),
            Pick::Shown(id) => {
                let shown = self.layout().steps().iter().find(|step| &step.id == id)?;
                Some(Change::Place(Step::new(
                    shown.kind,
                    id.clone(),
                    place,
                    None,
                )))
            }
        }
    }

    /// Picks the block of slot `slot`, from 1, or names it as the second block. In the list of
    /// `arrange-add`, the slots after the blocks of the screen are the new blocks.
    fn arrange_pick(&mut self, slot: u8) {
        let blocks = shown(self.layout());
        let new_blocks = addable(self.layout());
        let key = pick_key(self.keys.keymap(KeyContext::Arrange), usize::from(slot))
            .unwrap_or_else(|| format!("slot {slot}"));
        let Some(mode) = &mut self.arrange else {
            return;
        };
        mode.message = None;
        let index = usize::from(slot.saturating_sub(1));
        if mode.adding {
            mode.adding = false;
            match index
                .checked_sub(blocks.len())
                .and_then(|at| new_blocks.get(at))
            {
                Some((kind, id)) => mode.picked = Some(Pick::New(*kind, id.clone())),
                None => mode.message = Some(format!("{key} is no block of the list")),
            }
            return;
        }
        let Some(block) = blocks.get(index) else {
            mode.message = Some(format!("{key} is no block of the screen"));
            return;
        };
        if mode.picked.is_none() {
            mode.picked = Some(Pick::Shown(block.id.clone()));
        } else {
            mode.second = Some(block.id.clone());
        }
    }

    /// Makes the picked block larger or smaller by one step.
    fn arrange_size(&mut self, steps: i32) {
        let Some(Pick::Shown(id)) = self.arrange.as_ref().and_then(|mode| mode.picked.clone())
        else {
            return;
        };
        let solved = crate::geometry::solved_now(self);
        let Some(border) = solved.borders.iter().find(|border| border.owner == id) else {
            if let Some(mode) = &mut self.arrange {
                mode.message = Some(format!("{id} takes no size"));
            }
            return;
        };
        let cells = border.owner_end.saturating_sub(border.owner_start);
        let before = self.layout().clone();
        let changed = before.resize_by(&id, steps, cells, border.total);
        self.arrange_show(before, changed);
    }

    /// Leaves the mode and saves the layout, if the mode changed it.
    fn arrange_save(&mut self) -> Vec<Effect> {
        let Some(mode) = self.arrange.take() else {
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

    /// Runs one step of arrange mode.
    pub(crate) fn arrange_act(&mut self, step: ArrangeAct) -> Vec<Effect> {
        let (picked, second) = self.arrange.as_ref().map_or((None, None), |mode| {
            (mode.picked.clone(), mode.second.clone())
        });
        match step {
            ArrangeAct::Pick(slot) => self.arrange_pick(slot),
            ArrangeAct::Save => return self.arrange_save(),
            ArrangeAct::Cancel => {
                let Some(mode) = &mut self.arrange else {
                    return Vec::new();
                };
                if mode.picked.is_some() || mode.adding {
                    mode.picked = None;
                    mode.second = None;
                    mode.adding = false;
                    mode.message = None;
                } else {
                    let before = mode.before.clone();
                    self.arrange = None;
                    self.show_layout(before);
                }
            }
            ArrangeAct::Place(side) => {
                if let (Some(pick), Some(second)) = (picked, second) {
                    let place = Place::Beside {
                        side,
                        anchors: vec![second],
                    };
                    if let Some(change) = self.arrange_step(&pick, place) {
                        self.arrange_change(change);
                    }
                }
            }
            ArrangeAct::Stack => {
                if let (Some(pick), Some(second)) = (picked, second)
                    && let Some(change) = self.arrange_step(&pick, Place::With(second))
                {
                    self.arrange_change(change);
                }
            }
            ArrangeAct::Grow => self.arrange_size(1),
            ArrangeAct::Shrink => self.arrange_size(-1),
            ArrangeAct::Hide => {
                if let Some(Pick::Shown(id)) = picked {
                    self.arrange_change(Change::Hide(id));
                }
            }
            ArrangeAct::Add => {
                if let Some(mode) = &mut self.arrange
                    && mode.picked.is_none()
                {
                    mode.adding = true;
                    mode.message = None;
                }
            }
            ArrangeAct::Undo => {
                let last = self.arrange.as_mut().and_then(|mode| {
                    let (layout, rewritten) = mode.undo.pop()?;
                    mode.rewritten = rewritten;
                    // The pick can name a block that the older layout does not hold.
                    mode.picked = None;
                    mode.second = None;
                    Some(layout)
                });
                if let Some(last) = last {
                    self.show_layout(last);
                }
            }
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
                if let (Some(mode), Some(from)) = (&mut self.arrange, from) {
                    mode.drag = Some((from, column, row));
                    mode.message = None;
                }
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                if let Some((_, at_column, at_row)) =
                    self.arrange.as_mut().and_then(|mode| mode.drag.as_mut())
                {
                    (*at_column, *at_row) = (column, row);
                }
            }
            MouseEventKind::Up(MouseButton::Left) => {
                let Some((from, _, _)) = self.arrange.as_mut().and_then(|mode| mode.drag.take())
                else {
                    return;
                };
                let Some((pane, drop)) = drop_target(&solved, &from, column, row) else {
                    return;
                };
                let Some(target) =
                    crate::geometry::front(self, &pane).map(|block| block.id.clone())
                else {
                    return;
                };
                let place = match drop {
                    Drop::Stack => Place::With(target),
                    Drop::Beside(side) => Place::Beside {
                        side,
                        anchors: vec![target],
                    },
                };
                if let Some(change) = self.arrange_step(&Pick::Shown(from), place) {
                    self.arrange_change(change);
                }
            }
            _ => {}
        }
    }
}
