//! The geometry of the screen: the rectangle of each pane, the block that shows in it, the cells
//! of its title row, the cells of the world tabs and the anchor of a modal next to the editor. No
//! function keeps an answer or draws.

use mu_config::WorldName;
use mu_config::layout::{Area, Block, BlockKind, BlockName, Border, Dir, Placed, Solved, solve};
use mu_config::theme::Part;
use mu_model::{TabId, WorldId, WorldInfo, clean};
use ratatui::buffer::CellWidth;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Span;
use unicode_width::UnicodeWidthStr;

use crate::completion::Anchor;
use crate::model::Model;

/// The rectangle of each pane of the layout on the screen, in an area of `width` columns and
/// `height` rows.
#[must_use]
pub fn solved(model: &Model, width: u16, height: u16) -> Solved {
    let rows_of = |block: &BlockName, columns: u16| {
        model.editor(block).map_or(1, |state| {
            u16::try_from(state.rows(columns)).unwrap_or(u16::MAX)
        })
    };
    solve(model.layout(), Area::new(width, height), &rows_of)
}

/// The rectangle of each pane of the layout on the screen, in the area of the last frame. In
/// arrange mode, the last row is for the keys of the mode, and the row above it for the streams
/// that no pane shows, while there is one.
#[must_use]
pub fn solved_now(model: &Model) -> Solved {
    let (width, height) = model.screen.unwrap_or_default();
    let rows = model.edits.arrange().map_or(height, |mode| {
        height.saturating_sub(1 + u16::from(!mode.unshown().is_empty()))
    });
    solved(model, width, rows)
}

/// The area of the lines of `pane`, below its title row.
pub(crate) const fn content(pane: &Placed) -> Area {
    if pane.title {
        Area {
            x: pane.area.x,
            y: pane.area.y.saturating_add(1),
            width: pane.area.width,
            height: pane.area.height.saturating_sub(1),
        }
    } else {
        pane.area
    }
}

/// The border that a press at the cell takes: the one whose line holds the cell. A press on a
/// title row, which `on_title` says, takes the rule of rows above that row.
pub(crate) fn border_at(solved: &Solved, column: u16, row: u16, on_title: bool) -> Option<Border> {
    solved
        .borders
        .iter()
        .find(|border| {
            border.line.holds(column, row)
                || (border.dir == Dir::Rows
                    && on_title
                    && row > 0
                    && border.line.holds(column, row - 1))
        })
        .cloned()
}

/// The block of `pane` that shows: the one in front of its stack.
pub(crate) fn front<'a>(model: &Model, pane: &'a Placed) -> Option<&'a Block> {
    model.seen.layout.front_of(&pane.blocks)
}

/// Whether `pane` shows an output. Only outputs share a stack, so its first block tells.
pub(crate) fn holds_output(pane: &Placed) -> bool {
    pane.blocks
        .first()
        .is_some_and(|block| block.kind == BlockKind::Output)
}

/// The panes of `solved` that show an output, in the order of the screen: the parts of each split
/// from left to right, or from top to bottom.
pub(crate) fn output_places(solved: &Solved) -> impl Iterator<Item = &Placed> {
    solved.panes.iter().filter(|pane| holds_output(pane))
}

/// The pane that has the scroll keys by default: the pane whose stack holds the block of the pane
/// of the world, also behind another output. If the screen has no room for it, the first output
/// pane.
pub(crate) fn default_place<'a>(model: &Model, solved: &'a Solved) -> Option<&'a Placed> {
    solved
        .pane_of(&model.seen.world_block)
        .or_else(|| output_places(solved).next())
}

/// The pane that has the scroll keys: the pane whose stack holds the block that `scroll-next`
/// chose, or [`default_place`] if no output pane on the screen holds it. Another layout can give the
/// name to an editor.
pub(crate) fn scroll_place<'a>(model: &Model, solved: &'a Solved) -> Option<&'a Placed> {
    model
        .scroll_block
        .as_ref()
        .and_then(|block| solved.pane_of(block))
        .filter(|pane| holds_output(pane))
        .or_else(|| default_place(model, solved))
}

/// The block in front of the pane that has the scroll keys, or none with no output on the screen.
pub(crate) fn scroll_front(model: &Model) -> Option<BlockName> {
    let solved = solved_now(model);
    let place = scroll_place(model, &solved)?;
    front(model, place).map(|block| block.name.clone())
}

/// The text between two names of a title row, and between two world tabs.
pub(crate) const TITLE_GAP: &str = " ";

