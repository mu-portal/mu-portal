//! [`view`]: draws the model. The solver of `mu-config` gives the rectangle of each pane of the
//! layout, and one function draws each kind of block.

use mu_config::KeyContext;
use mu_config::layout::{Area, BLOCKS, BlockKind, BlockName, Border, Dir, Placed, Solved};
use mu_config::theme::Part;
use ratatui::Frame;
use ratatui::buffer::{Buffer, CellDiffOption, CellWidth};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block as Boxed, BorderType, Clear, LineGauge, Paragraph};

use crate::arrange_view::{
    Form, FrameKind, KEY_GAP, Mark, PaneView, Row, SEPARATOR, UNSHOWN_WORD, UnshownRow,
};
use crate::draft_list::DraftList;
use crate::editor::{Editor, EditorState};
use crate::entry_view::EntryView;
use crate::entry_view::filter_line;
use crate::geometry::{
    TAB_DIVIDER, TITLE_GAP, anchor_in, content, default_place, front, model_input, scroll_place,
    solved_now, tab_cells, title_cells, world_tab_cells,
};
use crate::history_search::{self, Search};
use crate::model::{MIN_COLUMNS, MIN_ROWS, Model};
use crate::pane::{OutputPane, draw_text, style_of};
use crate::question::{TITLE, keys_row};
use crate::search_view::SearchView;
use crate::text_row::ELLIPSIS;
use crate::width::Profile;
use crate::window::{Status, part_of};
use crate::wrap::wrap;
use mu_model::{LoadInfo, Snapshot, Target};
use tui_big_text::{BigText, PixelSize};
use unicode_width::UnicodeWidthStr;

/// The function that draws the pane of one kind of block.
type Draw = fn(&mut Model, &Placed, &mut Frame);

/// The draw function of each block of the catalog.
const DRAWS: &[(BlockKind, Draw)] = &[
    (BlockKind::Tabs, draw_tabs),
    (BlockKind::Output, draw_output),
    (BlockKind::Editor, draw_editor),
    (BlockKind::Statusline, draw_statusline),
];

/// The word of each block kind that has a draw function, in the order of the table.
#[must_use]
pub fn drawn_blocks() -> Vec<&'static str> {
    DRAWS.iter().map(|(kind, _)| kind.word()).collect()
}

/// The word of each block kind of the catalog, in its order.
#[must_use]
pub fn catalog_blocks() -> Vec<&'static str> {
    BLOCKS.iter().map(|row| row.word).collect()
}

const fn rect(area: Area) -> Rect {
    Rect::new(area.x, area.y, area.width, area.height)
}

/// Draws the rule cells of `solved`, each with its box character. The cells of the active
/// border have the style `rule-active`, and each other cell has the style `rule`.
fn draw_rules(model: &Model, solved: &Solved, frame: &mut Frame) {
    let style = model.part(Part::Rule);
    let accent = model.part(Part::RuleActive);
    let active = active_line(model, solved);
    let area = frame.area();
    let buffer = frame.buffer_mut();
    for cell in mu_config::layout::rule_cells(solved, Area::new(area.width, area.height)) {
        let lit = active.is_some_and(|line| line.holds(cell.x, cell.y));
        if let Some(each) = buffer.cell_mut((cell.x, cell.y)) {
            each.set_char(cell.mark)
                .set_style(if lit { accent } else { style });
        }
    }
}

/// The label of the bound editor `name` of `columns` columns, with one blank cell on each side,
/// and its style. None for an editor with no binding, for an empty label and for no room.
fn target_label(model: &Model, name: &BlockName, columns: usize) -> Option<(String, Style)> {
    let target = model.seen.targets.get(name)?;
    let settings = &model.seen.configuration.target;
    let profile = &model.caps.profile;
    // One cell of the line on the left and the two blank cells take 3 columns.
    let room = columns.checked_sub(3).filter(|room| *room > 0)?;
    let open = || {
        let info = model.added(Part::NoticeInfo);
        info.patch(model.added(Part::EditorTargetOpen))
    };
    let (text, style) = match target {
        Target::Conversation(conversation) => {
            let mut text = settings.label.render(&conversation.tab);
            if profile.width_of(&text) > room && conversation.persons.len() > 1 {
                text = settings.label.render(&conversation.short_tab());
            }
            (text, model.added(Part::EditorTarget))
        }
        Target::All => (settings.new_page.clone(), open()),
        Target::Missing => (settings.no_target.clone(), open()),
    };
    if text.is_empty() {
        return None;
    }
    if profile.width_of(&text) <= room {
        return Some((format!(" {text} "), style));
    }
    let short = room.saturating_sub(profile.width_of(ELLIPSIS));
    let (kept, _) = profile.cut(&text, short, false);
    Some((format!(" {kept}{ELLIPSIS} "), style))
}

/// Draws the label of each bound editor at the left end of the line below it.
fn draw_editor_targets(model: &Model, solved: &Solved, frame: &mut Frame) {
    for (pane, name) in editor_panes(solved) {
        let Some(row) = line_below(solved, pane) else {
            continue;
        };
        let Some((label, style)) = target_label(model, name, usize::from(pane.width)) else {
            continue;
        };
        let width = model.caps.profile.width_of(&label);
        frame
            .buffer_mut()
            .set_stringn(pane.x + 1, row, &label, width, style);
    }
}

/// Draws the readout of each editor with text on the divider line below it, or else on the one
/// above it, at the right end of the columns of the editor. A label takes its columns first.
fn draw_editor_counts(model: &Model, solved: &Solved, frame: &mut Frame) {
    let settings = &model.seen.configuration.counts;
    for (pane, name) in editor_panes(solved) {
        let Some(counts) = model.editor(name).map(EditorState::counts) else {
            continue;
        };
        if counts.is_empty() {
            continue;
        }
        let Some(row) = counts_row(solved, pane) else {
            continue;
        };
        let columns = usize::from(pane.width);
        // The label of a bound editor and the cell of the line left of it are on the line below.
        let taken = line_below(solved, pane)
            .filter(|below| *below == row)
            .and_then(|_| target_label(model, name, columns))
            .map_or(0, |(label, _)| model.caps.profile.width_of(&label) + 1);
        let room = columns.saturating_sub(taken);
        let Some(readout) = counts.readout(settings, room, &model.caps.profile) else {
            continue;
        };
        let style = if readout.over {
            let warning = model.added(Part::NoticeWarning);
            warning.patch(model.added(Part::EditorCountOver))
        } else {
            model.added(Part::EditorCount)
        };
        // The readout is narrower than the editor, and one cell of the line stays on its right.
        let width = model.caps.profile.width_of(&readout.text);
        let column = pane.x + u16::try_from(columns - 1 - width).unwrap_or_default();
        frame
            .buffer_mut()
            .set_stringn(column, row, &readout.text, width, style);
    }
}

/// The area and the name of each editor on the screen.
fn editor_panes(solved: &Solved) -> impl Iterator<Item = (Area, &BlockName)> {
    solved.panes.iter().filter_map(|pane| {
        let block = pane.blocks.first()?;
        (block.kind == BlockKind::Editor).then_some((pane.area, &block.name))
    })
}

/// Whether a divider line spans the editor of `area` on the row `row`. A column line that holds
/// one of its columns does not.
fn spans(solved: &Solved, area: Area, row: u16) -> bool {
    let right = (area.x + area.width).saturating_sub(1);
    solved
        .dividers
        .iter()
        .any(|line| line.holds(area.x, row) && line.holds(right, row))
}

/// The row of the divider line below the editor of `area`.
fn line_below(solved: &Solved, area: Area) -> Option<u16> {
    let below = area.y + area.height;
    spans(solved, area, below).then_some(below)
}

