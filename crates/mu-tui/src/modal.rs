//! The modal: one box that the client draws over its panes. It is chrome, not a block of the
//! layout, so no pane moves for it. While it is open, the keys go to its own key context.

use mu_config::ansi::PLACEHOLDER;
use mu_config::layout::UnshownStream;
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::Style;
use unicode_width::UnicodeWidthStr;

use crate::completion::{Anchor, Menu};
use crate::draft_list::DraftList;
use crate::entry_view::{DETAIL_ROWS, EntryView, Row};
use crate::history_search::{self, Search};
use crate::links::split;
use crate::pane::page_step;
use crate::search_view::SearchView;
use crate::text_row::ELLIPSIS;
use crate::width::Profile;

/// The columns that a box in the center leaves free on the left and on the right of the screen.
const MARGIN_X: u16 = 2;
/// The rows that a box in the center leaves free above and below it.
const MARGIN_Y: u16 = 1;
/// The columns of a modal around its content: the frame and one column of padding on each side.
const CHROME_X: u16 = 4;
/// The rows of a modal around its content: the frame above and below.
const CHROME_Y: u16 = 2;
/// The most rows of a list next to the editor that a search text narrows.
const SEARCH_ROWS: u16 = 10;

/// The title of the box of the streams that no pane shows.
const UNSHOWN_TITLE: &str = "not shown";

/// The columns between a name and its reason in the box of the unshown streams.
const GAP: usize = 2;
/// The least columns of a cut name in that box, also where the reason then gets cut.
const LEAST_NAME: usize = 8;

/// Why no pane shows the stream of `each`.
fn reason(each: &UnshownStream) -> String {
    each.omitted_by.as_ref().map_or_else(
        || "no pane shows it".to_owned(),
        |block| format!("{block} omits it"),
    )
}

/// What a modal shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalKind {
    /// The entry view: the help or the list of commands.
    Entries,
    /// The completion menu above or below the editor.
    Completion,
    /// The history search above or below the editor.
    History,
    /// The search view above or below the editor.
    Search,
    /// The draft list above or below the editor.
    Drafts,
    /// The box of the streams that no pane shows, in arrange mode.
    Unshown,
}

/// The content of a modal.
#[derive(Clone, Debug)]
enum Content {
    /// The entry view.
    Entries(EntryView),
    /// The completion menu.
    Completion(Menu),
    /// The history search.
    History(Search),
    /// The search view.
    Search(Box<SearchView>),
    /// The draft list.
    Drafts(Box<DraftList>),
    /// The streams that no pane shows.
    Unshown(Vec<UnshownStream>),
}

/// A move of the selection of a modal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalMove {
    /// By this many rows: back for a negative count, forward for a positive one.
    Lines(i32),
    /// By this many pages. A page is the rows in view less one, and at least one row.
    Pages(i32),
    /// To the first row.
    Top,
    /// To the last row.
    Bottom,
}

impl ModalMove {
    /// The place that the move selects in a list of `count` rows, from the selected place `now`,
    /// with `rows` rows in view. The move stops at the first and the last row. With no selected
    /// place, a move forward selects the first row and a move back the last, and `Top` and
    /// `Bottom` select their own row. With no row, it gives no place.
    pub(crate) fn target(self, now: Option<usize>, count: usize, rows: usize) -> Option<usize> {
        let end = count.checked_sub(1)?;
        let Some(now) = now else {
            let forward = match self {
                Self::Lines(count) | Self::Pages(count) => count > 0,
                Self::Top => true,
                Self::Bottom => false,
            };
            return Some(if forward { 0 } else { end });
        };
        let by = |count: i32, size: usize| {
            let size = isize::try_from(size).unwrap_or(isize::MAX);
            isize::try_from(count)
                .unwrap_or(isize::MAX)
                .saturating_mul(size)
        };
        let delta = match self {
            Self::Lines(count) => by(count, 1),
            Self::Pages(count) => by(count, page_step(rows)),
            Self::Top => isize::MIN,
            Self::Bottom => isize::MAX,
        };
        Some(if delta < 0 {
            now.saturating_sub(delta.unsigned_abs())
        } else {
            now.saturating_add(delta.unsigned_abs()).min(end)
        })
    }
}

/// The open modal: its content, the row of the list on its first row, and the size of a
/// box in the center.
#[derive(Clone, Debug)]
pub struct Modal {
    content: Content,
    offset: usize,
    width: usize,
    height: usize,
}

