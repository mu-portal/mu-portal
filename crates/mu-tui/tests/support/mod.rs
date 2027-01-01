//! Helpers that the tests of `update` and `view` share.

#![allow(
    dead_code,
    unused_imports,
    reason = "each test binary uses a part of this module"
)]

use std::hash::{DefaultHasher, Hash, Hasher};

use mu_client::{
    ClientError, ClientEvent, NamedWorld, Refusal, ResetCause, Send, SendAnswer, StreamsVersion,
    WorldId,
};
use mu_config::KeyContext;
use mu_config::layout::{BlockKind, BlockName};
use mu_config::layout::{EditorFile, LayoutFile};
use mu_proto::{Binding, Event, EventKind, GetClientConfigResponse, Source, World};
use mu_tui::view;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::{Color, Modifier};
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers};

mod client;
mod rows;

pub use client::{
    Client, ControlError, Effect, LayoutError, Msg, Reply, Timer, start, step, update, update_at,
};
pub use rows::{Row, Rows};

/// Gives `model` the key bindings of `tables` through a reply of the server. Each table is a
/// key context and its pairs of a key name and an entry, as a client layer writes them.
pub fn bind_keys(model: &mut Client, tables: &[(KeyContext, &[(&str, &str)])]) {
    let mut reply = GetClientConfigResponse {
        revision: format!("{tables:?}"),
        echo: "dim".to_owned(),
        theme: builtin_theme(),
        ..Default::default()
    };
    for (context, pairs) in tables {
        let bound = pairs
            .iter()
            .map(|(key, entry)| Binding {
                key: (*key).to_owned(),
                entry: (*entry).to_owned(),
                ..Default::default()
            })
            .collect();
        match context {
            KeyContext::Panes => reply.bindings = bound,
            KeyContext::Modal => reply.modal_bindings = bound,
            KeyContext::Completion => reply.completion_bindings = bound,
            KeyContext::Arrange => reply.arrange_bindings = bound,
            KeyContext::Confirm => reply.confirm_bindings = bound,
        }
    }
    model.apply_config(reply);
}

/// The layout file of `lines`: the placement sentences, then the field `quiet` and the tables
/// as a layout file writes them.
pub fn layout_file(lines: &[&str]) -> LayoutFile {
    let tail = lines
        .iter()
        .position(|line| line.starts_with("quiet = ") || line.starts_with('['))
        .unwrap_or(lines.len());
    let (place, tables) = lines.split_at(tail);
    // The crate takes no dependency on a reader of TOML, and each value here is one line.
    let list = |value: &str| -> Vec<String> {
        value
            .trim_matches(['[', ']'])
            .split(", ")
            .map(|word| word.trim_matches('"').to_owned())
            .filter(|word| !word.is_empty())
            .collect()
    };
    let mut file = LayoutFile::default();
    let mut name = String::new();
    for line in tables {
        if let Some(header) = line.strip_prefix("[outputs.") {
            header.trim_end_matches(']').clone_into(&mut name);
            file.outputs.entry(name.clone()).or_default();
            continue;
        }
        if let Some(header) = line.strip_prefix("[editors.") {
            header.trim_end_matches(']').clone_into(&mut name);
            continue;
        }
        let (key, value) = line.split_once(" = ").expect("a field and a value");
        if key == "to" {
            let to = value.trim_matches('"').to_owned();
            file.editors.insert(name.clone(), EditorFile { to });
            continue;
        }
        if key == "quiet" {
            file.quiet = list(value);
            continue;
        }
        let table = file.outputs.get_mut(&name).expect("a field of a table");
        match key {
            "show" => table.show = Some(list(value)),
            "omit" => table.omit = list(value),
            "worlds" => table.worlds = Some(list(value)),
            "group" => table.group = Some(value.trim_matches('"').to_owned()),
            _ => panic!("no field of a table: {line}"),
        }
    }
    file.place = place.iter().map(ToString::to_string).collect();
    file
}

/// The API message of the layout of `lines`, by [`layout_file`].
pub fn plan(lines: &[&str]) -> mu_proto::Plan {
    mu_model::plan_message(layout_file(lines))
}

/// The placement sentences of [`sidebar_lines`].
pub fn sidebar_place() -> &'static [&'static str] {
    &sidebar_lines()[..5]
}

