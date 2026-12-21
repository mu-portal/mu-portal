//! The geometry of the screen: the rectangle of each pane, the block that shows in it, the cells
//! of its title row and the anchor of a modal next to the editor. No function keeps an answer or
//! draws.

use mu_config::layout::{Area, Block, BlockId, Placed, Solved, solve};
use mu_model::TabId;
use ratatui::layout::Rect;
use unicode_width::UnicodeWidthStr;

use crate::completion::Anchor;
use crate::model::Model;

/// The rectangle of each pane of the layout on the screen, in an area of `width` columns and
/// `height` rows.
#[must_use]
pub fn solved(model: &Model, width: u16, height: u16) -> Solved {
    let rows_of = |id: &BlockId, columns: u16| {
        model.editor(id).map_or(1, |state| {
            u16::try_from(state.rows(columns)).unwrap_or(u16::MAX)
        })
    };
    solve(model.layout(), Area::new(width, height), &rows_of)
}

/// The rectangle of each pane of the layout on the screen, in the area of the last frame. In
/// arrange mode, the last row is for the keys of the mode.
#[must_use]
pub fn solved_now(model: &Model) -> Solved {
    let (width, height) = model.screen.unwrap_or_default();
    let rows = if model.arranges() {
        height.saturating_sub(1)
    } else {
        height
    };
    solved(model, width, rows)
}

/// The block of `pane` that shows: the one in front of its stack.
pub(crate) fn front<'a>(model: &Model, pane: &'a Placed) -> Option<&'a Block> {
    model.seen.layout.front_of(&pane.blocks)
}

/// The text between two names of a title row.
pub(crate) const TITLE_GAP: &str = " ";

/// Each block of the title row of `pane`, with its text and its columns on the screen. The
/// block that shows has its id in square brackets.
pub(crate) fn title_cells<'a>(
    model: &Model,
    pane: &'a Placed,
) -> Vec<(&'a Block, String, std::ops::Range<u16>)> {
    let shown = front(model, pane).map(|block| &block.id);
    let gap = u16::try_from(TITLE_GAP.len()).unwrap_or(u16::MAX);
    let mut start = pane.area.x;
    pane.blocks
        .iter()
        .map(|block| {
            let text = if Some(&block.id) == shown {
                format!("[{}]", block.id)
            } else {
                block.id.to_string()
            };
            let end = start.saturating_add(u16::try_from(text.len()).unwrap_or(u16::MAX));
            let cell = (block, text, start..end);
            start = end.saturating_add(gap);
            cell
        })
        .collect()
}

/// The text between the ids of the blocks and the names of the tabs in a title row.
pub(crate) const TAB_DIVIDER: &str = " | ";

/// A tab of a title row: its id, none for the tab `all` of a pane with no line yet, its text,
/// whether it is in front, and its columns on the screen.
pub(crate) struct TabCell {
    pub(crate) id: Option<TabId>,
    pub(crate) text: String,
    pub(crate) front: bool,
    pub(crate) columns: std::ops::Range<u16>,
}

/// Each tab of the block in front of `pane`, after the ids of the blocks and [`TAB_DIVIDER`]. The
/// tab in front has its name in square brackets. A block with a group and no line yet shows only
/// the tab `all`. A block with no group has none.
pub(crate) fn tab_cells(model: &Model, pane: &Placed) -> Vec<TabCell> {
    let Some(block) = front(model, pane) else {
        return Vec::new();
    };
    if model.layout().table(&block.id).group.is_none() {
        return Vec::new();
    }
    // A name can hold a character of more than one byte, so a cell takes the columns that the
    // terminal draws.
    let width = |text: &str| u16::try_from(text.width()).unwrap_or(u16::MAX);
    let blocks_end = title_cells(model, pane)
        .last()
        .map_or(pane.area.x, |(_, _, columns)| columns.end);
    let mut start = blocks_end.saturating_add(width(TAB_DIVIDER));
    let tabs: Vec<(Option<TabId>, &str, bool)> = match model.tabs_of_block(&block.id) {
        [] => vec![(None, "all", true)],
        tabs => tabs
            .iter()
            .map(|tab| (Some(tab.id), tab.name.as_str(), tab.front))
            .collect(),
    };
    tabs.into_iter()
        .map(|(id, name, front)| {
            let text = if front {
                format!("[{name}]")
            } else {
                name.to_owned()
            };
            let end = start.saturating_add(width(&text));
            let cell = TabCell {
                id,
                text,
                front,
                columns: start..end,
            };
            start = end.saturating_add(width(TITLE_GAP));
            cell
        })
        .collect()
}

/// The area of the pane whose first block is `id` in `solved`.
pub(crate) fn model_input(solved: &Solved, id: &BlockId) -> Option<Area> {
    solved
        .panes
        .iter()
        .find(|pane| pane.blocks.first().is_some_and(|block| block.id == *id))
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
    anchor_in(model_input(&solved, &model.input_id()), &solved, screen)
}