/// The row of the divider line below the editor of `area`, or else of the one above it. A line
/// that is below another editor is the line of that editor.
fn counts_row(solved: &Solved, area: Area) -> Option<u16> {
    if let Some(below) = line_below(solved, area) {
        return Some(below);
    }
    let above = area
        .y
        .checked_sub(1)
        .filter(|row| spans(solved, area, *row))?;
    let taken = editor_panes(solved).any(|(other, _)| {
        other.y + other.height == above
            && other.x < area.x + area.width
            && area.x < other.x + other.width
    });
    (!taken).then_some(above)
}

/// The line of the active border of `solved`. During a drag, that is the border of the drag
/// in this solve. Else it is the border under the mouse, if a drag can move it.
fn active_line(model: &Model, solved: &Solved) -> Option<Area> {
    if let Some(drag) = model.edits.drag() {
        // The border of the drag keeps the line of the press, so its line in this solve is
        // found by its direction, its owner and the side of its owner.
        let dragged = drag.border()?;
        return solved
            .borders
            .iter()
            .find(|border| {
                border.dir == dragged.dir
                    && border.owner == dragged.owner
                    && border.owner_first == dragged.owner_first
            })
            .map(|border| border.line);
    }
    let (column, row) = model.edits.hover()?;
    solved
        .borders
        .iter()
        .find(|border| border.line.holds(column, row) && movable(model, border))
        .map(|border| border.line)
}

/// True if a drag can move `border`: the layout takes a new size for its owner.
fn movable(model: &Model, border: &Border) -> bool {
    let at = match border.dir {
        Dir::Columns => border.line.x,
        Dir::Rows => border.line.y,
    };
    model
        .layout()
        .resize_border(&border.owner, border.cells_at(at), border.total)
        .is_ok()
}

/// Draws `model` on `frame`. A pane render can store what it drew in its state. The terminal
/// cursor goes to the insertion point of the editor with the input focus. On a screen under the
/// minimum, the frame holds only one row and no cursor. While the journal loads, a bigger screen
/// holds only its box. While a quit waits for its answer, the frame has no cursor.
/// `Model::resize` takes the size of the frame first. On the first frame under the minimum, it ends
/// what that row cannot show.
pub fn view(model: &mut Model, frame: &mut Frame) {
    let area = frame.area();
    model.resize(area.width, area.height);
    model.album.start_frame();
    model.links.clear();
    model.at_newest.clear();
    if model.too_small() {
        draw_too_small(model, frame);
        return;
    }
    // The changes of the events of a load wait for its end.
    if model.seen.load.is_some() {
        model.sync();
    }
    if let Some(load) = model.seen.load {
        draw_load(model, load, frame);
        return;
    }
    let solved = solved_now(model);
    draw_rules(model, &solved, frame);
    for pane in &solved.panes {
        let Some(kind) = pane.blocks.first().map(|block| block.kind) else {
            continue;
        };
        if let Some((_, draw)) = DRAWS.iter().find(|(each, _)| *each == kind) {
            draw(model, pane, frame);
        }
    }
    if !model.arranges() {
        draw_editor_targets(model, &solved, frame);
        draw_editor_counts(model, &solved, frame);
    }
    draw_alert_bar(model, &solved, frame);
    draw_scroll_title(model, &solved, frame);
    if model.arranges() {
        draw_arrange(model, frame);
    }
    let anchor = anchor_in(model_input(&solved, &model.input_block()), &solved, area);
    if let Some(open) = model.modal.as_mut() {
        open.set_anchor(anchor);
    }
    model.follow_draft_list();
    // A resize or a growing editor can leave a modal next to the editor no room. It closes, so no
    // key goes to a modal that is not drawn.
    if model
        .modal
        .as_ref()
        .is_some_and(|open| !open.has_room(area))
    {
        model.modal = None;
    }
    drop_covered(model, &solved, area);
    draw_modal(model, frame);
    if model.asks_to_leave {
        draw_question(model, frame);
    }
}

/// Takes each pane that the search view covers, also in part, out of the panes that show their
/// newest row. A dialog over a part of the screen changes nothing.
fn drop_covered(model: &mut Model, solved: &Solved, screen: Rect) {
    let Some(open) = model
        .modal
        .as_ref()
        .filter(|open| open.search_view().is_some())
    else {
        return;
    };
    let cover = open.area(screen);
    let covered: Vec<_> = solved
        .panes
        .iter()
        .filter(|pane| rect(pane.area).intersects(cover))
        .filter_map(|pane| model.pane_of_block(&front(model, pane)?.name))
        .collect();
    model.at_newest.retain(|pane| !covered.contains(pane));
}

/// The question of a quit in its short form, while the quit waits for its answer.
fn short_question(model: &Model) -> Option<String> {
    let keymap = model.keys.keymap(KeyContext::Confirm);
    model.asks_to_leave.then(|| model.losses().short(keymap))
}

/// The one row of a screen under the minimum: the short question of a quit, or else the size that
/// the client needs. The frame sets no cursor, so the cursor hides.
fn draw_too_small(model: &Model, frame: &mut Frame) {
    let area = frame.area();
    let text = short_question(model).unwrap_or_else(|| {
        format!(
            "need {}x{}, have {}x{}",
            MIN_COLUMNS, MIN_ROWS, area.width, area.height
        )
    });
    let row = Rect {
        height: area.height.min(1),
        ..area
    };
    frame.render_widget(Paragraph::new(text), row);
}

/// The columns of the box of a load, and its rows with a last part of one row, with its frame.
const LOAD_BOX: (u16, u16) = (44, 5);

/// The box of `load` in the middle of an empty screen: the bar, the count, and the
/// short question of a quit or else `disconnected` with its cause. The box grows with that
/// text up to the height of the screen, and marks a text that it cuts. The frame sets no cursor,
/// so the cursor hides.
fn draw_load(model: &Model, load: LoadInfo, frame: &mut Frame) {
    let (columns, rows) = LOAD_BOX;
    let state = short_question(model).or_else(|| {
        let cause = model.seen.lost.as_deref()?;
        Some(format!(
            "disconnected: {}",
            cause.replace(char::is_control, " ")
        ))
    });
    let text = state.unwrap_or_default();
    // The frame and the padding take 2 columns each.
    let width = frame.area().width.min(columns).saturating_sub(4);
    let mut wrapped = Vec::new();
    wrap(&text, width, &model.caps.profile, &mut wrapped);
    // The last part takes each row that the rest of the box leaves on the screen.
    let most = usize::from(frame.area().height.saturating_sub(rows - 1));
    let is_cut = wrapped.len() > most;
    wrapped.truncate(most);
    let state_rows = u16::try_from(wrapped.len()).unwrap_or(1).max(1);
    let rows = rows + state_rows - 1;
    let area = frame
        .area()
        .centered(Constraint::Length(columns), Constraint::Length(rows));
    let styles = (model.part(Part::ModalFrame), model.part(Part::ModalTitle));
    let inner = list_frame(frame, area, "loading the journal", (0, 0, 0), styles);
    let [bar, count, state] = padded(inner).layout(&Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(state_rows),
    ]));
    // The gauge keeps one column for its label, which has no text. That column is the padding.
    let bar = Rect {
        x: bar.x.saturating_sub(1),
        width: bar.width + 1,
        ..bar
    };
    let gauge = LineGauge::default()
        .label("")
        .ratio(ratio(load))
        .filled_symbol("█")
        .unfilled_symbol("░")
        .filled_style(styles.1)
        .unfilled_style(styles.0);
    frame.render_widget(gauge, bar);
    let events = Paragraph::new(format!("{} of {} events", load.read, load.all))
        .style(model.part(Part::Modal));
    frame.render_widget(events, count);
    let mut lines: Vec<Line> = wrapped
        .iter()
        .map(|row| Line::from(&text[row.start..row.end]))
        .collect();
    if is_cut && let (Some(row), Some(line)) = (wrapped.last(), lines.last_mut()) {
        let profile = &model.caps.profile;
        let room = usize::from(width.saturating_sub(1));
        let (kept, _) = profile.cut(&text[row.start..row.end], room, false);
        *line = Line::from(format!("{kept}{ELLIPSIS}"));
    }
    let lines = Paragraph::new(lines).style(model.part(Part::NoticeWarning));
    frame.render_widget(lines, state);
}