/// The lines of the layout `sidebar` of the scenarios.
pub fn sidebar_lines() -> &'static [&'static str] {
    &[
        "output",
        "tabs above main",
        "editor below main",
        "statusline below editor",
        "output as notices right of main, 30%",
        "[outputs.main]",
        r#"show = ["main"]"#,
    ]
}

/// `model` after the first read of the clock, as the loop of `run` sends it first. The
/// statusline of the default layout shows a time, so that read starts the tick of the clock.
pub fn clocked(mut model: Client) -> Client {
    let effects = update(&mut model, Msg::Clock(0));
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::Wait {
                then: Timer::Tick,
                ..
            }]
        ),
        "{effects:?}"
    );
    model
}

/// The id of the world `name` in each test: the same id for the same name each time.
pub fn id(name: &str) -> WorldId {
    id_of(name, "the first journal")
}

/// The id that a restore of another journal gives the world `name`: not the id of [`id`].
pub fn other_id(name: &str) -> WorldId {
    id_of(name, "another journal")
}

/// An id for the world `name` in `journal`: the time part of a ULID, and then 16 digits from the
/// hash of the two texts.
fn id_of(name: &str, journal: &str) -> WorldId {
    let mut hasher = DefaultHasher::new();
    (name, journal).hash(&mut hasher);
    let text = format!("01ARZ3NDEK{:016X}", hasher.finish());
    WorldId::parse(&text).expect("the text of a ULID")
}

/// The world `name` with its id of [`id`].
pub fn named(name: &str) -> NamedWorld {
    NamedWorld::new(id(name), name)
}

/// The world `name` as the server lists it, with its id of [`id`].
pub fn world_of(name: &str) -> World {
    world_as(name, id(name))
}

/// The world `name` as the server lists it with the id `id`.
pub fn world_as(name: &str, id: WorldId) -> World {
    World {
        name: name.to_owned(),
        id: id.to_string(),
        ..Default::default()
    }
}

/// The sends of `effects`, as the name of the world and the text.
pub fn sends_of(effects: &[Effect]) -> Vec<(&str, &str)> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Send(send) => Some((send.world().name(), send.text())),
            _ => None,
        })
        .collect()
}

/// The first send of `effects`.
pub fn send_of(effects: &[Effect]) -> Send {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Send(send) => Some(send.clone()),
            _ => None,
        })
        .expect("a send")
}

/// The answer that the server took `send`.
pub fn taken(send: &Send) -> Reply {
    Reply {
        send: send.id(),
        answer: SendAnswer::Taken(None),
    }
}

/// The answer that refuses `send` for `reason`, a refusal with that message.
pub fn refused(send: &Send, reason: &str) -> Reply {
    Reply {
        send: send.id(),
        answer: SendAnswer::Refused(ClientError::Refused {
            refusal: Refusal::FailedPrecondition,
            message: reason.to_owned(),
        }),
    }
}

/// Sends the line `hi` to `world`, with the focus back where it was after the send, and gives
/// the refusal of the server for `reason`. Gives the effects of the refusal.
pub fn refuse_a_line(model: &mut Client, world: &str, reason: &str) -> Vec<Effect> {
    let back = model
        .focused()
        .filter(|focused| *focused != world)
        .map(str::to_owned);
    if back.is_some() || model.focused().is_none() {
        run_command(model, &format!("/world-switch {world}"));
    }
    type_text(model, "hi");
    let send = send_of(&press(model, KeyCode::Enter, Modifiers::NONE));
    if let Some(back) = back {
        run_command(model, &format!("/world-switch {back}"));
    }
    update(model, Msg::Reply(refused(&send, reason)))
}

/// The block name `name`.
pub fn block(name: &str) -> BlockName {
    BlockName::new(name).expect("a name")
}

/// The rectangle of the pane of `name` on an 80 by 24 screen, as `(first column, last column,
/// first row, last row)`, each from 1.
pub fn rect_of(app: &Client, name: &str) -> (u16, u16, u16, u16) {
    let solved = mu_tui::solved(app, 80, 24);
    let area = solved
        .pane_of(&block(name))
        .unwrap_or_else(|| panic!("no pane of {name}"))
        .area;
    (
        area.x + 1,
        area.x + area.width,
        area.y + 1,
        area.y + area.height,
    )
}