impl Modal {
    /// The modal of `view`, at its first row. Its size is the size of the full help layout, the
    /// filter row and the detail area, so a later filter does not change it.
    #[must_use]
    pub fn new(view: EntryView) -> Self {
        let (width, height) = view.full_size();
        Self {
            content: Content::Entries(view),
            offset: 0,
            width,
            height,
        }
    }

    /// The modal of the completion menu `menu`, at its first row.
    #[must_use]
    pub const fn completion(menu: Menu) -> Self {
        Self {
            content: Content::Completion(menu),
            offset: 0,
            width: 0,
            height: 0,
        }
    }

    /// The modal of the history search `search`, at its last row.
    #[must_use]
    pub const fn history(search: Search) -> Self {
        let offset = search.row_count().saturating_sub(1);
        Self {
            content: Content::History(search),
            offset,
            width: 0,
            height: 0,
        }
    }

    /// The modal of the search view `view`.
    #[must_use]
    pub fn journal(view: SearchView) -> Self {
        Self {
            content: Content::Search(Box::new(view)),
            offset: 0,
            width: 0,
            height: 0,
        }
    }

    /// The modal of the draft list `list`.
    pub(crate) fn drafts(list: DraftList) -> Self {
        Self {
            content: Content::Drafts(Box::new(list)),
            offset: 0,
            width: 0,
            height: 0,
        }
    }

    /// The modal of the streams `unshown`, which no pane shows: each name and its reason.
    pub(crate) fn unshown(unshown: &[UnshownStream]) -> Self {
        let longest = |of: fn(&UnshownStream) -> usize| unshown.iter().map(of).max();
        let name = longest(|each| each.name.as_str().width()).unwrap_or(0);
        let reason = longest(|each| reason(each).width()).unwrap_or(0);
        Self {
            offset: 0,
            width: (name + GAP + reason).max(UNSHOWN_TITLE.width()),
            height: unshown.len(),
            content: Content::Unshown(unshown.to_vec()),
        }
    }

    /// Takes the new list of the box of the streams that no pane shows, at the same offset.
    pub(crate) fn set_unshown(&mut self, unshown: &[UnshownStream]) {
        let offset = self.offset;
        *self = Self::unshown(unshown);
        self.offset = offset;
    }

    /// The lines of the box of the streams that no pane shows in `width` columns, if the modal is
    /// that box. A name that leaves no room for the reasons is cut.
    pub(crate) fn unshown_lines(&self, width: usize, profile: &Profile) -> Option<Vec<String>> {
        let Content::Unshown(unshown) = &self.content else {
            return None;
        };
        let cut = |text: &str, room: usize| {
            if profile.width_of(text) <= room {
                return text.to_owned();
            }
            let (kept, _) = profile.cut(text, room.saturating_sub(profile.width(ELLIPSIS)), false);
            format!("{kept}{ELLIPSIS}")
        };
        let reasons: Vec<String> = unshown.iter().map(reason).collect();
        let longest = reasons.iter().map(|each| profile.width_of(each)).max()?;
        let room = width.saturating_sub(GAP + longest).max(LEAST_NAME);
        let names: Vec<String> = unshown
            .iter()
            .map(|each| cut(each.name.as_str(), room))
            .collect();
        let column = names.iter().map(|name| profile.width_of(name)).max()?;
        let lines = names.iter().zip(&reasons).map(|(name, reason)| {
            let pad = " ".repeat(column + GAP - profile.width_of(name));
            cut(&format!("{name}{pad}{reason}"), width)
        });
        Some(lines.collect())
    }

    /// What the modal shows.
    #[must_use]
    pub const fn kind(&self) -> ModalKind {
        match self.content {
            Content::Entries(_) => ModalKind::Entries,
            Content::Completion(_) => ModalKind::Completion,
            Content::History(_) => ModalKind::History,
            Content::Search(_) => ModalKind::Search,
            Content::Drafts(_) => ModalKind::Drafts,
            Content::Unshown(_) => ModalKind::Unshown,
        }
    }

    /// The title, on the top row of the frame.
    #[must_use]
    pub fn title(&self) -> &str {
        match &self.content {
            Content::Entries(view) => view.title(),
            Content::Completion(menu) => menu.title(),
            Content::History(_) => history_search::TITLE,
            Content::Search(view) => view.title(),
            Content::Drafts(list) => list.title(),
            Content::Unshown(_) => UNSHOWN_TITLE,
        }
    }