/// The part of `load` that the core read, from 0 to 1.
#[expect(
    clippy::cast_precision_loss,
    reason = "the bar of a screen shows far fewer steps than the digits that f64 keeps"
)]
fn ratio(load: LoadInfo) -> f64 {
    if load.all == 0 {
        return 0.0;
    }
    load.read as f64 / load.all as f64
}

/// The styles of the parts of the entry view, from the theme of `model`.
fn entry_styles(model: &Model) -> crate::entry_view::Styles {
    crate::entry_view::Styles {
        heading: model.part(Part::ModalHeading),
        frame: model.part(Part::ModalFrame),
        name: model.part(Part::ModalName),
        argument: model.part(Part::ModalArgument),
        description: model.part(Part::ModalDescription),
        key: model.part(Part::ModalKey),
        matched: model.added(Part::ModalMatch),
        filter: model.part(Part::ModalFilter),
    }
}

/// The open modal over the panes. [`draw_menu`] draws the completion menu, [`draw_history`] the
/// history search, and [`draw_draft_list`] the draft list, with no backdrop.
/// [`draw_unshown_box`] draws the box of the unshown streams. The rest is the entry view. Each cell outside it first takes the style of `modal-backdrop`. Then the box of the modal
/// is cleared and drawn: a rounded frame in
/// `modal-frame` and the title in `modal-title`. Inside one column of padding on each side, the
/// first row is the filter row, with the cursor of the terminal at the end of the filter. The rows
/// of the list in view fill the rows below it, in `modal`, with the parts of each column on
/// top. The matched characters take
/// `modal-match` on top of their style, and the selected row takes `modal-selected` on each cell.
/// Under the list, the detail area holds a rule in `modal-frame`, then the keys and the full
/// description of the selected entry, wrapped to two rows.
///
/// If the rows do not fit, the bottom row of the frame shows the rows in view. The selected row
/// stays in view after a resize. A box with fewer than 2 rows of the list has no detail area. A
/// box too small for a frame, the padding, the filter row and one row draws nothing. On the page
/// of an entry, the box holds the page in place of the filter row, the list and the detail area,
/// and the frame shows no count of rows.
fn draw_modal(model: &mut Model, frame: &mut Frame) {
    let screen = frame.area();
    let backdrop = model.added(Part::ModalBackdrop);
    let (lines, border, title) = (
        model.part(Part::Modal),
        model.part(Part::ModalFrame),
        model.part(Part::ModalTitle),
    );
    let styles = entry_styles(model);
    let selected = model.added(Part::ModalSelected);
    let marked = model.added(Part::ModalMarked);
    let source_bar = model.part(Part::SourceBar);
    let Some(open) = model.modal.as_mut() else {
        return;
    };
    let area = open.area(screen);
    if let Some(view) = open.search_view_mut() {
        // The frame, the status column on the left and one column of padding on the right.
        view.wrap_to(area.width.saturating_sub(4), &model.caps.profile);
    }
    let rows = open.rows_in_view(screen);
    open.fit(rows);
    let offset = open.offset();
    if let Some(view) = open.search_view() {
        let profile = &model.caps.profile;
        let list_styles = (lines, border, title, selected);
        let line_styles = (&styles, source_bar, marked);
        let view = (view, world_name(&model.seen, view));
        draw_search(frame, view, area, profile, line_styles, list_styles);
        return;
    }
    if let Some(menu) = open.menu() {
        draw_menu(frame, menu, area, offset, (lines, border, title, selected));
        return;
    }
    let width = usize::from(area.width.saturating_sub(4));
    if let Some(unshown) = open.unshown_lines(width, &model.caps.profile) {
        crate::modal::lay_backdrop(frame.buffer_mut(), backdrop);
        let styles = (lines, border, title);
        draw_unshown_box(
            frame,
            (open.title(), &unshown),
            area,
            (offset, rows),
            styles,
        );
        return;
    }
    let profile = &model.caps.profile;
    let list_styles = (lines, border, title, selected);
    if let Some(search) = open.search() {
        draw_history(frame, search, (area, offset), profile, &styles, list_styles);
        return;
    }
    if let Some(list) = open.draft_list() {
        draw_draft_list(frame, list, (area, offset), profile, &styles, list_styles);
        return;
    }
    crate::modal::lay_backdrop(frame.buffer_mut(), backdrop);
    let detail_rows = u16::try_from(open.detail_rows(screen)).unwrap_or(0);
    let Some(view) = open.view() else {
        return;
    };
    if area.width < 5 || area.height < 4 {
        return;
    }
    let page = view.page_entry().is_some();
    let count = if page { 0 } else { view.rows().len() };
    let inner = list_frame(
        frame,
        area,
        view.title(),
        (offset, rows, count),
        (border, title),
    );
    let padded = padded(inner);
    if page {
        let (text, hint) = view.page(&styles);
        draw_page(frame, (text, hint), lines, padded);
        return;
    }
    let places = (offset, rows, detail_rows);
    let paint = (lines, selected, &styles);
    draw_entry_list(frame, view, padded, places, paint, &model.caps.profile);
}

/// The filter row, the rows of the list from the row `offset` and the detail area of the entry view
/// `view` in `padded`.
fn draw_entry_list(
    frame: &mut Frame,
    view: &EntryView,
    padded: Rect,
    (offset, rows, detail_rows): (usize, usize, u16),
    (lines, selected, styles): (Style, Style, &crate::entry_view::Styles),
    profile: &Profile,
) {
    let filter_row = Rect {
        height: 1,
        ..padded
    };
    let list = Rect {
        y: padded.y + 1,
        height: padded.height.saturating_sub(1 + detail_rows),
        ..padded
    };
    let detail = Rect {
        y: list.bottom(),
        height: detail_rows,
        ..padded
    };
    let shown: Vec<Line<'static>> = view
        .rows()
        .iter()
        .skip(offset)
        .take(rows)
        .map(|row| view.line(row, styles, usize::from(list.width)))
        .collect();
    frame.render_widget(
        Paragraph::new(filter_line(view.filter(), styles)).style(lines),
        filter_row,
    );
    frame.render_widget(Paragraph::new(shown).style(lines), list);
    draw_detail(frame, view.detail(styles), lines, styles, detail);
    mark_selected(frame, list, view.selected(), offset, selected);
    let typed = u16::try_from(profile.width_of(view.filter())).unwrap_or(u16::MAX);
    let column = filter_row.x.saturating_add(2).saturating_add(typed);
    if column < filter_row.right() {
        frame.set_cursor_position((column, filter_row.y));
    }
}