/// A block of a title row.
pub(crate) struct TitleCell<'a> {
    /// The block.
    pub(crate) block: &'a Block,
    /// The mark of the block in arrange mode, which shows before the name with [`TITLE_GAP`]
    /// between them.
    pub(crate) mark: Option<String>,
    /// The name of the block, in square brackets for the block that shows.
    pub(crate) name: String,
    /// The columns of the mark and of the name on the screen.
    pub(crate) columns: std::ops::Range<u16>,
}

/// Each block of the title row of `pane`, with its text and its columns on the screen. The
/// block `shown` has its name in square brackets. `mark` gives the mark of a block, which arrange
/// mode shows for each block of a stack.
pub(crate) fn title_cells_of<'a>(
    pane: &'a Placed,
    shown: Option<&BlockName>,
    mark: &dyn Fn(&BlockName) -> Option<String>,
) -> Vec<TitleCell<'a>> {
    let width = |text: &str| u16::try_from(text.width()).unwrap_or(u16::MAX);
    let gap = width(TITLE_GAP);
    let mut start = pane.area.x;
    pane.blocks
        .iter()
        .map(|block| {
            let name = if Some(&block.name) == shown {
                format!("[{}]", block.name)
            } else {
                block.name.to_string()
            };
            let mark = mark(&block.name);
            let lead = mark
                .as_deref()
                .map_or(0, |mark| width(mark).saturating_add(gap));
            let end = start.saturating_add(lead).saturating_add(width(&name));
            let cell = TitleCell {
                block,
                mark,
                name,
                columns: start..end,
            };
            start = end.saturating_add(gap);
            cell
        })
        .collect()
}

/// Each block of the title row of `pane`, as [`title_cells_of`] gives it for `model`. In
/// arrange mode, each block of a stack has its mark.
pub(crate) fn title_cells<'a>(model: &Model, pane: &'a Placed) -> Vec<TitleCell<'a>> {
    let shown = front(model, pane).map(|block| &block.name);
    if model.arranges() && pane.blocks.len() > 1 {
        let order = crate::arrange::shown(model.layout());
        let keymap = model.keys.keymap(mu_config::KeyContext::Arrange);
        title_cells_of(pane, shown, &|name| {
            crate::arrange::mark_of(&order, name, keymap)
        })
    } else {
        title_cells_of(pane, shown, &|_| None)
    }
}

/// The text between the names of the blocks and the names of the tabs in a title row.
pub(crate) const TAB_DIVIDER: &str = " | ";

/// A tab of a title row: its id, none for the tab `all` of a pane with no line yet, its text,
/// whether it is in front, and its columns on the screen.
pub(crate) struct TabCell {
    pub(crate) id: Option<TabId>,
    pub(crate) text: String,
    /// The draft mark after the name, or nothing.
    pub(crate) mark: String,
    pub(crate) front: bool,
    pub(crate) columns: std::ops::Range<u16>,
}

/// Each tab of the block in front of `pane`, after the names of the blocks and [`TAB_DIVIDER`]. The
/// tab in front has its name in square brackets. A block with a group and no line yet shows only
/// the tab `all`. A block with no group has none.
pub(crate) fn tab_cells(model: &Model, pane: &Placed) -> Vec<TabCell> {
    let Some(block) = front(model, pane) else {
        return Vec::new();
    };
    if model.layout().table(&block.name).group.is_none() {
        return Vec::new();
    }
    // A name can hold a character of more than one byte, so a cell takes the columns that the
    // terminal draws.
    let width = |text: &str| u16::try_from(text.width()).unwrap_or(u16::MAX);
    let blocks_end = title_cells(model, pane)
        .last()
        .map_or(pane.area.x, |cell| cell.columns.end);
    let mut start = blocks_end.saturating_add(width(TAB_DIVIDER));
    let draft_mark = &model.seen.configuration.target.draft_mark;
    let tabs: Vec<(Option<TabId>, &str, bool, &str)> = match model.tabs_of_block(&block.name) {
        [] => vec![(None, "all", true, "")],
        tabs => tabs
            .iter()
            .map(|tab| {
                let holds = model.holds_text_for(&block.name, tab);
                let mark = if holds { draft_mark.as_str() } else { "" };
                (Some(tab.id), tab.name.as_str(), tab.front, mark)
            })
            .collect(),
    };
    tabs.into_iter()
        .map(|(id, name, front, mark)| {
            let text = if front {
                format!("[{name}]")
            } else {
                name.to_owned()
            };
            let end = start
                .saturating_add(width(&text))
                .saturating_add(width(mark));
            let cell = TabCell {
                id,
                text,
                mark: mark.to_owned(),
                front,
                columns: start..end,
            };
            start = end.saturating_add(width(TITLE_GAP));
            cell
        })
        .collect()
}