    /// The entry view, if the modal shows one.
    #[must_use]
    pub const fn view(&self) -> Option<&EntryView> {
        match &self.content {
            Content::Entries(view) => Some(view),
            _ => None,
        }
    }

    /// The entry view, to change.
    pub(crate) const fn view_mut(&mut self) -> Option<&mut EntryView> {
        match &mut self.content {
            Content::Entries(view) => Some(view),
            _ => None,
        }
    }

    /// The completion menu, if the modal shows one.
    #[must_use]
    pub const fn menu(&self) -> Option<&Menu> {
        match &self.content {
            Content::Completion(menu) => Some(menu),
            _ => None,
        }
    }

    /// The history search, if the modal shows one.
    #[must_use]
    pub const fn search(&self) -> Option<&Search> {
        match &self.content {
            Content::History(search) => Some(search),
            _ => None,
        }
    }

    /// The history search, to change.
    pub(crate) const fn search_mut(&mut self) -> Option<&mut Search> {
        match &mut self.content {
            Content::History(search) => Some(search),
            _ => None,
        }
    }

    /// The search view, if the modal shows one.
    #[must_use]
    pub const fn search_view(&self) -> Option<&SearchView> {
        match &self.content {
            Content::Search(view) => Some(view),
            _ => None,
        }
    }

    /// The search view, to change.
    pub(crate) const fn search_view_mut(&mut self) -> Option<&mut SearchView> {
        match &mut self.content {
            Content::Search(view) => Some(view),
            _ => None,
        }
    }

    /// The draft list, if the modal shows one.
    #[must_use]
    pub const fn draft_list(&self) -> Option<&DraftList> {
        match &self.content {
            Content::Drafts(list) => Some(list),
            _ => None,
        }
    }

    /// The draft list, to change.
    pub(crate) const fn draft_list_mut(&mut self) -> Option<&mut DraftList> {
        match &mut self.content {
            Content::Drafts(list) => Some(list),
            _ => None,
        }
    }

    /// Puts a modal that sits next to the editor at `anchor`. A box in the center keeps its place.
    pub(crate) const fn set_anchor(&mut self, anchor: Anchor) {
        match &mut self.content {
            Content::Entries(_) | Content::Unshown(_) => {}
            Content::Completion(menu) => menu.set_anchor(anchor),
            Content::History(search) => search.set_anchor(anchor),
            Content::Search(view) => view.set_anchor(anchor),
            Content::Drafts(list) => list.set_anchor(anchor),
        }
    }

    /// Adds `text`, which holds no line break, to the filter or the search text of the modal. The
    /// filter of the entry view gets no tab. The completion menu and the box of the unshown streams
    /// have no filter.
    pub(crate) fn type_text(&mut self, text: &str) {
        match &mut self.content {
            Content::Entries(view) => view.type_text(&text.replace('\t', "")),
            Content::Completion(_) | Content::Unshown(_) => {}
            Content::History(search) => search.type_text(text),
            Content::Search(view) => view.type_text(text),
            Content::Drafts(list) => list.type_text(text),
        }
    }

    /// Removes the last character of the filter or of the search text. The completion menu and the
    /// box of the unshown streams have no filter.
    pub(crate) fn erase(&mut self) {
        match &mut self.content {
            Content::Entries(view) => view.erase(),
            Content::Completion(_) | Content::Unshown(_) => {}
            Content::History(search) => search.erase(),
            Content::Search(view) => view.erase(),
            Content::Drafts(list) => list.erase(),
        }
    }

    /// Shows the first row of the list on the first row of the box.
    pub(crate) const fn scroll_to_top(&mut self) {
        self.offset = 0;
    }

    /// The count of the rows of the list.
    fn row_count(&self) -> usize {
        match &self.content {
            Content::Entries(view) => view.rows().len(),
            Content::Completion(menu) => menu.rows().len(),
            Content::History(search) => search.row_count(),
            Content::Search(view) => view.row_count(),
            Content::Drafts(list) => list.row_count(),
            Content::Unshown(lines) => lines.len(),
        }
    }

    /// The place of the selected row of the list.
    fn selected(&self) -> Option<usize> {
        match &self.content {
            Content::Entries(view) => view.selected(),
            Content::Completion(menu) => menu.selected(),
            Content::History(search) => search.selected(),
            Content::Search(view) => view.selected(),
            Content::Drafts(list) => list.selected(),
            Content::Unshown(_) => None,
        }
    }

    /// The place of the first row of the list in view, from 0.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }

    /// Whether the box sits in the center of the screen, and not next to the editor.
    const fn is_centered(&self) -> bool {
        matches!(self.content, Content::Entries(_) | Content::Unshown(_))
    }

    /// The box of the frame on a screen of `screen`. The entry view and the box of the
    /// unshown streams take the size of their content, inside the margin, in the center. Each other
    /// modal sits above or below its editor.
    /// Each of them always has room, because `view` closes one with
    /// none. In a release build, one with no room has an empty box.
    #[must_use]
    pub fn area(&self, screen: Rect) -> Rect {
        if !self.is_centered() {
            let area = self.area_at_editor(screen);
            debug_assert!(area.is_some(), "an open modal next to the editor has room");
            return area.unwrap_or_default();
        }
        let wanted_width = u16::try_from(self.width)
            .unwrap_or(u16::MAX)
            .saturating_add(CHROME_X);
        let wanted_height = u16::try_from(self.height)
            .unwrap_or(u16::MAX)
            .saturating_add(CHROME_Y);
        let width = wanted_width.min(screen.width.saturating_sub(2 * MARGIN_X));
        let height = wanted_height.min(screen.height.saturating_sub(2 * MARGIN_Y));
        Rect {
            x: screen.x + (screen.width - width) / 2,
            y: screen.y + (screen.height - height) / 2,
            width,
            height,
        }
    }

    /// The box of a modal that sits next to the editor. `None` for a box in the center, and for a
    /// modal with no room.
    fn area_at_editor(&self, screen: Rect) -> Option<Rect> {
        match &self.content {
            Content::Entries(_) | Content::Unshown(_) => None,
            Content::Completion(menu) => menu_area(menu, screen),
            Content::History(search) => search_area(search.text_count(), search.anchor(), screen),
            Content::Search(view) => lines_area(view, screen),
            Content::Drafts(list) => search_area(list.draft_count(), list.anchor(), screen),
        }
    }

    /// Whether the modal has room on a screen of `screen`. A box in the center always has room.
    /// A modal next to the editor has none if the screen has under 3 columns, or if its least rows
    /// fit neither above nor below the editor.
    #[must_use]
    pub fn has_room(&self, screen: Rect) -> bool {
        self.is_centered() || self.area_at_editor(screen).is_some()
    }

    /// The rows of the detail area on a screen of `screen`. A box with fewer than 2 rows of the
    /// list beside it has none, and only the entry view has one.
    #[must_use]
    pub fn detail_rows(&self, screen: Rect) -> usize {
        if self.kind() != ModalKind::Entries {
            return 0;
        }
        let inner = usize::from(self.area(screen).height.saturating_sub(CHROME_Y));
        if inner >= 1 + DETAIL_ROWS + 2 {
            DETAIL_ROWS
        } else {
            0
        }
    }

    /// The rows of the list that the modal shows on a screen of `screen`: the rows inside the
    /// frame less the filter row and the detail area, and at least 1. The completion menu and the
    /// box of the unshown streams have no filter row and no detail area.
    #[must_use]
    pub fn rows_in_view(&self, screen: Rect) -> usize {
        let inner = usize::from(self.area(screen).height.saturating_sub(CHROME_Y));
        if matches!(self.kind(), ModalKind::Completion | ModalKind::Unshown) {
            return inner.max(1);
        }
        inner.saturating_sub(1 + self.detail_rows(screen)).max(1)
    }

    /// Moves the offset by the fewest rows that bring the selected row into `rows` rows, then
    /// keeps it in the range from 0 to the last offset. The search view has its own rule,
    /// [`SearchView::fit`].
    pub(crate) fn fit(&mut self, rows: usize) {
        if let Content::Search(view) = &mut self.content {
            view.fit(rows);
            self.offset = view.offset();
            return;
        }
        if let Some(selected) = self.selected() {
            if selected < self.offset {
                // The heading of a group shows with its first entry, if two rows fit.
                let heading = selected.checked_sub(1).filter(|&above| {
                    rows > 1
                        && self
                            .view()
                            .is_some_and(|view| matches!(view.rows()[above], Row::Heading(_)))
                });
                self.offset = heading.unwrap_or(selected);
            } else if selected >= self.offset + rows {
                self.offset = selected + 1 - rows;
            }
        }
        self.offset = self.offset.min(self.row_count().saturating_sub(rows));
    }