/// The confirm box of a quit, in the middle of the screen over the backdrop of a modal: a row for
/// each loss, and the row of the keys. The box is as wide as its longest row, and a row that does
/// not fit on the screen goes on in the next one. The box sets no cursor.
fn draw_question(model: &Model, frame: &mut Frame) {
    let screen = frame.area();
    crate::modal::lay_backdrop(frame.buffer_mut(), model.added(Part::ModalBackdrop));
    let profile = &model.caps.profile;
    let (text, warning) = (model.part(Part::Modal), model.part(Part::NoticeWarning));
    let keys = keys_row(model.keys.keymap(KeyContext::Confirm));
    let losses = model.losses().rows().into_iter().map(|row| (row, warning));
    let rows: Vec<(String, Style)> = losses.chain([(keys, text)]).collect();
    let widest = rows.iter().map(|(row, _)| row.as_str()).chain([TITLE]);
    let widest = widest.map(|row| profile.width_of(row)).max().unwrap_or(0);
    // The frame and the padding take 2 columns each.
    let width = u16::try_from(widest)
        .unwrap_or(u16::MAX)
        .min(screen.width.saturating_sub(4));
    let mut lines = Vec::new();
    let mut wrapped = Vec::new();
    for (row, style) in &rows {
        wrap(row, width, profile, &mut wrapped);
        let parts = wrapped.iter().map(|part| &row[part.start..part.end]);
        lines.extend(parts.map(|part| Line::styled(part, *style)));
    }
    let height = u16::try_from(lines.len()).unwrap_or(u16::MAX);
    let area = screen.centered(
        Constraint::Length(width.saturating_add(4)),
        Constraint::Length(height.saturating_add(2)),
    );
    let styles = (model.part(Part::ModalFrame), model.part(Part::ModalTitle));
    let inner = list_frame(frame, area, TITLE, (0, 0, 0), styles);
    frame.render_widget(Paragraph::new(lines).style(text), padded(inner));
}

/// Clears `area` and draws the frame of a modal in it: rounded, in the style `border`, with the
/// title in the style `title_style`. If the list of `count` rows does not fit in `rows` rows, the
/// bottom row shows the rows in view from the row `offset`. Gives the area inside the frame.
fn list_frame(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    (offset, rows, count): (usize, usize, usize),
    (border, title_style): (Style, Style),
) -> Rect {
    let mut block = Boxed::bordered()
        .border_type(BorderType::Rounded)
        .border_style(border)
        .title(Line::styled(title.to_owned(), title_style));
    if count > rows {
        let last = (offset + rows).min(count);
        block = block.title_bottom(
            Line::styled(format!("{}-{last}/{count}", offset + 1), border).right_aligned(),
        );
    }
    let inner = block.inner(area);
    clear(frame.buffer_mut(), area);
    frame.render_widget(block, area);
    inner
}

/// `inner` with no padding column on the left and on the right.
const fn padded(inner: Rect) -> Rect {
    Rect {
        x: inner.x + 1,
        width: inner.width.saturating_sub(2),
        ..inner
    }
}

/// Adds `style` to the row of the selected row `at` of a list in `list` that shows its rows from
/// the row `offset`, if that row is in view.
fn mark_selected(frame: &mut Frame, list: Rect, at: Option<usize>, offset: usize, style: Style) {
    if let Some(place) = at
        .and_then(|at| at.checked_sub(offset))
        .filter(|place| *place < usize::from(list.height))
    {
        let row = Rect {
            y: list.y + u16::try_from(place).unwrap_or(u16::MAX),
            height: 1,
            ..list
        };
        frame.buffer_mut().set_style(row.intersection(list), style);
    }
}

/// The box of the streams that no pane shows in `area`: a rounded frame with the title, and the
/// lines from the line `offset`.
fn draw_unshown_box(
    frame: &mut Frame,
    (title, unshown): (&str, &[String]),
    area: Rect,
    (offset, rows): (usize, usize),
    (lines, border, title_style): (Style, Style, Style),
) {
    if area.width < 3 || area.height < 3 {
        return;
    }
    let count = (offset, rows, unshown.len());
    let inner = list_frame(frame, area, title, count, (border, title_style));
    let shown: Vec<Line> = unshown
        .iter()
        .skip(offset)
        .take(rows)
        .map(|line| Line::raw(line.clone()))
        .collect();
    frame.render_widget(Paragraph::new(shown).style(lines), padded(inner));
}

/// The completion menu in `area`: a rounded frame with the title, and the matches from the row
/// `offset`, or `no match`. The selected row takes the style `modal-selected`. If the rows do not
/// fit, the bottom row of the frame shows the rows in view. No backdrop.
fn draw_menu(
    frame: &mut Frame,
    menu: &crate::completion::Menu,
    area: Rect,
    offset: usize,
    (lines, border, title, selected): (Style, Style, Style, Style),
) {
    if area.width < 3 || area.height < 3 {
        return;
    }
    let rows = usize::from(area.height.saturating_sub(2));
    let inner = list_frame(
        frame,
        area,
        menu.title(),
        (offset, rows, menu.rows().len()),
        (border, title),
    );
    let list = padded(inner);
    let shown: Vec<Line<'static>> = if menu.rows().len() == 0 {
        vec![Line::raw(crate::completion::NO_MATCH)]
    } else {
        menu.rows()
            .skip(offset)
            .take(usize::from(list.height))
            .map(|row| Line::raw(row.to_owned()))
            .collect()
    };
    frame.render_widget(Paragraph::new(shown).style(lines), list);
    mark_selected(frame, inner, menu.selected(), offset, selected);
}

/// The history search in `area`, as [`draw_list_at_editor`] draws a list.
fn draw_history(
    frame: &mut Frame,
    search: &Search,
    place: (Rect, usize),
    profile: &Profile,
    styles: &crate::entry_view::Styles,
    list_styles: (Style, Style, Style, Style),
) {
    let list = ListAtEditor {
        title: history_search::TITLE,
        count: search.row_count(),
        selected: search.selected(),
        empty: crate::completion::NO_MATCH,
        line: &|at, width| search.line(at, styles, width, profile),
        filter: search.filter(),
        note: None,
    };
    draw_list_at_editor(frame, &list, place, profile, styles, list_styles);
}

/// The draft list in `area`, as [`draw_list_at_editor`] draws a list.
fn draw_draft_list(
    frame: &mut Frame,
    drafts: &DraftList,
    place: (Rect, usize),
    profile: &Profile,
    styles: &crate::entry_view::Styles,
    list_styles: (Style, Style, Style, Style),
) {
    let list = ListAtEditor {
        title: drafts.title(),
        count: drafts.row_count(),
        selected: drafts.selected(),
        empty: drafts.empty_text(),
        line: &|at, width| drafts.line(at, styles, width, profile),
        filter: drafts.filter(),
        note: drafts.note(),
    };
    draw_list_at_editor(frame, &list, place, profile, styles, list_styles);
}

/// What [`draw_list_at_editor`] shows.
struct ListAtEditor<'a> {
    title: &'a str,
    /// The count of the rows.
    count: usize,
    /// The place of the selected row.
    selected: Option<usize>,
    /// The one row of a list with no row.
    empty: &'a str,
    /// The line of the row at a place, for a width.
    line: &'a dyn Fn(usize, usize) -> Line<'static>,
    /// The search text.
    filter: &'a str,
    /// A text at the right end of the search row.
    note: Option<String>,
}