/// The color `red`, `green`, `blue` as the model of a test draws it: the nearest color of the
/// 256-color table, because the test has no `COLORTERM`.
pub fn xterm(red: u8, green: u8, blue: u8) -> Color {
    Color::Indexed(anstyle_lossy::rgb_to_xterm(anstyle::RgbColor(red, green, blue)).index())
}

/// The rows of the pane of `name` on an 80 by 24 screen, with no status column, no trailing spaces
/// and no empty row.
pub fn block_rows(app: &mut Client, name: &str) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    let (left, right, top, bottom) = rect_of(app, name);
    (top - 1..bottom)
        .map(|y| text_row(app, buffer, y, left - 1..right))
        .filter(|row| !row.is_empty())
        .collect()
}

/// The status columns of the outputs that row `y` of the screen `buffer` of `app` crosses. A title
/// row has none, and neither has the alert bar, which is in reverse and takes the whole row. The
/// hint with no world has none too, because it starts in the first column.
pub fn status_columns(app: &Client, buffer: &ratatui::buffer::Buffer, y: u16) -> Vec<u16> {
    let solved = mu_tui::solved(app, buffer.area.width, buffer.area.height);
    solved
        .panes
        .iter()
        .filter(|pane| {
            let first = pane.area.y + u16::from(pane.title);
            pane.blocks
                .iter()
                .any(|block| block.kind == BlockKind::Output)
                && (first..pane.area.y + pane.area.height).contains(&y)
        })
        .map(|pane| pane.area.x)
        .filter(|&x| !buffer[(x, y)].modifier.contains(Modifier::REVERSED))
        .filter(|&x| matches!(buffer[(x, y)].symbol(), " " | "▎" | "\u{fffd}"))
        .collect()
}

/// The text of row `y` of the screen `buffer` of `app` as [`row_of`] gives it, with no cell of a
/// status column.
pub fn text_row(
    app: &Client,
    buffer: &ratatui::buffer::Buffer,
    y: u16,
    columns: std::ops::Range<u16>,
) -> String {
    let status = status_columns(app, buffer, y);
    let mut row = String::new();
    let mut start = columns.start;
    for x in status.into_iter().filter(|x| columns.contains(x)) {
        row.push_str(&untrimmed(buffer, y, start..x));
        start = x + 1;
    }
    row.push_str(&untrimmed(buffer, y, start..columns.end));
    row.trim_end().to_owned()
}

/// The text of row `y` of `buffer` in the columns `columns`, with no trailing spaces. A wide
/// grapheme hides the cells after it, as on a terminal.
pub fn row_of(buffer: &ratatui::buffer::Buffer, y: u16, columns: std::ops::Range<u16>) -> String {
    untrimmed(buffer, y, columns).trim_end().to_owned()
}

fn untrimmed(buffer: &ratatui::buffer::Buffer, y: u16, columns: std::ops::Range<u16>) -> String {
    let mut row = String::new();
    let mut x = columns.start;
    while x < columns.end {
        let (_, symbol) = mu_tui::links::split(buffer[(x, y)].symbol());
        row.push_str(symbol);
        x += u16::try_from(unicode_width::UnicodeWidthStr::width(symbol).max(1)).unwrap_or(1);
    }
    row
}

/// Presses the key `code` with `modifiers`, and returns the effects.
pub fn press(model: &mut Client, code: KeyCode, modifiers: Modifiers) -> Vec<Effect> {
    update(
        model,
        Msg::Terminal(TermEvent::Key(KeyEvent::new(code, modifiers))),
    )
}

/// Types `text` and presses Enter, and returns the effects.
pub fn run_command(model: &mut Client, text: &str) -> Vec<Effect> {
    type_text(model, text);
    press(model, KeyCode::Enter, Modifiers::NONE)
}

/// The line `text` from the game of `world`, in the streams `streams`.
pub fn game_event(world: &str, text: &str, streams: &[&str]) -> ClientEvent {
    ClientEvent::Event(Event {
        world: world.to_owned(),
        world_id: id(world).to_string(),
        kind: EventKind::EVENT_KIND_LINE.into(),
        source: Source::SOURCE_GAME.into(),
        text: text.to_owned(),
        streams: streams.iter().map(ToString::to_string).collect(),
        ..Default::default()
    })
}