    /// Moves the selection by `step` with `rows` rows in view, and the offset with it.
    pub(crate) fn move_selection(&mut self, step: ModalMove, rows: usize) {
        match &mut self.content {
            Content::Entries(view) => view.move_selection(step, rows),
            Content::Completion(menu) => menu.move_selection(step, rows),
            Content::History(search) => search.move_selection(step, rows),
            Content::Search(view) => view.move_selection(step, rows),
            Content::Drafts(list) => list.move_selection(step, rows),
            // The box has no selection, so a move scrolls it.
            Content::Unshown(lines) => {
                let offsets = lines.len().saturating_sub(rows) + 1;
                let offset = step.target(Some(self.offset), offsets, rows);
                self.offset = offset.unwrap_or(0);
            }
        }
        self.fit(rows);
    }
}

/// The box of the completion menu on a screen of `screen`, or none with no room. The menu needs
/// the rows of its frame and one row.
fn menu_area(menu: &Menu, screen: Rect) -> Option<Rect> {
    let (columns, rows) = menu.size();
    let columns = u16::try_from(columns).unwrap_or(u16::MAX);
    let rows = u16::try_from(rows).unwrap_or(u16::MAX);
    let wanted = (
        columns.saturating_add(CHROME_X),
        rows.saturating_add(CHROME_Y),
    );
    beside_editor(menu.anchor(), wanted, CHROME_Y + 1, screen)
}

/// The box of a list at `anchor` that a search text narrows, on a screen of `screen`, or none with
/// no room. It is as wide as the screen, and it needs the rows of its frame, the search row and one
/// row of the list. Its height comes from `count`, the rows of the list with no search text, so the
/// search text does not change it.
fn search_area(count: usize, anchor: Anchor, screen: Rect) -> Option<Rect> {
    let rows = u16::try_from(count).unwrap_or(u16::MAX);
    let anchor = Anchor {
        x: screen.x,
        ..anchor
    };
    let wanted = (screen.width, CHROME_Y + 1 + rows.clamp(1, SEARCH_ROWS));
    beside_editor(anchor, wanted, CHROME_Y + 2, screen)
}

/// The box of the search view on a screen of `screen`, or none with no room. It is as wide as the
/// screen, and it takes each row of its side of the editor. It needs the rows of its frame, the
/// search row and one row of the list.
fn lines_area(view: &SearchView, screen: Rect) -> Option<Rect> {
    let anchor = Anchor {
        x: screen.x,
        ..view.anchor()
    };
    beside_editor(anchor, (screen.width, u16::MAX), CHROME_Y + 2, screen)
}

/// The box of the size `wanted`, in columns and rows, next to the editor of `anchor` on a screen
/// of `screen`, or none with under 3 columns or under `least` rows. Above the editor, the bottom
/// row of the frame is the row above `anchor.above`, and the box stops at the first row of the
/// screen. With no room there, the top row of the frame is `anchor.below`, and the box stops at
/// the last row of the screen. The box is at most the width of the screen and moves left to stay
/// on it.
fn beside_editor(anchor: Anchor, wanted: (u16, u16), least: u16, screen: Rect) -> Option<Rect> {
    const LEAST_WIDTH: u16 = 3;
    if screen.width < LEAST_WIDTH {
        return None;
    }
    let width = wanted.0.min(screen.width);
    let x = anchor.x.min(screen.right() - width).max(screen.x);
    let above = anchor.above.clamp(screen.y, screen.bottom());
    if above - screen.y >= least {
        let height = wanted.1.min(above - screen.y);
        return Some(Rect::new(x, above - height, width, height));
    }
    let below = anchor.below.clamp(screen.y, screen.bottom());
    (screen.bottom() - below >= least).then(|| {
        let height = wanted.1.min(screen.bottom() - below);
        Rect::new(x, below, width, height)
    })
}

/// Adds `style`, the style of `modal-backdrop`, to each cell of `buffer`.
pub fn lay_backdrop(buffer: &mut Buffer, style: Style) {
    for cell in &mut buffer.content {
        add_style(cell, style);
    }
}

/// Adds `style` to a cell that can be a part of a picture. A kitty image placeholder keeps its
/// foreground color and its underline color, because the first holds the id of its image and the
/// second the id of its placement.
pub fn add_style(cell: &mut Cell, style: Style) {
    if split(cell.symbol()).1.starts_with(PLACEHOLDER) {
        cell.set_style(Style {
            fg: None,
            underline_color: None,
            ..style
        });
    } else {
        cell.set_style(style);
    }
}