/// The list `of` in `area`: a rounded frame with the title, the rows from the row `offset`, and the
/// search row under them. The list sits on the search row, so each empty row is above it. The
/// selected row takes the style `modal-selected`. The search row shows the end of a search text that
/// does not fit beside the note. One cell after the text is for the cursor of the terminal. Each row
/// takes the widths of `profile`. No backdrop.
fn draw_list_at_editor(
    frame: &mut Frame,
    of: &ListAtEditor<'_>,
    (area, offset): (Rect, usize),
    profile: &Profile,
    styles: &crate::entry_view::Styles,
    (lines, border, title, selected): (Style, Style, Style, Style),
) {
    if area.width < 5 || area.height < 4 {
        return;
    }
    let rows = usize::from(area.height.saturating_sub(3));
    let count = of.count;
    let range = (offset, rows, count);
    let inner = list_frame(frame, area, of.title, range, (border, title));
    let held = u16::try_from(count.saturating_sub(offset).min(rows)).unwrap_or(u16::MAX);
    let row = Rect {
        y: inner.bottom().saturating_sub(1),
        height: 1,
        ..inner
    };
    let list = Rect {
        y: row.y.saturating_sub(held.max(1)),
        height: held.max(1),
        ..inner
    };
    let width = usize::from(padded(list).width);
    let shown: Vec<Line<'static>> = if count == 0 {
        vec![Line::raw(of.empty.to_owned())]
    } else {
        (offset..count)
            .take(rows)
            .map(|at| (of.line)(at, width))
            .collect()
    };
    frame.buffer_mut().set_style(padded(inner), lines);
    for (line, area) in shown.iter().zip(padded(list).rows()) {
        draw_line(frame, line, area, profile);
    }
    mark_selected(frame, list, of.selected, offset, selected);
    let mut row = padded(row);
    if let Some(note) = &of.note {
        let columns = u16::try_from(profile.width_of(note)).unwrap_or(u16::MAX);
        let place = Rect {
            x: row.right().saturating_sub(columns).max(row.x),
            width: columns.min(row.width),
            ..row
        };
        let note = Line::styled(note.clone(), styles.filter);
        draw_line(frame, &note, place, profile);
        // One column stays free between the cursor and the note.
        row.width = row.width.saturating_sub(columns.saturating_add(1));
    }
    // The columns of `> ` and of the cursor.
    let room = usize::from(row.width.saturating_sub(3));
    let (text, used) = profile.cut(of.filter, room, true);
    draw_line(frame, &filter_line(text, styles), row, profile);
    let used = u16::try_from(used).unwrap_or(u16::MAX);
    frame.set_cursor_position((row.x.saturating_add(2).saturating_add(used), row.y));
}

/// The name that `seen` holds now for the world of `view`, which holds only the id. A world that
/// does not show has no name.
fn world_name<'a>(seen: &'a Snapshot, view: &SearchView) -> &'a str {
    let world = seen.world_of(view.world());
    world.map_or("", |world| world.name.as_str())
}

/// The search view of the world with the name `world` in `area`: a rounded frame, whose top row
/// holds the title and [`SearchView::header`] and whose bottom row holds [`SearchView::footer`].
/// The last row inside the frame is the search row, with the cursor. The lines take the rows above
/// it. No backdrop.
fn draw_search(
    frame: &mut Frame,
    (view, world): (&SearchView, &str),
    area: Rect,
    profile: &Profile,
    (styles, source_bar, marked): (&crate::entry_view::Styles, Style, Style),
    (lines, border, title, selected): (Style, Style, Style, Style),
) {
    if area.width < 5 || area.height < 4 {
        return;
    }
    let top = Line::from(vec![
        Span::styled(view.title(), title),
        Span::styled(view.header(world), border),
    ]);
    let mut block = Boxed::bordered()
        .border_type(BorderType::Rounded)
        .border_style(border)
        .title(top);
    let bottom = view.footer();
    if !bottom.is_empty() {
        block = block.title_bottom(Line::styled(bottom, border).right_aligned());
    }
    let inner = block.inner(area);
    clear(frame.buffer_mut(), area);
    frame.render_widget(block, area);
    frame.buffer_mut().set_style(padded(inner), lines);
    let row = Rect {
        y: inner.bottom().saturating_sub(1),
        height: 1,
        ..inner
    };
    let list = Rect {
        height: inner.height.saturating_sub(1),
        ..inner
    };
    draw_found(
        frame,
        view,
        list,
        profile,
        (styles.matched, styles.filter, source_bar, marked, selected),
    );
    let row = padded(row);
    // The columns of `> ` and of the cursor.
    let room = usize::from(row.width.saturating_sub(3));
    let (text, used) = profile.cut(view.typed(), room, true);
    let line = if text.is_empty() {
        Line::from(vec![
            Span::raw("> "),
            Span::styled(view.hint(), styles.filter),
        ])
    } else {
        Line::from(format!("> {text}"))
    };
    draw_line(frame, &line, row, profile);
    let used = u16::try_from(used).unwrap_or(u16::MAX);
    frame.set_cursor_position((row.x.saturating_add(2).saturating_add(used), row.y));
}

/// The lines of `view` in `list`: each line with the styles of its text and with its wrap, and
/// the last row of them on the last row of `list`. The characters that match the search text take
/// the style `matched`, added to the style of their cell. The header and the footer of a quote have
/// the style `end`. The column at the left of the lines is a status column in the style
/// `source_bar`. Each row of a marked line then takes the style `marked`, and each row of the
/// selected line the style `selected` on top, also in the status column. With no line, the last row
/// holds [`SearchView::waits`].
fn draw_found(
    frame: &mut Frame,
    view: &SearchView,
    list: Rect,
    profile: &Profile,
    (matched, end, source_bar, marked, selected): (Style, Style, Style, Style, Style),
) {
    let inner = padded(list);
    let shown = view.shown_rows(usize::from(inner.height));
    let held = u16::try_from(shown.len()).unwrap_or(u16::MAX).max(1);
    let top = inner.bottom().saturating_sub(held);
    if shown.is_empty() {
        let row = Rect {
            y: top,
            height: 1,
            ..inner
        };
        frame.render_widget(Paragraph::new(view.waits()), row);
        return;
    }
    for (row, y) in shown.iter().zip(top..) {
        let style_at = |offset: usize| {
            if row.end {
                return end;
            }
            let byte = row.start + offset;
            let style = style_of(row.spans, byte);
            if row.matched.iter().any(|each| each.contains(&byte)) {
                style.patch(matched)
            } else {
                style
            }
        };
        let at = (inner.x, y);
        draw_text(
            row.text,
            style_at,
            at,
            inner.width,
            profile,
            frame.buffer_mut(),
        );
        if let Some(status) = row.status {
            draw_status(frame, (list.x, y), status, source_bar);
        }
        let whole = Rect {
            y,
            height: 1,
            ..list
        };
        if view.is_marked(row.line) {
            frame.buffer_mut().set_style(whole, marked);
        }
        if Some(row.line) == view.selected() {
            frame.buffer_mut().set_style(whole, selected);
        }
    }
}

/// Draws the spans of `line` on the row `area`, with the widths of `profile`.
fn draw_line(frame: &mut Frame, line: &Line, area: Rect, profile: &Profile) {
    let mut x = area.x;
    for span in &line.spans {
        let room = area.right().saturating_sub(x);
        let style = |_| span.style;
        let at = (x, area.y);
        draw_text(&span.content, style, at, room, profile, frame.buffer_mut());
        let used = u16::try_from(profile.width_of(&span.content)).unwrap_or(u16::MAX);
        x = x.saturating_add(used);
    }
}

/// The page of an entry in `area`: the rows of `page.0` in the style `lines`, wrapped, and the
/// hint `page.1` on the last row. It sets no cursor, because the page has no filter row.
fn draw_page(
    frame: &mut Frame,
    page: (Vec<Line<'static>>, Line<'static>),
    lines: Style,
    area: Rect,
) {
    let body = Rect {
        height: area.height.saturating_sub(1),
        ..area
    };
    let last = Rect {
        y: body.bottom(),
        height: area.height.min(1),
        ..area
    };
    frame.render_widget(
        Paragraph::new(page.0)
            .style(lines)
            .wrap(ratatui::widgets::Wrap { trim: true }),
        body,
    );
    frame.render_widget(Paragraph::new(page.1).style(lines), last);
}