/// The message of [`game_event`].
pub fn game_line(world: &str, text: &str, streams: &[&str]) -> Msg {
    Msg::Client(game_event(world, text, streams))
}

/// The line `line <seq>` from the game of `world`, as the event `seq` of the journal.
pub fn numbered(world: &str, seq: u64) -> ClientEvent {
    let ClientEvent::Event(event) = game_event(world, &format!("line {seq}"), &[]) else {
        unreachable!("a game event is an event");
    };
    ClientEvent::Event(Event { seq, ..event })
}

/// A Reset to a journal with the events `first` to `last`.
pub fn reset_to(first: u64, last: u64) -> ClientEvent {
    ClientEvent::Reset {
        cause: ResetCause::Journal,
        streams_version: StreamsVersion::default(),
        journal_id: "i".to_owned().into(),
        first_seq: first,
        last_seq: last,
    }
}

/// Types each char of `text`. A key can only ask for the pause before the ghost text.
pub fn type_text(model: &mut Client, text: &str) {
    for c in text.chars() {
        let effects = press(model, KeyCode::Char(c), Modifiers::NONE);
        assert!(effects.iter().all(is_ghost_wait), "{effects:?}");
    }
}

/// Whether `effect` is the pause before the ghost text.
pub fn is_ghost_wait(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Wait {
            then: Timer::Ghost(_),
            ..
        }
    )
}

/// Types each line, with Ctrl+J between each two.
pub fn type_lines(model: &mut Client, lines: &[&str]) {
    for (index, line) in lines.iter().enumerate() {
        if index > 0 {
            assert_eq!(press(model, KeyCode::Char('j'), Modifiers::CONTROL), []);
        }
        type_text(model, line);
    }
}

/// The leader of an info line in the built-in theme, with the space after it.
pub const INFO: &str = "💬 ";
/// The leader of a warning line in the built-in theme, with the space after it.
pub const WARNING: &str = "🔶 ";
/// The leader of an error line in the built-in theme, with the space after it.
pub const ERROR: &str = "⛔ ";
/// The leader of a system line in the built-in theme, with the space after it.
pub const SYSTEM: &str = "🔌 ";

/// The info line `text` of the built-in theme.
pub fn info(text: &str) -> String {
    format!("{INFO}{text}")
}

/// The warning line `text` of the built-in theme.
pub fn warning(text: &str) -> String {
    format!("{WARNING}{text}")
}

/// The error line `text` of the built-in theme.
pub fn error(text: &str) -> String {
    format!("{ERROR}{text}")
}

/// The system line `text` of the built-in theme.
pub fn system(text: &str) -> String {
    format!("{SYSTEM}{text}")
}

/// Whether `row` starts with the leader of a warning line of the built-in theme.
pub fn is_warning(row: &str) -> bool {
    row.starts_with(WARNING)
}

/// Whether `row` starts with the leader of an error line of the built-in theme.
pub fn is_error(row: &str) -> bool {
    row.starts_with(ERROR)
}

/// Whether `row` starts with the leader of an info line of the built-in theme.
pub fn is_info(row: &str) -> bool {
    row.starts_with(INFO)
}

/// Whether `row` starts with the leader of a notice line of the built-in theme.
pub fn is_notice(row: &str) -> bool {
    [INFO, WARNING, ERROR]
        .iter()
        .any(|leader| row.starts_with(leader))
}

/// The built-in theme as the reply of the server carries it. The server always sends the whole
/// theme.
pub fn builtin_theme<M: FromIterator<(String, String)>>() -> M {
    mu_config::theme::Theme::builtin()
        .to_reply()
        .into_iter()
        .collect()
}

/// Presses Esc to remove the alert bar, so that the top row of `main` shows its line again. With no
/// alert bar, nothing changes.
pub fn dismiss(model: &mut Client) {
    if model.shows_an_alert() {
        assert_eq!(press(model, KeyCode::Escape, Modifiers::NONE), []);
    }
}