/// A world tab: its world, its text and its columns on the screen. The text holds the
/// label, the mark of unseen lines and the counts of the sends.
pub(crate) struct WorldTabCell {
    pub(crate) world: WorldId,
    pub(crate) spans: Vec<Span<'static>>,
    pub(crate) columns: std::ops::Range<u16>,
}

/// Each world tab of `pane`, from its first column with [`TITLE_GAP`] between two of them. While
/// the client lists the worlds, there is none.
pub(crate) fn world_tab_cells(model: &Model, pane: &Placed) -> Vec<WorldTabCell> {
    if model.seen.listing {
        return Vec::new();
    }
    let gap = u16::try_from(TITLE_GAP.width()).unwrap_or(u16::MAX);
    let mut start = pane.area.x;
    model
        .seen
        .worlds
        .iter()
        .zip(1..)
        .map(|(world, place)| {
            let spans = tab_spans(model, place, world);
            // The draw places each grapheme by its cell width. The width of the whole text can be
            // another one, for example with a half-width voicing mark.
            let end = spans
                .iter()
                .flat_map(|span| span.styled_graphemes(Style::default()))
                .map(|grapheme| grapheme.symbol.cell_width())
                .fold(start, u16::saturating_add);
            let cell = WorldTabCell {
                world: world.id,
                spans,
                columns: start..end,
            };
            start = end.saturating_add(gap);
            cell
        })
        .collect()
}

/// The spans of the tab of `world`, which is the tab at `place`, from 1.
fn tab_spans(model: &Model, place: usize, world: &WorldInfo) -> Vec<Span<'static>> {
    let mark = if world.unseen { "*" } else { "" };
    // A name that is no world name has no game and no character, so it shows as it is.
    let label = world.name.parse::<WorldName>().map_or_else(
        |_| clean(&world.name),
        |name| clean(&model.seen.configuration.label.render(&name, place)),
    );
    let paced = world.paced.map_or_else(String::new, |paced| {
        format!(" (sending {}/{})", paced.current, paced.total)
    });
    // The first send is with the server. The ones after it wait for its reply, or for the end of
    // the paced send of the world.
    let waiting = match world.waiting {
        0 => String::new(),
        count => format!(" ({count} waiting)"),
    };
    let (text, part) = if model.seen.focus == Some(world.id) {
        (format!("[{label}]"), Part::TabFocus)
    } else {
        (label, Part::Tab)
    };
    let mut spans = vec![Span::styled(text, model.added(part))];
    if !mark.is_empty() {
        spans.push(Span::styled(mark, model.added(Part::TabUnseen)));
    }
    for count in [paced, waiting] {
        if !count.is_empty() {
            spans.push(Span::styled(count, model.added(Part::Tab)));
        }
    }
    spans
}

/// The area of the pane whose first block is `name` in `solved`.
pub(crate) fn model_input(solved: &Solved, name: &BlockName) -> Option<Area> {
    solved
        .panes
        .iter()
        .find(|pane| pane.blocks.first().is_some_and(|block| block.name == *name))
        .map(|pane| pane.area)
}

/// The anchor of a modal next to the editor pane `editor` of `solved` on a screen of `screen`: the
/// column of the editor, the row of the rule above it or else the first row of the editor, and the
/// row under the editor, or under the rule under it if a rule is there. With no editor, the bottom
/// left of the screen.
pub(crate) fn anchor_in(editor: Option<Area>, solved: &Solved, screen: Rect) -> Anchor {
    let Some(editor) = editor else {
        return Anchor {
            x: 0,
            above: screen.height,
            below: screen.height,
        };
    };
    let rules = mu_config::layout::rule_cells(solved, Area::new(screen.width, screen.height));
    let rule_at = |row: u16| {
        rules
            .iter()
            .any(|cell| cell.y == row && cell.x >= editor.x && cell.x < editor.x + editor.width)
    };
    let under = editor.y.saturating_add(editor.height);
    Anchor {
        x: editor.x,
        above: editor
            .y
            .checked_sub(1)
            .filter(|&row| rule_at(row))
            .unwrap_or(editor.y),
        below: if rule_at(under) {
            under.saturating_add(1)
        } else {
            under
        },
    }
}

/// The anchor of a modal next to the editor with the input focus, on the screen of the last
/// draw.
pub(crate) fn menu_anchor(model: &Model) -> Anchor {
    let screen = model.screen_rect();
    let solved = solved(model, screen.width, screen.height);
    anchor_in(model_input(&solved, &model.input_block()), &solved, screen)
}