/// The detail area of the entry view in `area`: a rule, then `text` in the style `lines`,
/// wrapped. An area of fewer than 2 rows draws nothing.
fn draw_detail(
    frame: &mut Frame,
    text: Line<'static>,
    lines: Style,
    styles: &crate::entry_view::Styles,
    area: Rect,
) {
    if area.height < 2 {
        return;
    }
    let rule = crate::entry_view::rule(usize::from(area.width), None, styles);
    frame.render_widget(Paragraph::new(rule), Rect { height: 1, ..area });
    let rows = Rect {
        y: area.y + 1,
        height: area.height - 1,
        ..area
    };
    frame.render_widget(
        Paragraph::new(text)
            .style(lines)
            .wrap(ratatui::widgets::Wrap { trim: true }),
        rows,
    );
}

/// Whether the block in front of `pane` is the block of the pane of a world that the snapshot
/// names.
fn is_world_pane(model: &Model, pane: &Placed) -> bool {
    front(model, pane).is_some_and(|block| block.name == model.seen.world_block)
}

/// The alert bar: the notice that `Model::alert_bar` gives, over the top row of the
/// lines of the pane of the world, in the style of its level with `reverse` added. The alert bar
/// moves no pane. With no pane of the world on the screen, it does not draw.
fn draw_alert_bar(model: &Model, solved: &Solved, frame: &mut Frame) {
    let Some((level, text)) = model.alert_bar() else {
        return;
    };
    let Some(pane) = solved.panes.iter().find(|pane| is_world_pane(model, pane)) else {
        return;
    };
    let row = Area {
        height: content(pane).height.min(1),
        ..content(pane)
    };
    let text = model.led(level, text);
    let text = model
        .caps
        .profile
        .cut(&text, usize::from(row.width), false)
        .0;
    let style = model.part(part_of(level)).add_modifier(Modifier::REVERSED);
    frame.render_widget(Clear, rect(row));
    frame.render_widget(Paragraph::new(text.to_owned()).style(style), rect(row));
}

/// Draws the name of the block in front of the pane that has the scroll keys again, with
/// `title-scroll` on the pane tab row. The pane that has them by default gets no mark.
fn draw_scroll_title(model: &Model, solved: &Solved, frame: &mut Frame) {
    let Some(pane) = scroll_place(model, solved).filter(|pane| pane.title) else {
        return;
    };
    if Some(pane) == default_place(model, solved) {
        return;
    }
    let shown = front(model, pane).map(|block| &block.name);
    let Some(cell) = title_cells(model, pane)
        .into_iter()
        .find(|cell| Some(&cell.block.name) == shown)
    else {
        return;
    };
    let width = u16::try_from(cell.name.width()).unwrap_or(u16::MAX);
    // A name past the edge of a narrow pane moves left to the edge, over the names before it. In
    // arrange mode it keeps its place, because the badges of the blocks show between the names.
    let end = if model.arranges() {
        cell.columns.end
    } else {
        let edge = pane.area.x.saturating_add(pane.area.width);
        cell.columns.end.min(edge)
    };
    let row = Rect {
        x: end.saturating_sub(width).max(pane.area.x),
        y: pane.area.y,
        width,
        height: 1,
    };
    // A name can be wider than the pane.
    let row = row.intersection(rect(pane.area));
    frame.render_widget(Clear, row);
    frame.render_widget(
        Paragraph::new(Span::styled(cell.name, model.added(Part::TitleScroll)))
            .style(model.part(Part::PaneTabRow)),
        row,
    );
}

/// Makes the cells of `area` empty, so that nothing of the text under a modal or an element of
/// arrange mode stays. A wide character that ends in the first cell goes too, because the terminal
/// draws no cell after one. The cell where it starts is outside the area, so it keeps its style.
fn clear(buffer: &mut Buffer, area: Rect) {
    for y in area.y..area.y.saturating_add(area.height) {
        if let Some(before) = area.x.checked_sub(1)
            && let Some(cell) = buffer.cell_mut((before, y))
            && cell.cell_width() > 1
        {
            cell.set_char(' ').set_diff_option(CellDiffOption::None);
        }
        for x in area.x..area.x.saturating_add(area.width) {
            if let Some(cell) = buffer.cell_mut((x, y)) {
                cell.reset();
            }
        }
    }
}

/// Makes the cells of `area` empty for an element of `pane`. The cells in the first row of the
/// pane keep the style of that row, so the element adds its fields to it.
fn clear_in(model: &Model, pane: &PaneView, area: Area, buffer: &mut Buffer) {
    clear(buffer, rect(area));
    if let Some(part) = pane.row {
        let row = rect(Area {
            height: 1,
            ..pane.area
        });
        buffer.set_style(rect(area).intersection(row), model.part(part));
    }
}

/// The four lines of cells of the frame of `inner`.
fn frame_lines(inner: Area) -> [Area; 4] {
    let bottom = inner.y.saturating_add(inner.height.saturating_sub(1));
    let right = inner.x.saturating_add(inner.width.saturating_sub(1));
    [
        Area { height: 1, ..inner },
        Area {
            y: bottom,
            height: 1,
            ..inner
        },
        Area { width: 1, ..inner },
        Area {
            x: right,
            width: 1,
            ..inner
        },
    ]
}

/// Draws the mark of a pane on its empty cells: a badge, or the large form of `tui-big-text`.
fn draw_mark(mark: &Mark, style: Style, frame: &mut Frame) {
    match mark.form {
        Form::Large => {
            let text = BigText::builder()
                .pixel_size(PixelSize::HalfHeight)
                .style(style)
                .lines(vec![Line::from(mark.text.clone())])
                .build();
            frame.render_widget(text, rect(mark.area));
        }
        Form::Badge => {
            // The bars belong to the mark of the picked block or of the second block. In a
            // stack, the block in front can be another block of that pane.
            let side = if mark.picked {
                '┃'
            } else if mark.second {
                '║'
            } else {
                ' '
            };
            let text = format!("{side}{}{side}", mark.text);
            frame.buffer_mut().set_stringn(
                mark.area.x,
                mark.area.y,
                text,
                usize::from(mark.area.width),
                style,
            );
        }
    }
}

/// Draws the frame of a pane in arrange mode, its mark, its lists of streams and the marks of
/// its title row.
fn draw_pane_of_mode(model: &Model, pane: &PaneView, frame: &mut Frame) {
    let style = model.added(pane.part);
    if let Some(kind) = pane.frame {
        for line in frame_lines(pane.inner) {
            clear_in(model, pane, line, frame.buffer_mut());
        }
        let border = match kind {
            FrameKind::Light => BorderType::Plain,
            FrameKind::Heavy => BorderType::Thick,
            FrameKind::Double => BorderType::Double,
        };
        let boxed = Boxed::bordered().border_type(border).border_style(style);
        frame.render_widget(boxed, rect(pane.inner));
    }
    // The style of the picked block goes to its own mark. In a stack, that can be a mark
    // of the title row and not the mark in the center, which is the one of the block in
    // front.
    let picked = |mark: &Mark| {
        if mark.picked {
            model.added(Part::ArrangePicked)
        } else {
            Style::default()
        }
    };
    if let Some(mark) = &pane.mark {
        let style = match mark.form {
            Form::Large => style.patch(picked(mark)),
            Form::Badge => style
                .patch(model.added(Part::ArrangeBadge))
                .patch(picked(mark)),
        };
        clear_in(model, pane, mark.area, frame.buffer_mut());
        draw_mark(mark, style, frame);
    }
    for row in &pane.lists {
        clear_in(model, pane, row.area, frame.buffer_mut());
        frame.buffer_mut().set_stringn(
            row.area.x,
            row.area.y,
            &row.text,
            usize::from(row.area.width),
            style.patch(model.added(Part::ArrangeBadge)),
        );
    }
    for mark in &pane.titles {
        clear_in(model, pane, mark.area, frame.buffer_mut());
        frame.buffer_mut().set_stringn(
            mark.area.x,
            mark.area.y,
            &mark.text,
            usize::from(mark.area.width),
            style
                .patch(model.added(Part::ArrangeBadge))
                .patch(picked(mark)),
        );
    }
}