/// A terminal for `draw_frame`: a `TestBackend` that also takes bytes. It records in order the
/// bytes between two other events as one `write` entry, each `io::Write` flush as `flush`, each
/// draw of cells as `cells`, each show, hide and move of the cursor, each clear, and each
/// `Backend` flush as `flush backend`. Reads of the size and of the cursor leave no entry.
pub struct Recorder {
    pub screen: TestBackend,
    pub log: Vec<String>,
    /// Each draw of cells and the bytes around it, in order.
    pub drawn: Vec<Drawn>,
    /// Whether the cells of a frame fail with an error of the terminal.
    pub refuses_cells: bool,
    /// Whether each `io::Write` flush fails with an error of the terminal.
    pub refuses_flush: bool,
}

/// What a [`Recorder`] got.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drawn {
    /// The bytes of the writes between two draws of cells.
    Bytes(Vec<u8>),
    /// One draw: the column, the row and the symbol of each cell.
    Cells(Vec<(u16, u16, String)>),
}

impl Recorder {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            screen: TestBackend::new(width, height),
            log: Vec::new(),
            drawn: Vec::new(),
            refuses_cells: false,
            refuses_flush: false,
        }
    }
}

impl std::io::Write for Recorder {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let bytes = buf.escape_ascii().to_string();
        match self.log.last_mut() {
            Some(last) if last.starts_with("write ") => last.push_str(&bytes),
            _ => self.log.push(format!("write {bytes}")),
        }
        match self.drawn.last_mut() {
            Some(Drawn::Bytes(bytes)) => bytes.extend_from_slice(buf),
            _ => self.drawn.push(Drawn::Bytes(buf.to_vec())),
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.log.push("flush".to_owned());
        if self.refuses_flush {
            return Err(std::io::Error::other("the terminal refused the flush"));
        }
        Ok(())
    }
}

impl ratatui::backend::Backend for Recorder {
    type Error = std::io::Error;

    fn draw<'a, I>(&mut self, content: I) -> std::io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a ratatui::buffer::Cell)>,
    {
        self.log.push("cells".to_owned());
        if self.refuses_cells {
            return Err(std::io::Error::other("the terminal refused the cells"));
        }
        let cells: Vec<_> = content.collect();
        let symbols = cells
            .iter()
            .map(|(x, y, cell)| (*x, *y, cell.symbol().to_owned()));
        self.drawn.push(Drawn::Cells(symbols.collect()));
        let Ok(()) = self.screen.draw(cells.into_iter());
        Ok(())
    }

    fn hide_cursor(&mut self) -> std::io::Result<()> {
        self.log.push("hide cursor".to_owned());
        let Ok(()) = self.screen.hide_cursor();
        Ok(())
    }

    fn show_cursor(&mut self) -> std::io::Result<()> {
        self.log.push("show cursor".to_owned());
        let Ok(()) = self.screen.show_cursor();
        Ok(())
    }

    fn get_cursor_position(&mut self) -> std::io::Result<ratatui::layout::Position> {
        let Ok(position) = self.screen.get_cursor_position();
        Ok(position)
    }

    fn set_cursor_position<P: Into<ratatui::layout::Position>>(
        &mut self,
        position: P,
    ) -> std::io::Result<()> {
        let position = position.into();
        self.log
            .push(format!("move cursor {},{}", position.x, position.y));
        let Ok(()) = self.screen.set_cursor_position(position);
        Ok(())
    }

    fn clear(&mut self) -> std::io::Result<()> {
        self.log.push("clear".to_owned());
        let Ok(()) = self.screen.clear();
        Ok(())
    }

    fn clear_region(&mut self, clear_type: ratatui::backend::ClearType) -> std::io::Result<()> {
        self.log.push(format!("clear {clear_type}"));
        let Ok(()) = self.screen.clear_region(clear_type);
        Ok(())
    }

    fn size(&self) -> std::io::Result<ratatui::layout::Size> {
        let Ok(size) = self.screen.size();
        Ok(size)
    }

    fn window_size(&mut self) -> std::io::Result<ratatui::backend::WindowSize> {
        let Ok(size) = self.screen.window_size();
        Ok(size)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.log.push("flush backend".to_owned());
        let Ok(()) = ratatui::backend::Backend::flush(&mut self.screen);
        Ok(())
    }
}