/// The overlay of arrange mode, as [`crate::arrange_view::overlay`] gives it: the dim text of
/// each pane, then its frame, its mark, the marks of its title row and its touch points, then
/// the lists of the picked output, the part where the block lands, the row of the unshown streams,
/// and the keys of the mode on the last row.
fn draw_arrange(model: &mut Model, frame: &mut Frame) {
    let Some(overlay) = crate::arrange_view::overlay(model) else {
        return;
    };
    let content = model.added(Part::ArrangeContent);
    for pane in &overlay.panes {
        let inner = pane.inner;
        let buffer = frame.buffer_mut();
        for y in inner.y..inner.y.saturating_add(inner.height) {
            for x in inner.x..inner.x.saturating_add(inner.width) {
                if !pane.covers(x, y)
                    && let Some(cell) = buffer.cell_mut((x, y))
                {
                    crate::modal::add_style(cell, content);
                }
            }
        }
    }
    for pane in &overlay.panes {
        draw_pane_of_mode(model, pane, frame);
    }
    for pane in &overlay.panes {
        let style = model.added(pane.part);
        for point in &pane.points {
            let part = if point.lit {
                Part::ArrangeTouchActive
            } else {
                Part::ArrangeTouch
            };
            let (x, y) = point.cell;
            let cell = Area {
                x,
                y,
                width: 1,
                height: 1,
            };
            clear_in(model, pane, cell, frame.buffer_mut());
            frame.buffer_mut().set_stringn(
                x,
                y,
                point.kind.symbol(),
                1,
                style.patch(model.added(part)),
            );
        }
    }
    if let Some(landing) = overlay.landing {
        let drop = model.added(Part::ArrangeDrop);
        let buffer = frame.buffer_mut();
        for at in rect(landing).intersection(buffer.area).positions() {
            crate::modal::add_style(&mut buffer[at], drop);
        }
    }
    if let Some(unshown) = &overlay.unshown {
        draw_unshown_row(model, unshown, overlay.last.saturating_sub(1), frame);
    }
    draw_row(model, &overlay.row, frame);
    draw_text_line(model, &overlay.row, frame);
}

/// Draws the row of the streams that no pane shows on the row `y`.
fn draw_unshown_row(model: &Model, unshown: &UnshownRow, y: u16, frame: &mut Frame) {
    let (width, _) = model.screen.unwrap_or_default();
    let row = Rect {
        x: 0,
        y,
        width,
        height: 1,
    };
    let base = model.part(Part::ArrangeRow);
    let mut spans = vec![Span::raw(unshown.names.clone())];
    if let Some(key) = &unshown.key {
        spans.push(Span::raw(SEPARATOR));
        spans.push(Span::styled(
            key.clone(),
            base.patch(model.added(Part::ArrangeKey)),
        ));
        spans.push(Span::raw(UNSHOWN_WORD));
    }
    clear(frame.buffer_mut(), row);
    frame.render_widget(Paragraph::new(Line::from(spans)).style(base), row);
}

/// The columns that the text line keeps beside a long reason.
const TEXT_MIN: u16 = 12;

/// Draws the text line of arrange mode after the label of the last row, and at the right of it
/// the reason of a refused text, or the streams of a line of `show` or `omit`. The terminal cursor goes to
/// the line, but not while a quit waits for its answer.
fn draw_text_line(model: &mut Model, row: &Row, frame: &mut Frame) {
    let warning = model.part(Part::NoticeWarning);
    let plain = model.part(Part::ArrangeRow);
    let has_cursor = !model.asks_to_leave;
    let (width, height) = model.screen.unwrap_or_default();
    let Some(y) = height.checked_sub(1) else {
        return;
    };
    let Some(line) = model
        .edits
        .arrange_mut()
        .and_then(crate::arrange::Arrange::line_mut)
    else {
        return;
    };
    let x = row.label_columns().end.saturating_add(1).min(width);
    let (note, style) = line.reason.clone().map_or_else(
        || (line.streams.join(" "), plain),
        |reason| (reason, warning),
    );
    // A list of streams leaves the line its text and the cell of the cursor. A reason always
    // shows, so a long text scrolls beside it.
    let refused = line.reason.is_some();
    let text = u16::try_from(line.editor.text().width()).unwrap_or(u16::MAX);
    let room = width.saturating_sub(x);
    let for_note = u16::try_from(note.width()).unwrap_or(u16::MAX);
    let least = if refused {
        text.saturating_add(1).min(TEXT_MIN)
    } else {
        text.saturating_add(1)
    };
    let for_line = room
        .saturating_sub(for_note.saturating_add(2))
        .max(least)
        .min(room);
    let area = Rect::new(x, y, for_line, 1);
    frame.render_stateful_widget(Editor, area, &mut line.editor);
    if has_cursor && let Some(cursor) = line.editor.cursor() {
        frame.set_cursor_position(cursor);
    }
    let at = x.saturating_add(for_line).saturating_add(2);
    if !note.is_empty() && at < width {
        let area = Rect::new(at, y, width - at, 1);
        frame.render_widget(Paragraph::new(Span::styled(note, style)), area);
    }
}

/// Draws the last row of arrange mode: the reason of a refused change alone, or the label and
/// the parts of `row`.
fn draw_row(model: &Model, row: &Row, frame: &mut Frame) {
    let (width, height) = model.screen.unwrap_or_default();
    let Some(y) = height.checked_sub(1) else {
        return;
    };
    let last = Area {
        x: 0,
        y,
        width,
        height: 1,
    };
    let base = model.part(Part::ArrangeRow);
    let mut spans = Vec::new();
    if row.reason.is_some() {
        spans.push(Span::styled(row.text(), model.part(Part::NoticeWarning)));
    } else {
        let label = model
            .part(row.label_part)
            .patch(model.added(Part::ArrangeBadge));
        spans.push(Span::styled(format!(" {} ", row.label), label));
        let key = base.patch(model.added(Part::ArrangeKey));
        for (at, part) in row.parts.iter().enumerate() {
            spans.push(Span::raw(if at == 0 { " " } else { SEPARATOR }));
            for (at, name) in part.keys.iter().enumerate() {
                if at > 0 {
                    spans.push(Span::raw(KEY_GAP));
                }
                spans.push(Span::styled(name.text.clone(), key));
            }
            if !part.keys.is_empty() {
                spans.push(Span::raw(" "));
            }
            spans.push(Span::raw(part.word.clone()));
        }
    }
    clear(frame.buffer_mut(), rect(last));
    frame.render_widget(Paragraph::new(Line::from(spans)).style(base), rect(last));
}

/// The names of the pane tab row of `pane`: the name of each block, with the one that shows in
/// square brackets and with `title-front`, and each other name with `title`. For a block with a
/// group, the names of its tabs follow after ` | `, with the same parts.
fn pane_tab_row(model: &Model, pane: &Placed) -> Line<'static> {
    let shown = front(model, pane).map(|block| &block.name);
    let mut spans = Vec::new();
    for cell in title_cells(model, pane) {
        if !spans.is_empty() {
            spans.push(Span::raw(TITLE_GAP));
        }
        let part = if Some(&cell.block.name) == shown {
            Part::TitleFront
        } else {
            Part::Title
        };
        // Arrange mode draws the mark again, in the style of its pane.
        if let Some(mark) = cell.mark {
            spans.push(Span::raw(mark));
            spans.push(Span::raw(TITLE_GAP));
        }
        spans.push(Span::styled(cell.name, model.added(part)));
    }
    for (at, tab) in tab_cells(model, pane).into_iter().enumerate() {
        spans.push(Span::raw(if at == 0 { TAB_DIVIDER } else { TITLE_GAP }));
        let part = if tab.front {
            Part::TitleFront
        } else {
            Part::Title
        };
        let style = model.added(part);
        spans.push(Span::styled(tab.text, style));
        if !tab.mark.is_empty() {
            let mark = style.patch(model.added(Part::TabDraft));
            spans.push(Span::styled(tab.mark, mark));
        }
    }
    Line::from(spans)
}

/// The output in front of `pane` below its title row: its status column on the left, and its lines
/// in the columns to the right of it. The hint of a client with no world takes the full width.
fn draw_output(model: &mut Model, pane: &Placed, frame: &mut Frame) {
    if pane.title {
        let row = Area {
            height: 1,
            ..pane.area
        };
        let names = Paragraph::new(pane_tab_row(model, pane)).style(model.part(Part::PaneTabRow));
        frame.render_widget(names, rect(row));
    }
    let Some(name) = front(model, pane).map(|block| block.name.clone()) else {
        return;
    };
    let mut area = content(pane);
    if is_world_pane(model, pane)
        && model.seen.worlds.is_empty()
        && !model.seen.listing
        && model.seen.list_failure.is_none()
    {
        let rows = hint_rows(area.width);
        let height = u16::try_from(rows.len())
            .unwrap_or(u16::MAX)
            .min(area.height);
        let style = model.part(Part::Hint);
        let lines: Vec<Line> = rows
            .into_iter()
            .map(|row| Line::from(Span::styled(row, style)))
            .collect();
        frame.render_widget(Paragraph::new(lines), rect(Area { height, ..area }));
        area = Area {
            y: area.y.saturating_add(height),
            height: area.height - height,
            ..area
        };
    }
    let source_bar = model.part(Part::SourceBar);
    if let Some(pane) = model.pane_of_block(&name)
        && let Some(state) = model.panes.get_mut(pane)
    {
        let column = area.x;
        let area = rect(Area {
            x: area.x.saturating_add(1),
            width: area.width.saturating_sub(1),
            ..area
        });
        frame.render_stateful_widget(OutputPane, area, state);
        for (y, status) in state.statuses() {
            draw_status(frame, (column, y), status, source_bar);
        }
        model.album.saw(state.images_on_screen());
        model.links.extend(state.take_links());
        // The render drops the anchor of a pane that shows its newest row again.
        if state.anchor().is_none() && !area.is_empty() {
            model.at_newest.push(pane);
        }
    }
}

/// Draws the glyph of `status` in the style `style` on the one cell `at` of a status column. A
/// terminal can give the glyph two cells, so it does not go through [`draw_text`], which would put
/// U+FFFD in its place.
fn draw_status(frame: &mut Frame, at: (u16, u16), status: Status, style: Style) {
    if let Some(cell) = frame.buffer_mut().cell_mut(at) {
        cell.set_char(status.glyph()).set_style(style);
    }
}

/// The lines of the hint with no world.
const HINT: [&str; 3] = [
    "No worlds yet.",
    "Add a world with mu world add on the host of the server. The page Your first world shows how.",
    "Type /help-toggle for the commands and the keys.",
];

/// The rows of [`HINT`] in `width` columns: each line broken between words, and the last row of
/// each line cut to `width`. The paragraph clips a longer word.
fn hint_rows(width: u16) -> Vec<String> {
    let width = usize::from(width.max(1));
    let mut rows = Vec::new();
    for line in HINT {
        let mut row = String::new();
        for word in line.split(' ') {
            if !row.is_empty() && row.len() + 1 + word.len() > width {
                rows.push(std::mem::take(&mut row));
            }
            if !row.is_empty() {
                row.push(' ');
            }
            row.push_str(word);
        }
        rows.push(row.chars().take(width).collect());
    }
    rows
}

fn draw_editor(model: &mut Model, pane: &Placed, frame: &mut Frame) {
    let Some(name) = pane.blocks.first().map(|block| block.name.clone()) else {
        return;
    };
    let has_input = model.input_block() == name;
    let has_cursor = has_input && !model.asks_to_leave;
    let ghost = if has_input { ghost_text(model) } else { None };
    let style = model.part(Part::CompletionGhost);
    let state = model.editor_of(model.seen.focus, &name);
    frame.render_stateful_widget(Editor, rect(pane.area), state);
    if let Some((back, text)) = ghost {
        state.draw_ghost(frame.buffer_mut(), back, &text, style);
    }
    // The editor with the input focus takes the keys, so the terminal cursor is its cursor.
    if has_cursor && let Some(cursor) = state.cursor() {
        frame.set_cursor_position(cursor);
    }
}

/// The ghost text of completion, or else the argument hint, with the count of columns before the
/// cursor where it starts.
fn ghost_text(model: &mut Model) -> Option<(usize, String)> {
    let (text, cursor) = crate::completion::command_text(model)?;
    if let Some(ghost) = model.editors.completion().ghost(&text, cursor) {
        return Some((0, ghost));
    }
    let (after_name, hint) = crate::completion::hint(&text, cursor)?;
    let back = model.caps.profile.width_of(&text[after_name..]);
    Some((back, hint))
}

fn draw_tabs(model: &mut Model, pane: &Placed, frame: &mut Frame) {
    let row = Area {
        height: 1,
        ..pane.area
    };
    let names = Paragraph::new(world_tab_row(model, pane)).style(model.part(Part::WorldTabRow));
    frame.render_widget(names, rect(row));
}

fn draw_statusline(model: &mut Model, pane: &Placed, frame: &mut Frame) {
    let row = Area {
        height: 1,
        ..pane.area
    };
    let (text, notices) = crate::statusline::cells(model, row.width);
    let mut spans = Vec::new();
    let mut at = 0;
    for range in notices {
        spans.push(Span::raw(text[at..range.start].to_owned()));
        spans.push(Span::styled(
            text[range.clone()].to_owned(),
            model.added(Part::NoticeInfo),
        ));
        at = range.end;
    }
    spans.push(Span::raw(text[at..].to_owned()));
    let line = Paragraph::new(Line::from(spans)).style(model.part(Part::Statusline));
    frame.render_widget(line, rect(row));
}

/// The names of the world tab row: each world tab with `tab`, the one of the current world with
/// `tab-focus`, and the mark of unseen lines with `tab-unseen`.
fn world_tab_row(model: &Model, pane: &Placed) -> Line<'static> {
    let tab = model.added(Part::Tab);
    let mut spans = if model.seen.listing {
        vec![Span::styled("listing worlds", tab)]
    } else if model.seen.worlds.is_empty() {
        vec![Span::styled("no worlds", tab)]
    } else {
        let mut spans = Vec::new();
        for (at, tab) in world_tab_cells(model, pane).into_iter().enumerate() {
            if at > 0 {
                spans.push(Span::raw(TITLE_GAP));
            }
            spans.extend(tab.spans);
        }
        spans
    };
    if model.seen.lost.is_some() {
        spans.push(Span::styled("  disconnected", tab));
    }
    Line::from(spans)
}
