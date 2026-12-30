//! The Lua scripts of one world: their load, their limits and their run on a line of input.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use mlua::{
    Function, Lua, LuaOptions, LuaString, StdLib, Table, UserData, Value, Variadic, VmState,
};

use crate::rules::SLOW_CALL;
use crate::script::{Hook, HookAction, LogLevel, Note, NoteKind, PlayerLine};
use crate::world::{LayerOrigin, ResolvedWorld, Script};
use crate::world_ids::IdCell;
use ulid::Ulid;

/// The most steps of one call of an input function, and of one load of a script. A step is
/// one interrupt of Luau: one turn of a loop, one call of a function, one return of a function,
/// or one try of a pattern match.
pub const STEP_LIMIT: u64 = 1_000_000;

/// The most bytes of the Lua state of one world.
pub const MEMORY_LIMIT: usize = 16 * 1024 * 1024;

/// The most time of one call of an input function, and of one load of a script. The host reads
/// the clock once in each [`CLOCK_STEPS`] steps, so a call stops within that count of steps
/// after this time.
pub const TIME_LIMIT: Duration = Duration::from_secs(1);

/// The count of steps from one read of the clock to the next. A read at each step makes a call
/// about three times slower.
pub const CLOCK_STEPS: u64 = 256;

/// The most characters of one log text. The host cuts a longer text.
pub const LOG_TEXT_MAX: usize = 1024;

/// The most log notes of one call of an input function, and of one load of a script. The host
/// drops the notes after them.
pub const LOG_NOTES_MAX: usize = 100;

/// The most characters of the text of one refusal. The host cuts a longer text.
pub const REFUSAL_TEXT_MAX: usize = 1024;

/// The libraries that a script gets.
const LIBRARIES: &[&str] = &["string", "table", "math", "utf8"];

/// The names of the base library that a script gets. Beside them a script has only the tables
/// of [`LIBRARIES`], and `_G`, `mu`, `print` and `require`, which `load_script` sets. Beside
/// them a module has only the tables of [`LIBRARIES`] and `_G`: no `mu`, `print` or `require`.
const BASE_NAMES: &[&str] = &[
    "assert",
    "error",
    "pcall",
    "xpcall",
    "ipairs",
    "next",
    "pairs",
    "select",
    "getmetatable",
    "setmetatable",
    "rawequal",
    "rawget",
    "rawlen",
    "rawset",
    "tonumber",
    "tostring",
    "type",
    "_VERSION",
];

/// A built-in module: the name that `require` takes, and its Luau text.
pub type Module = (&'static str, &'static str);

/// The modules that `require` loads. No module comes from a file of the configuration.
pub const BUILT_IN_MODULES: &[Module] = &[("@mu/mux", include_str!("lua/mux.lua"))];

/// The value of `mu.refuse`. Its user value is the text of the refusal, as a Lua string, so the
/// text counts against the memory limit.
struct Refusal;

impl UserData for Refusal {}

/// The functions that a script registered.
#[derive(Clone, Default)]
struct Functions {
    /// The function of `mu.on_input`, or none.
    input: Option<Function>,
    /// The function of `mu.on_idle`, or none.
    idle: Option<Function>,
}

impl Functions {
    /// The function of `kind`, or none.
    fn get(&self, kind: Kind) -> Option<&Function> {
        match kind {
            Kind::Input => self.input.as_ref(),
            Kind::Idle => self.idle.as_ref(),
        }
    }

    /// The place of the function of `kind`.
    fn get_mut(&mut self, kind: Kind) -> &mut Option<Function> {
        match kind {
            Kind::Input => &mut self.input,
            Kind::Idle => &mut self.idle,
        }
    }

    /// Whether the script registered no function, so that it does not load.
    fn is_empty(&self) -> bool {
        self.input.is_none() && self.idle.is_none()
    }
}

/// The functions that the load of a script fills.
type Slot = Arc<Mutex<Functions>>;

/// A kind of function that a script registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The function of `mu.on_input`, which runs on each line of the player.
    Input,
    /// The function of `mu.on_idle`, which runs on each anti-idle line.
    Idle,
}

impl Kind {
    /// The function of `mu` that registers it.
    fn register(self) -> &'static str {
        match self {
            Self::Input => "mu.on_input",
            Self::Idle => "mu.on_idle",
        }
    }

    /// Its name in a note.
    fn name(self) -> &'static str {
        match self {
            Self::Input => "input function",
            Self::Idle => "idle function",
        }
    }
}

/// One run of the functions of one kind, with its arguments.
#[derive(Clone, Copy)]
enum Call<'a> {
    /// The input functions on a line of the player.
    Input(PlayerLine<'a>),
    /// The idle functions on the anti-idle line.
    Idle(&'a str),
}

impl<'a> Call<'a> {
    fn kind(self) -> Kind {
        match self {
            Self::Input(_) => Kind::Input,
            Self::Idle(_) => Kind::Idle,
        }
    }

    /// The line of the first function.
    fn text(self) -> &'a str {
        match self {
            Self::Input(line) => line.text,
            Self::Idle(line) => line,
        }
    }

    /// Calls `function` on `text`: the line, or the text that the function before it gave.
    fn call(self, function: &Function, text: &str) -> mlua::Result<Value> {
        match self {
            Self::Input(line) => function.call::<Value>((text, line.origin.name())),
            Self::Idle(_) => function.call::<Value>(text),
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The clock that the step interrupt reads.
type Clock = Box<dyn Fn() -> Instant + Send + Sync>;

/// What the functions of the Lua state share with the host.
struct Shared {
    /// The steps of the running call or load.
    count: AtomicU64,
    clock: Clock,
    /// The time at the start of the running call or load.
    started: Mutex<Instant>,
    /// Whether the running call or load ran for more than [`TIME_LIMIT`].
    late: AtomicBool,
    /// The log notes of the running call or load: [`LOG_NOTES_MAX`] notes at most, and then
    /// one note that says that the host dropped the rest.
    notes: Mutex<Vec<Note>>,
}

impl Shared {
    fn new(clock: Clock) -> Self {
        let started = Mutex::new(clock());
        Self {
            count: AtomicU64::default(),
            clock,
            started,
            late: AtomicBool::default(),
            notes: Mutex::default(),
        }
    }

    /// Whether the running call is past [`STEP_LIMIT`].
    fn over(&self) -> bool {
        self.count.load(Ordering::Relaxed) > STEP_LIMIT
    }

    /// Whether the running call ran for more than [`TIME_LIMIT`] at one of its steps.
    fn late(&self) -> bool {
        self.late.load(Ordering::Relaxed)
    }

    /// Starts the count and the time of a new call or load.
    fn start(&self) {
        self.count.store(0, Ordering::Relaxed);
        self.late.store(false, Ordering::Relaxed);
        *lock(&self.started) = (self.clock)();
    }

    /// Counts one step of the running call or load. An error when the call is past
    /// [`STEP_LIMIT`], or ran for more than [`TIME_LIMIT`] at a read of the clock. After such
    /// a read, each step of the call is an error.
    fn step(&self) -> mlua::Result<VmState> {
        let count = self.count.fetch_add(1, Ordering::Relaxed);
        if count >= STEP_LIMIT {
            return Err(mlua::Error::runtime("the step limit"));
        }
        if count.is_multiple_of(CLOCK_STEPS)
            && (self.clock)().duration_since(*lock(&self.started)) > TIME_LIMIT
        {
            self.late.store(true, Ordering::Relaxed);
        }
        if self.late() {
            return Err(mlua::Error::runtime("the time limit"));
        }
        Ok(VmState::Continue)
    }

    /// Adds a log note of `script` with at most [`LOG_TEXT_MAX`] characters of `text`. After
    /// [`LOG_NOTES_MAX`] notes of one call, it adds one warning that says so, and then nothing.
    fn log(&self, script: &str, level: LogLevel, text: &[u8]) {
        let mut notes = lock(&self.notes);
        let note = match notes.len().cmp(&LOG_NOTES_MAX) {
            std::cmp::Ordering::Less => Note::Log {
                script: script.to_owned(),
                level,
                text: cut(text, LOG_TEXT_MAX),
            },
            std::cmp::Ordering::Equal => Note::Log {
                script: script.to_owned(),
                level: LogLevel::Warn,
                text: format!(
                    "one call writes {LOG_NOTES_MAX} log lines at most, so the server dropped the rest"
                ),
            },
            std::cmp::Ordering::Greater => return,
        };
        notes.push(note);
    }

    fn take_notes(&self) -> Vec<Note> {
        std::mem::take(&mut lock(&self.notes))
    }
}

/// Runs one call of a function of a script, and gives its result with its time.
trait Timer {
    fn time<T>(&mut self, script: &str, call: impl FnOnce() -> T) -> (T, Duration);
}

/// The timer of [`LuaHost::run`]: it reads the clock before and after the call.
struct Stopwatch;

impl Timer for Stopwatch {
    fn time<T>(&mut self, _script: &str, call: impl FnOnce() -> T) -> (T, Duration) {
        let start = Instant::now();
        let value = call();
        (value, start.elapsed())
    }
}

/// A script with an input function, an idle function, or both.
struct Loaded {
    name: String,
    functions: Functions,
}

impl Loaded {
    /// The function of `kind`, or none.
    fn function(&self, kind: Kind) -> Option<&Function> {
        self.functions.get(kind)
    }
}

/// What one function of a script made of a line.
enum Outcome {
    /// The line goes on as it is.
    Pass,
    /// The line goes on with this text.
    Text(String),
    /// The line is dropped.
    Drop,
    /// The line is refused with this text.
    Refuse(String),
    /// The line is held, with this note.
    Held(Note),
    /// The line is held and the script goes off, with this note.
    Limit(Note),
}

/// The scripts of one world in one Lua state. Each script has its own environment.
pub struct LuaHost {
    /// The scripts with an input function or an idle function, in the run order.
    scripts: Vec<Loaded>,
    /// The names of the scripts that did not load, in the run order.
    failed: Vec<String>,
    shared: Arc<Shared>,
    /// The places in `scripts` of the scripts that are off. A run holds this lock from its
    /// first script to its last, so one line runs at a time.
    off: Mutex<BTreeSet<usize>>,
    /// The cell of the id of the world.
    id: Arc<IdCell>,
    /// The id that the tables `mu.world` hold, and the table of each script.
    world_tables: Mutex<WorldTables>,
    /// The state that the functions of `scripts` need, or none for a state that did not start.
    _lua: Option<Lua>,
}

/// The table `mu.world` of each script of one state, with the id that the tables hold.
struct WorldTables {
    id: Ulid,
    tables: Vec<Table>,
}

impl LuaHost {
    /// Loads each script of `world` in its run order. A script that fails is not in the host,
    /// and gives one note of the kind `lua-load`, whose text starts with the name of the
    /// script. A log call at a load gives a log note. The key `id` of `mu.world` holds the id of
    /// the cell `id`, at the load and at each later call of a script.
    #[must_use]
    pub fn load(world: &ResolvedWorld, id: &Arc<IdCell>) -> (Self, Vec<Note>) {
        Self::load_with(world, id, BUILT_IN_MODULES, Instant::now)
    }

    fn load_with(
        world: &ResolvedWorld,
        id: &Arc<IdCell>,
        modules: &'static [Module],
        clock: impl Fn() -> Instant + Clone + Send + Sync + 'static,
    ) -> (Self, Vec<Note>) {
        match Self::build(world, id, modules, Box::new(clock.clone())) {
            Ok(loaded) => loaded,
            Err(error) => {
                let text = format!(" the Lua state did not start: {}", message(&error));
                let notes = world
                    .scripts
                    .iter()
                    .map(|script| load_note(&name_of(script), &text))
                    .collect();
                let host = Self {
                    scripts: Vec::new(),
                    failed: world.scripts.iter().map(|s| s.name.clone()).collect(),
                    shared: Arc::new(Shared::new(Box::new(clock))),
                    off: Mutex::default(),
                    id: Arc::clone(id),
                    world_tables: Mutex::new(WorldTables {
                        id: id.get(),
                        tables: Vec::new(),
                    }),
                    _lua: None,
                };
                (host, notes)
            }
        }
    }

    fn build(
        world: &ResolvedWorld,
        id: &Arc<IdCell>,
        modules: &'static [Module],
        clock: Clock,
    ) -> mlua::Result<(Self, Vec<Note>)> {
        let lua = new_state()?;
        let shared = Arc::new(Shared::new(clock));
        let base = base_table(&lua)?;
        let counter = Arc::clone(&shared);
        lua.set_interrupt(move |_| counter.step());
        lua.set_memory_limit(MEMORY_LIMIT)?;

        let mut scripts = Vec::new();
        let mut failed = Vec::new();
        let mut notes = Vec::new();
        let mut world_tables = WorldTables {
            id: id.get(),
            tables: Vec::new(),
        };
        for script in &world.scripts {
            let name = name_of(script);
            let slot = Slot::default();
            shared.start();
            let result = load_script(
                &lua,
                &base,
                modules,
                &shared,
                world,
                &mut world_tables,
                script,
                &name,
                &slot,
            );
            notes.append(&mut shared.take_notes());
            match result {
                Ok(()) => {
                    let functions = lock(&slot).clone();
                    if !functions.is_empty() {
                        scripts.push(Loaded {
                            name: script.name.clone(),
                            functions,
                        });
                    }
                }
                Err(error) => {
                    failed.push(script.name.clone());
                    notes.push(load_note(&name, &load_error(&shared, &name, &error)));
                }
            }
        }
        let host = Self {
            scripts,
            failed,
            shared,
            off: Mutex::default(),
            id: Arc::clone(id),
            world_tables: Mutex::new(world_tables),
            _lua: Some(lua),
        };
        Ok((host, notes))
    }

    /// The names of the scripts that did not load, in the run order. The load gave one note of
    /// the kind `lua-load` for each one, in the same order.
    #[must_use]
    pub fn failed(&self) -> &[String] {
        &self.failed
    }

    /// Runs the input function of each script that is on, in the run order, on one line. Each
    /// function gets the text that the function before it gave. A drop, a refusal and a held
    /// line end the run. A held line is a gag with a note in `notes`.
    pub fn run(&self, line: PlayerLine<'_>, notes: &mut Vec<Note>) -> HookAction {
        self.run_with(&mut Stopwatch, Call::Input(line), notes)
    }

    /// Runs the idle function of each script that is on, in the run order, on the anti-idle
    /// line. The run ends as for [`LuaHost::run`]. A refusal is a held line, as a Lua error.
    pub fn run_idle(&self, line: &str, notes: &mut Vec<Note>) -> HookAction {
        self.run_with(&mut Stopwatch, Call::Idle(line), notes)
    }

    /// Runs the functions of the kind of `call`. A script that is off, or has no function of
    /// that kind, does not run. The two kinds share the off state of a script.
    fn run_with(
        &self,
        timer: &mut impl Timer,
        call: Call<'_>,
        notes: &mut Vec<Note>,
    ) -> HookAction {
        let kind = call.kind();
        let mut off = lock(&self.off);
        self.write_id();
        let mut changed: Option<String> = None;
        for (place, script) in self.scripts.iter().enumerate() {
            let Some(function) = script.function(kind) else {
                continue;
            };
            if off.contains(&place) {
                continue;
            }
            let text = changed.as_deref().unwrap_or(call.text());
            self.shared.start();
            let (result, took) = timer.time(&script.name, || call.call(function, text));
            notes.append(&mut self.shared.take_notes());
            let outcome = self.outcome(kind, &script.name, text, result);
            let stopped = matches!(outcome, Outcome::Limit(_));
            let slow = (took > SLOW_CALL && !stopped).then(|| {
                off.insert(place);
                Note::Error {
                    kind: NoteKind::Slow,
                    text: format!(
                        "script {}: one call took more than {} ms, so the script is off until the world connects again",
                        script.name,
                        SLOW_CALL.as_millis()
                    ),
                }
            });
            let action = match outcome {
                Outcome::Pass => None,
                Outcome::Text(text) => {
                    changed = Some(text);
                    None
                }
                Outcome::Drop => Some(HookAction::Gag),
                Outcome::Refuse(text) => Some(HookAction::Refuse { text }),
                Outcome::Held(note) => {
                    notes.push(note);
                    Some(HookAction::Gag)
                }
                Outcome::Limit(note) => {
                    off.insert(place);
                    notes.push(note);
                    Some(HookAction::Gag)
                }
            };
            notes.extend(slow);
            if let Some(action) = action {
                return action;
            }
        }
        match changed {
            Some(text) => HookAction::Change {
                text: Some(text),
                streams: None,
            },
            None => HookAction::Pass,
        }
    }

    /// Writes the id of the cell to the key `id` of each table `mu.world`, if the cell holds
    /// another id than the tables. A restore of the journal can change the id of a world. A
    /// table that its script froze gets the id too, and stays frozen. If a write fails, the
    /// next call writes again.
    fn write_id(&self) {
        let id = self.id.get();
        let mut world_tables = lock(&self.world_tables);
        if world_tables.id == id {
            return;
        }
        let mut is_written = true;
        for table in &world_tables.tables {
            let is_frozen = table.is_readonly();
            if is_frozen {
                table.set_readonly(false);
            }
            // The set fails only when the state has no memory left.
            is_written &= table.raw_set("id", id.to_string()).is_ok();
            if is_frozen {
                table.set_readonly(true);
            }
        }
        if is_written {
            world_tables.id = id;
        }
    }

    /// What the result of one call of the function of `kind` of the script `name` on `line` does.
    /// For an idle function, a refusal is a held line.
    fn outcome(&self, kind: Kind, name: &str, line: &str, result: mlua::Result<Value>) -> Outcome {
        let held = |what: &str| {
            Outcome::Held(Note::Error {
                kind: NoteKind::Error,
                text: format!("script {name}: {what}, so the engine held the line: {line}"),
            })
        };
        let limit = |what: &str| {
            Outcome::Limit(Note::Error {
                kind: NoteKind::Limit,
                text: format!(
                    "script {name}: one call {what}, so the engine held the line and the script is off until the world connects again: {line}"
                ),
            })
        };
        match result {
            Ok(Value::Nil) => Outcome::Pass,
            Ok(Value::Boolean(false)) => Outcome::Drop,
            Ok(Value::String(text)) => match text.to_str() {
                Ok(text) => Outcome::Text(text.to_owned()),
                Err(_) => held(&format!(
                    "the {} returned a text that is not UTF-8",
                    kind.name()
                )),
            },
            Ok(value) => {
                let refusal = value
                    .as_userdata()
                    .filter(|data| data.is::<Refusal>())
                    .and_then(|data| data.user_value::<LuaString>().ok());
                match refusal {
                    Some(text) if kind == Kind::Input => {
                        Outcome::Refuse(cut(&text.as_bytes(), REFUSAL_TEXT_MAX))
                    }
                    Some(_) => held(&format!("the {} returned a refusal", kind.name())),
                    None => held(&format!(
                        "the {} returned a {}",
                        kind.name(),
                        kind_of(&value)
                    )),
                }
            }
            Err(_) if self.shared.over() => limit(&over_steps()),
            Err(_) if self.shared.late() => limit(&over_time()),
            Err(error) if is_memory(&error) => limit(&over_memory()),
            Err(error) => held(&message(&error)),
        }
    }
}

impl Hook for LuaHost {
    fn on_player_line(&self, line: PlayerLine<'_>, notes: &mut Vec<Note>) -> HookAction {
        self.run(line, notes)
    }

    fn on_idle(&self, line: &str, notes: &mut Vec<Note>) -> HookAction {
        self.run_idle(line, notes)
    }

    fn on_connect(&self) {
        lock(&self.off).clear();
    }
}

/// A Lua state with the libraries of [`LIBRARIES`]. The flags here and that list name the same
/// libraries: `load_script` reads each name of the list from the globals of the state.
fn new_state() -> mlua::Result<Lua> {
    let libraries = StdLib::STRING | StdLib::TABLE | StdLib::MATH | StdLib::UTF8;
    Lua::new_with(libraries, LuaOptions::default())
}

fn over_steps() -> String {
    format!("ran more than the step limit of {STEP_LIMIT} steps")
}

fn over_time() -> String {
    format!("ran for more than {} second", TIME_LIMIT.as_secs())
}

/// The first `most` characters of `text`. A byte that is not UTF-8 reads as the replacement
/// character.
fn cut(text: &[u8], most: usize) -> String {
    // A character has 4 bytes at most.
    let head = &text[..text.len().min(most.saturating_mul(4))];
    String::from_utf8_lossy(head).chars().take(most).collect()
}

fn over_memory() -> String {
    format!(
        "passed the memory limit of {} MiB",
        MEMORY_LIMIT / (1024 * 1024)
    )
}

/// What a load note calls a script: the path of its file. A script with no file has the
/// origin of its layer and then its name, such as `built-in`, the type and the name.
fn name_of(script: &Script) -> String {
    match &script.origin {
        LayerOrigin::File(path) => path.clone(),
        LayerOrigin::BuiltIn(name) => format!("built-in {name} {}", script.name),
        origin => format!("{origin} {}", script.name),
    }
}

fn load_note(name: &str, text: &str) -> Note {
    Note::Error {
        kind: NoteKind::Load,
        text: format!("{name}:{text}"),
    }
}

/// The text of a load note after the name of the script and its `:`.
fn load_error(shared: &Shared, name: &str, error: &mlua::Error) -> String {
    if shared.over() {
        return format!(" the load {}", over_steps());
    }
    if shared.late() {
        return format!(" the load {}", over_time());
    }
    if is_memory(error) {
        return format!(" the load {}", over_memory());
    }
    let message = message(error);
    // Lua starts the message of most errors with the name of the chunk and a line number.
    match message
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix(':'))
    {
        Some(rest) => rest.to_owned(),
        None => format!(" {message}"),
    }
}

/// A runtime error with the first line of `text` after the place of the Lua code that called the
/// running host function, as Lua writes the place of an error. More lines could look like the
/// stack that [`message`] reads.
fn caller_error(lua: &Lua, text: &str) -> mlua::Error {
    let text = text.lines().next().unwrap_or_default();
    let place = lua
        .inspect_stack(1, |debug| {
            let source = debug.source().short_src?.into_owned();
            Some(format!("{source}:{}", debug.current_line()?))
        })
        .flatten();
    mlua::Error::runtime(place.map_or_else(|| text.to_owned(), |place| format!("{place}: {text}")))
}

/// The name of the type of `value`, as `type` of Lua gives it.
fn kind_of(value: &Value) -> &'static str {
    match value {
        Value::Integer(_) | Value::Number(_) => "number",
        Value::Error(_) => "userdata",
        value => value.type_name(),
    }
}

/// The text argument `value` of the host function `name`: a string, or a number as Lua writes
/// it.
fn text_of(lua: &Lua, name: &str, value: Value) -> mlua::Result<LuaString> {
    let kind = kind_of(&value);
    lua.coerce_string(value)?
        .ok_or_else(|| caller_error(lua, &format!("{name} takes a text, but it got {kind}")))
}

/// The error under each callback error.
fn root(error: &mlua::Error) -> &mlua::Error {
    match error {
        mlua::Error::CallbackError { cause, .. } => root(cause),
        error => error,
    }
}

/// The stack of the innermost callback error of `error`.
fn innermost_traceback(error: &mlua::Error) -> Option<&str> {
    match error {
        mlua::Error::CallbackError { traceback, cause } => {
            Some(innermost_traceback(cause).unwrap_or(traceback))
        }
        _ => None,
    }
}

fn is_memory(error: &mlua::Error) -> bool {
    matches!(root(error), mlua::Error::MemoryError(_))
}

/// The first line of the message of `error`, without the stack that `mlua` can add. A message
/// with no place, such as the one of `error(text, 0)`, gets the place of the Lua code that
/// failed, from that stack.
fn message(error: &mlua::Error) -> String {
    let text = match root(error) {
        mlua::Error::SyntaxError { message, .. }
        | mlua::Error::RuntimeError(message)
        | mlua::Error::MemoryError(message) => message.clone(),
        error => error.to_string(),
    };
    let first = text.lines().next().unwrap_or_default();
    // The stack in the message is that of the error. The one of a callback error is that of the
    // call of the host function.
    let stack = text
        .rsplit_once("\nstack traceback:\n")
        .map(|(_, stack)| stack)
        .or_else(|| innermost_traceback(error))
        .unwrap_or_default();
    let places = || stack.lines().filter_map(place_of_frame);
    let has_place = places().any(|(chunk, _)| {
        first
            .strip_prefix(chunk)
            .and_then(|rest| rest.strip_prefix(':'))
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
    });
    match places().next() {
        Some((chunk, line)) if !has_place => format!("{chunk}:{line}: {first}"),
        _ => first.to_owned(),
    }
}

/// The name of the chunk and the line number of one line of a Lua stack, such as
/// `scripts/global/a.lua:3: in function 'f'`. A frame of the host has no line number.
fn place_of_frame(frame: &str) -> Option<(&str, u32)> {
    let (place, _) = frame.trim_start().split_once(": in ")?;
    let (chunk, line) = place.rsplit_once(':')?;
    Some((chunk, line.parse().ok()?))
}

/// The table that the environment of each script reads: the names of [`BASE_NAMES`]. The
/// metatable of the strings is closed, so no script reaches the table that the string methods
/// read.
fn base_table(lua: &Lua) -> mlua::Result<Table> {
    let globals = lua.globals();
    let strings: Table = lua.load("return getmetatable('')").eval()?;
    strings.set("__metatable", false)?;
    let base = lua.create_table()?;
    for name in BASE_NAMES {
        base.set(*name, globals.get::<Value>(*name)?)?;
    }
    Ok(base)
}

/// A new environment that reads the names of `base`, with its own `_G` and its own copy of each
/// table of [`LIBRARIES`].
fn environment(lua: &Lua, base: &Table) -> mlua::Result<Table> {
    let environment = lua.create_table()?;
    let metatable = lua.create_table()?;
    metatable.set("__index", base)?;
    metatable.set("__metatable", false)?;
    environment.set_metatable(Some(metatable))?;
    environment.set("_G", &environment)?;
    for name in LIBRARIES {
        let copy = lua.create_table()?;
        for pair in lua.globals().get::<Table>(*name)?.pairs::<Value, Value>() {
            let (key, value) = pair?;
            copy.raw_set(key, value)?;
        }
        environment.set(*name, copy)?;
    }
    Ok(environment)
}

/// The function `require` of one script. It runs the text of a module of `modules` once for
/// that script, in an environment of its own, and gives the same value at each later call, nil
/// too. It keeps the value, in a table of one item, only after the text returns, so a module
/// that fails runs again at the next call.
fn require_function(lua: &Lua, base: &Table, modules: &'static [Module]) -> mlua::Result<Function> {
    let (base, cache) = (base.clone(), lua.create_table()?);
    lua.create_function(move |lua, value: Value| {
        let Value::String(name) = &value else {
            let kind = kind_of(&value);
            let text = format!("require takes the name of a built-in module, but it got {kind}");
            return Err(caller_error(lua, &text));
        };
        let name = name.to_string_lossy();
        if let Some(kept) = cache.raw_get::<Option<Table>>(name.as_str())? {
            return kept.raw_get(1);
        }
        let Some((_, text)) = modules.iter().find(|(known, _)| *known == name) else {
            return Err(caller_error(
                lua,
                &format!("require: no built-in module {name}"),
            ));
        };
        let value: Value = lua
            .load(*text)
            .set_name(format!("={name}"))
            .set_mode(mlua::chunk::ChunkMode::Text)
            .set_environment(environment(lua, &base)?)
            .eval()?;
        cache.raw_set(name.as_str(), lua.create_sequence_from([&value])?)?;
        Ok(value)
    })
}

/// Runs the text of `script` once in a new environment. `slot` gets its functions.
#[expect(
    clippy::too_many_arguments,
    reason = "each argument is a part of the state that the load of one script reads"
)]
fn load_script(
    lua: &Lua,
    base: &Table,
    modules: &'static [Module],
    shared: &Arc<Shared>,
    world: &ResolvedWorld,
    world_tables: &mut WorldTables,
    script: &Script,
    name: &str,
    slot: &Slot,
) -> mlua::Result<()> {
    let text = std::str::from_utf8(&script.text)
        .map_err(|_| mlua::Error::runtime("the file is not UTF-8"))?;
    let environment = environment(lua, base)?;
    let mu = mu_table(lua, shared, world, world_tables, &script.name, slot)?;
    environment.set("mu", mu)?;
    environment.set("require", require_function(lua, base, modules)?)?;
    let print = {
        let (shared, script_name) = (Arc::clone(shared), script.name.clone());
        let tostring: Function = lua.globals().get("tostring")?;
        lua.create_function(move |_, values: Variadic<Value>| {
            let mut text = Vec::new();
            for (place, value) in values.into_iter().enumerate() {
                // The log holds no more of the text than this.
                if cut(&text, LOG_TEXT_MAX).chars().count() == LOG_TEXT_MAX {
                    break;
                }
                if place > 0 {
                    text.push(b'\t');
                }
                text.extend_from_slice(&tostring.call::<LuaString>(value)?.as_bytes());
            }
            shared.log(&script_name, LogLevel::Info, &text);
            Ok(())
        })?
    };
    environment.set("print", print)?;
    let chunk_name = match &script.origin {
        LayerOrigin::File(path) => format!("@{path}"),
        _ => format!("={name}"),
    };
    lua.load(text)
        .set_name(chunk_name)
        .set_mode(mlua::chunk::ChunkMode::Text)
        .set_environment(environment)
        .exec()
}

/// The function of `mu` that puts a function of `kind` in `slot`. A value that is not a
/// function, and a second function of that kind, are errors of the load.
fn register_function(lua: &Lua, slot: &Slot, kind: Kind) -> mlua::Result<Function> {
    let slot = Arc::clone(slot);
    lua.create_function(move |lua, value: Value| {
        let function = match value {
            Value::Function(function) => function,
            other => {
                let text = format!(
                    "{} takes a function, but it got {}",
                    kind.register(),
                    kind_of(&other)
                );
                return Err(caller_error(lua, &text));
            }
        };
        let mut functions = lock(&slot);
        let place = functions.get_mut(kind);
        if place.is_some() {
            let text = format!(
                "{}: this script already has an {}",
                kind.register(),
                kind.name()
            );
            return Err(caller_error(lua, &text));
        }
        *place = Some(function);
        Ok(())
    })
}

/// The table `mu` of the script `script`. `world_tables` gets its table `mu.world`.
fn mu_table(
    lua: &Lua,
    shared: &Arc<Shared>,
    world: &ResolvedWorld,
    world_tables: &mut WorldTables,
    script: &str,
    slot: &Slot,
) -> mlua::Result<Table> {
    let mu = lua.create_table()?;
    mu.set("on_input", register_function(lua, slot, Kind::Input)?)?;
    mu.set("on_idle", register_function(lua, slot, Kind::Idle)?)?;
    mu.set(
        "refuse",
        lua.create_function(|lua, value: Value| {
            let refusal = lua.create_userdata(Refusal)?;
            refusal.set_user_value(text_of(lua, "mu.refuse", value)?)?;
            Ok(refusal)
        })?,
    )?;
    mu.set(
        "time",
        lua.create_function(|_, ()| {
            let now = SystemTime::now().duration_since(UNIX_EPOCH);
            Ok(now.map_or(0.0, |since| since.as_secs_f64()))
        })?,
    )?;

    let world_table = lua.create_table()?;
    world_table.set("name", world.name.as_str())?;
    world_table.set("id", world_tables.id.to_string())?;
    world_table.set("game", world.name.game())?;
    world_table.set("character", world.name.character())?;
    world_table.set("types", world.types.as_slice())?;
    world_table.set("login", world.login.as_ref().map(crate::world::Login::name))?;
    world_tables.tables.push(world_table.clone());
    mu.set("world", world_table)?;

    let log = lua.create_table()?;
    for level in [
        LogLevel::Debug,
        LogLevel::Info,
        LogLevel::Warn,
        LogLevel::Error,
    ] {
        let (shared, script) = (Arc::clone(shared), script.to_owned());
        let name = format!("mu.log.{}", level.name());
        let write = lua.create_function(move |lua, value: Value| {
            let text = text_of(lua, &name, value)?;
            shared.log(&script, level, &text.as_bytes());
            Ok(())
        })?;
        log.set(level.name(), write)?;
    }
    mu.set("log", log)?;
    Ok(mu)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Origin;

    const PATH: &str = "scripts/global";

    fn file(name: &str, text: &[u8]) -> Script {
        Script {
            name: name.to_owned(),
            origin: LayerOrigin::File(format!("{PATH}/{name}.lua")),
            text: text.to_vec(),
        }
    }

    fn aria() -> crate::WorldName {
        "alpha/aria".parse().unwrap()
    }

    /// A cell with the id of no world.
    fn no_id() -> Arc<IdCell> {
        IdCell::fixed(aria(), Ulid::nil())
    }

    fn world(scripts: &[(&str, &str)]) -> ResolvedWorld {
        ResolvedWorld {
            scripts: scripts
                .iter()
                .map(|(name, text)| file(name, text.as_bytes()))
                .collect(),
            ..ResolvedWorld::new("alpha/aria".parse().unwrap())
        }
    }

    /// A host of `scripts`, which all load with no note.
    fn host(scripts: &[(&str, &str)]) -> LuaHost {
        let (host, notes) = LuaHost::load(&world(scripts), &no_id());
        assert_eq!(notes, []);
        host
    }

    /// A host of the one script `a`, whose input function has the body `body`.
    fn function(body: &str) -> LuaHost {
        host(&[(
            "a",
            &format!("mu.on_input(function(line, origin) {body} end)"),
        )])
    }

    /// Sends `text` through the scripts of `host`, with a timer that reports no time.
    fn send(host: &LuaHost, text: &str) -> (HookAction, Vec<Note>) {
        send_timed(host, &mut Reports(Vec::new()), text)
    }

    fn change(text: &str) -> HookAction {
        HookAction::Change {
            text: Some(text.to_owned()),
            streams: None,
        }
    }

    /// The kind and the text of the one error note of `notes`.
    fn one_error(notes: &[Note]) -> (NoteKind, &str) {
        match notes {
            [Note::Error { kind, text }] => (*kind, text),
            notes => panic!("not one error note: {notes:?}"),
        }
    }

    /// The text of the one load note of `scripts`, and the host.
    fn load_error_of(scripts: &[Script]) -> (LuaHost, String) {
        let world = ResolvedWorld {
            scripts: scripts.to_vec(),
            ..ResolvedWorld::new("alpha/aria".parse().unwrap())
        };
        let (host, notes) = LuaHost::load(&world, &no_id());
        let (kind, text) = one_error(&notes);
        assert_eq!(kind, NoteKind::Load);
        (host, text.to_owned())
    }

    /// A clock that is 1 ms later at each read.
    fn ticking() -> impl Fn() -> Instant + Clone + Send + Sync + 'static {
        let (start, reads) = (Instant::now(), Arc::new(AtomicU64::new(0)));
        move || start + Duration::from_millis(reads.fetch_add(1, Ordering::Relaxed))
    }

    /// The host of the scripts of `bodies` on the clock [`ticking`]: each one is a name and
    /// the body of its input function.
    fn ticking_host(bodies: &[(&str, &str)]) -> LuaHost {
        let scripts = bodies
            .iter()
            .map(|(name, body)| {
                let text = format!("mu.on_input(function(line, origin) {body} end)");
                file(name, text.as_bytes())
            })
            .collect();
        let world = ResolvedWorld {
            scripts,
            ..ResolvedWorld::new("alpha/aria".parse().unwrap())
        };
        LuaHost::load_with(&world, &no_id(), BUILT_IN_MODULES, ticking()).0
    }

    fn ticking_function(body: &str) -> LuaHost {
        ticking_host(&[("a", body)])
    }

    /// The text of the one limit note of `notes`.
    fn limit_of(notes: &[Note]) -> &str {
        let (kind, text) = one_error(notes);
        assert_eq!(kind, NoteKind::Limit);
        text
    }

    const TIME_STOP: &str = "script a: one call ran for more than 1 second, so the engine held the line and the script is off until the world connects again: ";

    #[test]
    fn a_loop_on_each_side_of_the_time_limit() {
        let host = ticking_function(
            "for i = 1, (line == 'low' and 200000 or 300000) do end return line .. '!'",
        );
        assert_eq!(send(&host, "low"), (change("low!"), vec![]));
        let (action, notes) = send(&host, "high");
        assert_eq!(
            (action, limit_of(&notes)),
            (HookAction::Gag, format!("{TIME_STOP}high").as_str())
        );
        // The script is off.
        assert_eq!(send(&host, "low"), (HookAction::Pass, vec![]));
    }

    #[test]
    fn pcall_does_not_end_the_time_stop() {
        let host = ticking_function("pcall(function() while true do end end) return 'caught'");
        let (action, notes) = send(&host, "one");
        assert_eq!(
            (action, limit_of(&notes)),
            (HookAction::Gag, format!("{TIME_STOP}one").as_str())
        );
    }

    #[test]
    fn an_error_after_a_time_stop_is_no_time_stop() {
        let host = ticking_host(&[("a", "while true do end"), ("b", "error('boom')")]);
        send(&host, "one");
        let (_, notes) = send(&host, "two");
        assert_eq!(
            one_error(&notes),
            (
                NoteKind::Error,
                "script b: scripts/global/b.lua:1: boom, so the engine held the line: two"
            )
        );
    }

    #[test]
    fn a_load_past_the_time_limit() {
        let world = ResolvedWorld {
            scripts: vec![file("a", b"while true do end")],
            ..ResolvedWorld::new("alpha/aria".parse().unwrap())
        };
        let (host, notes) = LuaHost::load_with(&world, &no_id(), BUILT_IN_MODULES, ticking());
        assert_eq!(
            (one_error(&notes), host.failed()),
            (
                (
                    NoteKind::Load,
                    "scripts/global/a.lua: the load ran for more than 1 second"
                ),
                ["a".to_owned()].as_slice()
            )
        );
    }

    /// The texts of the log notes of `notes`, each with its level.
    fn logs(notes: &[Note]) -> Vec<(LogLevel, &str)> {
        notes
            .iter()
            .map(|note| match note {
                Note::Log { level, text, .. } => (*level, text.as_str()),
                note @ Note::Error { .. } => panic!("not a log note: {note:?}"),
            })
            .collect()
    }

    #[test]
    fn a_call_writes_100_log_lines_at_most() {
        let host = function("for i = 1, 150 do mu.log.info(i) end");
        let (first, second) = (send(&host, "one").1, send(&host, "two").1);
        let mut wanted: Vec<(LogLevel, String)> = (1..=100)
            .map(|line| (LogLevel::Info, line.to_string()))
            .collect();
        wanted.push((
            LogLevel::Warn,
            "one call writes 100 log lines at most, so the server dropped the rest".to_owned(),
        ));
        let wanted: Vec<(LogLevel, &str)> = wanted
            .iter()
            .map(|(level, text)| (*level, text.as_str()))
            .collect();
        assert_eq!((logs(&first), logs(&second)), (wanted.clone(), wanted));
    }

    #[test]
    fn a_long_refusal_is_cut() {
        let (action, _) = send(&function("return mu.refuse(('é'):rep(2000))"), "hi");
        let refused = HookAction::Refuse {
            text: "é".repeat(1024),
        };
        assert_eq!(action, refused);
    }

    #[test]
    fn print_stops_at_a_long_text() {
        let host = function(
            "local seen = 0
             local late = setmetatable({}, {__tostring = function() seen = seen + 1 return 'late' end})
             print(('x'):rep(5000), late)
             return tostring(seen)",
        );
        let (action, notes) = send(&host, "hi");
        assert_eq!(
            (action, logs(&notes)),
            (
                change("0"),
                vec![(LogLevel::Info, "x".repeat(1024).as_str())]
            )
        );
    }

    #[test]
    fn a_stopped_call_that_is_also_slow_gives_one_error() {
        let host = function("while true do end");
        let mut timer = Reports(vec![SLOW_CALL + Duration::from_nanos(1)]);
        let (action, notes) = send_timed(&host, &mut timer, "one");
        over_the_budget_of(&action, &notes, "one");
    }

    /// A timer that reports the times of `0` in order, and then no time.
    struct Reports(Vec<Duration>);

    impl Timer for Reports {
        fn time<T>(&mut self, _script: &str, call: impl FnOnce() -> T) -> (T, Duration) {
            let value = call();
            let took = if self.0.is_empty() {
                Duration::ZERO
            } else {
                self.0.remove(0)
            };
            (value, took)
        }
    }

    fn send_timed(host: &LuaHost, timer: &mut Reports, text: &str) -> (HookAction, Vec<Note>) {
        let mut notes = Vec::new();
        let line = PlayerLine {
            text,
            origin: Origin::Player,
        };
        let action = host.run_with(timer, Call::Input(line), &mut notes);
        (action, notes)
    }

    /// Runs the idle functions of `host` on the anti-idle line `text`.
    fn idle(host: &LuaHost, text: &str) -> (HookAction, Vec<Note>) {
        let mut notes = Vec::new();
        let action = host.run_idle(text, &mut notes);
        (action, notes)
    }

    #[test]
    fn a_script_reaches_only_the_allow_list() {
        let host = function(
            "local seen = {}
             for name in line:gmatch('%S+') do
                 if _G[name] ~= nil then seen[#seen + 1] = name end
             end
             return table.concat(seen, ' ')",
        );
        let own = [
            "string", "table", "math", "utf8", "mu", "print", "require", "_G",
        ];
        let mut hidden: Vec<String> = new_state()
            .unwrap()
            .globals()
            .pairs::<String, Value>()
            .map(|pair| pair.unwrap().0)
            .filter(|name| !BASE_NAMES.contains(&name.as_str()))
            .filter(|name| !own.contains(&name.as_str()))
            .collect();
        hidden.extend(["io", "os", "package", "debug", "coroutine", "bit32"].map(String::from));
        assert_eq!(send(&host, &hidden.join(" ")), (change(""), vec![]));
        assert_eq!(send(&host, &own.join(" ")).0, change(&own.join(" ")));
    }

    #[test]
    fn each_name_of_the_allow_list_is_in_a_script() {
        let list = BASE_NAMES
            .iter()
            .map(|name| format!("{name} ~= nil"))
            .collect::<Vec<_>>()
            .join(" and ");
        let (action, _) = send(&function(&format!("return tostring({list})")), "x");
        assert_eq!(action, change("true"));
    }

    #[test]
    fn a_second_input_function_fails_the_load() {
        let text = b"mu.on_input(function() end)\nmu.on_input(function() return 'x' end)";
        let (host, error) = load_error_of(&[file("two", text)]);
        assert!(error.starts_with("scripts/global/two.lua:2: "), "{error}");
        assert!(error.contains("already has an input function"), "{error}");
        assert_eq!(send(&host, "hi"), (HookAction::Pass, vec![]));
    }

    #[test]
    fn an_error_of_a_host_function_names_its_line() {
        let host = function("\nlocal x = 1\nmu.log.warn(nil)");
        let (action, notes) = send(&host, "hi");
        let wanted = "script a: scripts/global/a.lua:3: mu.log.warn takes a text, but it got nil, so the engine held the line: hi";
        assert_eq!(
            (action, one_error(&notes)),
            (HookAction::Gag, (NoteKind::Error, wanted))
        );
    }

    #[test]
    fn a_load_error_of_a_host_function_names_its_line() {
        let (_, error) = load_error_of(&[file("a", b"local x = 1\nmu.on_input(5)")]);
        assert_eq!(
            error,
            "scripts/global/a.lua:2: mu.on_input takes a function, but it got number"
        );
    }

    #[test]
    fn a_second_idle_function() {
        let text = b"mu.on_idle(function() end)\nmu.on_idle(function() return 'x' end)";
        let (host, error) = load_error_of(&[file("two", text)]);
        assert!(error.starts_with("scripts/global/two.lua:2: "), "{error}");
        assert!(error.contains("already has an idle function"), "{error}");
        assert_eq!(idle(&host, "@@"), (HookAction::Pass, vec![]));
    }

    #[test]
    fn an_idle_function_that_is_not_a_function() {
        let (_, error) = load_error_of(&[file("a", b"local x = 1\nmu.on_idle(5)")]);
        assert_eq!(
            error,
            "scripts/global/a.lua:2: mu.on_idle takes a function, but it got number"
        );
    }

    #[test]
    fn a_script_with_only_an_idle_function() {
        let host = host(&[("a", "mu.on_idle(function(line) return line .. ' x' end)")]);
        assert_eq!(idle(&host, "@@"), (change("@@ x"), vec![]));
        assert_eq!(send(&host, "hi"), (HookAction::Pass, vec![]));
    }

    #[test]
    fn an_idle_refusal_is_held() {
        let host = host(&[("a", "mu.on_idle(function() return mu.refuse('no') end)")]);
        let (action, notes) = idle(&host, "@@");
        let wanted =
            "script a: the idle function returned a refusal, so the engine held the line: @@";
        assert_eq!(
            (action, one_error(&notes)),
            (HookAction::Gag, (NoteKind::Error, wanted))
        );
    }

    #[test]
    fn an_idle_function_over_the_step_budget_turns_the_script_off() {
        let host = host(&[(
            "a",
            "mu.on_idle(function() for i = 1, 1010000 do end end)
             mu.on_input(function(line) return line .. '!' end)",
        )]);
        let (action, notes) = idle(&host, "@@");
        over_the_budget_of(&action, &notes, "@@");
        assert_eq!(send(&host, "hi"), (HookAction::Pass, vec![]));
    }

    #[test]
    fn an_input_function_over_the_step_budget_turns_off_the_idle_function() {
        let host = host(&[(
            "a",
            "mu.on_input(function() for i = 1, 1010000 do end end)
             mu.on_idle(function(line) return line .. ' x' end)",
        )]);
        over_the_budget(&host, "hi");
        assert_eq!(idle(&host, "@@"), (HookAction::Pass, vec![]));
    }

    #[test]
    fn bytecode_fails_the_load() {
        // The bytecode of an empty chunk is UTF-8 text, so the load does not stop at that check.
        let code = mlua::chunk::Compiler::new().compile("").unwrap();
        let (host, error) = load_error_of(&[file("bin", &code)]);
        assert!(error.starts_with("scripts/global/bin.lua:"), "{error}");
        assert_eq!(send(&host, "hi"), (HookAction::Pass, vec![]));
    }

    #[test]
    fn print_takes_a_text_that_is_not_utf8() {
        let host = function(
            "local odd = setmetatable({}, {__tostring = function() return '\\254' end})
             print('\\255', odd)
             return line .. '!'",
        );
        let (action, notes) = send(&host, "hi");
        assert_eq!(
            (action, logs(&notes)),
            (change("hi!"), vec![(LogLevel::Info, "\u{fffd}\t\u{fffd}")])
        );
    }

    #[test]
    fn a_file_that_is_not_utf8_fails_the_load() {
        let (_, error) = load_error_of(&[file("raw", b"local x = '\xc3'")]);
        assert_eq!(error, "scripts/global/raw.lua: the file is not UTF-8");
    }

    #[test]
    fn a_global_stays_in_its_script() {
        let host = host(&[
            ("a", "seen = 1 mu.on_input(function() seen = 2 end)"),
            ("b", "mu.on_input(function() return tostring(seen) end)"),
        ]);
        assert_eq!(send(&host, "x").0, change("nil"));
    }

    #[test]
    fn a_script_cannot_reach_the_base_table() {
        let host = host(&[
            (
                "a",
                "pcall(function() rawset(getmetatable(_G).__index, 'seen', 1) end)
                 mu.on_input(function() return tostring(getmetatable(_G)) end)",
            ),
            (
                "b",
                "mu.on_input(function(line) return line .. ' ' .. tostring(seen) end)",
            ),
        ]);
        assert_eq!(send(&host, "x").0, change("false nil"));
    }

    #[test]
    fn a_script_cannot_change_a_library_of_another_script() {
        let host = host(&[
            (
                "a",
                "string.seen = 1
                 pcall(function() getmetatable('').__index.seen = 1 end)
                 mu.on_input(function() return tostring(getmetatable('')) end)",
            ),
            (
                "b",
                "mu.on_input(function(line)
                     return table.concat({ line, tostring(string.seen), tostring(line.seen) }, ' ')
                 end)",
            ),
        ]);
        assert_eq!(send(&host, "x").0, change("false nil nil"));
    }

    #[test]
    fn a_load_error_with_no_place_names_the_line() {
        let (_, text) = load_error_of(&[file("a", b"local x = 1\nerror('bad', 0)")]);
        assert_eq!(text, "scripts/global/a.lua:2: bad");
    }

    #[test]
    fn a_load_note_starts_with_the_path() {
        let (_, error) = load_error_of(&[file("bad", b"local x = 1\n\nmu.on_input(function(line")]);
        assert!(error.starts_with("scripts/global/bad.lua:3: "), "{error}");
    }

    #[test]
    fn a_load_note_of_a_built_in_type_starts_with_its_name() {
        let script = Script {
            name: "greet".to_owned(),
            origin: LayerOrigin::BuiltIn("tinymux".to_owned()),
            text: b"error('bad')".to_vec(),
        };
        let (_, error) = load_error_of(&[script]);
        assert_eq!(error, "built-in tinymux greet:1: bad");
    }

    #[test]
    fn a_script_that_fails_leaves_the_others_in_the_host() {
        let scripts = [
            file("bad", b"mu.on_input(function(line"),
            file(
                "good",
                b"mu.on_input(function(line) return line .. '!' end)",
            ),
        ];
        let (host, _) = load_error_of(&scripts);
        assert_eq!(send(&host, "hi").0, change("hi!"));
    }

    #[test]
    fn a_script_with_no_input_function_loads() {
        assert_eq!(
            send(&host(&[("quiet", "local x = 1")]), "hi"),
            (HookAction::Pass, vec![])
        );
    }

    #[test]
    fn nothing_passes_the_line() {
        for body in ["", "return", "return nil"] {
            assert_eq!(
                send(&function(body), "hi"),
                (HookAction::Pass, vec![]),
                "{body}"
            );
        }
    }

    #[test]
    fn a_string_changes_the_line() {
        assert_eq!(
            send(&function("return line:upper()"), "hi"),
            (change("HI"), vec![])
        );
    }

    #[test]
    fn a_change_reaches_the_next_script() {
        let host = host(&[
            ("a", "mu.on_input(function(line) return line .. ' a' end)"),
            ("b", "mu.on_input(function(line) return line .. ' b' end)"),
        ]);
        assert_eq!(send(&host, "x").0, change("x a b"));
    }

    #[test]
    fn false_drops_the_line() {
        assert_eq!(
            send(&function("return false"), "hi"),
            (HookAction::Gag, vec![])
        );
    }

    #[test]
    fn a_refusal_refuses_the_line() {
        let refused = HookAction::Refuse {
            text: "not here".to_owned(),
        };
        assert_eq!(
            send(&function("return mu.refuse('not here')"), "hi"),
            (refused, vec![])
        );
    }

    #[test]
    fn a_number_holds_the_line() {
        let (action, notes) = send(&function("return 7"), "hi");
        assert_eq!(action, HookAction::Gag);
        assert_eq!(
            one_error(&notes),
            (
                NoteKind::Error,
                "script a: the input function returned a number, so the engine held the line: hi"
            )
        );
    }

    #[test]
    fn true_holds_the_line() {
        let host = function("if line == 'yes' then return true end return {}");
        for (line, value) in [("yes", "boolean"), ("tab", "table")] {
            let (action, notes) = send(&host, line);
            assert_eq!(action, HookAction::Gag, "{line}");
            let (kind, text) = one_error(&notes);
            assert_eq!(kind, NoteKind::Error, "{line}");
            assert!(
                text.starts_with("script a: ") && text.contains(value),
                "{text}"
            );
        }
        // The script stays on.
        assert_eq!(one_error(&send(&host, "yes").1).0, NoteKind::Error);
    }

    #[test]
    fn a_lua_error_holds_the_line() {
        let host = host(&[(
            "a",
            "mu.on_input(function(line)\n  if line == 'boom' then error('bad') end\nend)",
        )]);
        for _ in 0..2 {
            let (action, notes) = send(&host, "boom");
            assert_eq!(action, HookAction::Gag);
            assert_eq!(
                one_error(&notes),
                (
                    NoteKind::Error,
                    "script a: scripts/global/a.lua:2: bad, so the engine held the line: boom"
                )
            );
            assert_eq!(send(&host, "hi"), (HookAction::Pass, vec![]));
        }
    }

    #[test]
    fn a_lua_error_with_no_place_names_the_line() {
        let host = host(&[(
            "a",
            "local function deep()\n  error('bad', 0)\nend\nmu.on_input(function(line)\n  \
             if line == 'deep' then deep() end\n  \
             if line == 'table' then error({}) end\n  \
             if line == 'host' then\n    \
             local _, inner = pcall(mu.log.warn, {})\n    error(inner, 0)\n  end\n  \
             local _, inner = pcall(function() error('bad') end)\n  error(inner, 0)\nend)",
        )]);
        for (line, start) in [
            ("deep", "script a: scripts/global/a.lua:2: bad, so"),
            ("table", "script a: scripts/global/a.lua:6: table: "),
            (
                "host",
                "script a: scripts/global/a.lua:8: mu.log.warn takes a text",
            ),
            // The message holds its place already, so it gets no second one.
            ("again", "script a: scripts/global/a.lua:11: bad, so"),
        ] {
            let (action, notes) = send(&host, line);
            assert_eq!(action, HookAction::Gag, "{line}");
            let (_, text) = one_error(&notes);
            assert!(text.starts_with(start), "{text}");
        }
    }

    #[test]
    fn the_place_of_a_lua_error_is_that_of_the_failed_call() {
        for (body, start) in [
            (
                "local value = setmetatable({}, { __tostring = function()\n  \
                 local _, inner = pcall(mu.log.warn, {})\n  error(inner, 0)\nend })\nprint(value)",
                "script a: scripts/global/a.lua:2: mu.log.warn takes a text",
            ),
            (
                "require('x\\nstack traceback:\\n\\tfoo:9: in y')",
                "script a: scripts/global/a.lua:1: require: ",
            ),
        ] {
            let (_, notes) = send(&function(body), "hi");
            let (_, text) = one_error(&notes);
            assert!(text.starts_with(start), "{text}");
        }
    }

    #[test]
    fn a_caught_error_of_a_host_function_is_a_userdata() {
        let host = function("return select(2, pcall(mu.log.warn, {}))");
        let (_, notes) = send(&host, "hi");
        let (_, text) = one_error(&notes);
        assert!(text.contains("returned a userdata"), "{text}");
    }

    /// A host whose script `a` gives `first`, and whose script `b` writes a warning.
    fn then_a_warning(first: &str) -> LuaHost {
        host(&[
            ("a", &format!("mu.on_input(function() return {first} end)")),
            ("b", "mu.on_input(function() mu.log.warn('ran') end)"),
        ])
    }

    #[test]
    fn a_drop_ends_the_run() {
        assert_eq!(
            send(&then_a_warning("false"), "x"),
            (HookAction::Gag, vec![])
        );
    }

    #[test]
    fn a_refusal_ends_the_run() {
        let (action, notes) = send(&then_a_warning("mu.refuse('no')"), "x");
        assert_eq!(notes, []);
        assert!(matches!(action, HookAction::Refuse { .. }));
    }

    #[test]
    fn a_held_line_ends_the_run() {
        let (action, notes) = send(&then_a_warning("7"), "x");
        assert_eq!(action, HookAction::Gag);
        assert_eq!(one_error(&notes).0, NoteKind::Error);
    }

    #[test]
    fn each_origin_reaches_the_function() {
        let host = function("return origin");
        for origin in [Origin::Player, Origin::Script, Origin::System] {
            let line = PlayerLine { text: "x", origin };
            assert_eq!(host.run(line, &mut Vec::new()), change(origin.name()));
        }
    }

    /// A script that gives the sorted keys of `mu.world` and then its values.
    const WORLD_FIELDS: &str = "mu.on_input(function()
        local keys = {}
        for key in pairs(mu.world) do keys[#keys + 1] = key end
        table.sort(keys)
        local world = mu.world
        return table.concat(keys, ',') .. '|' .. world.name .. '|' .. world.game .. '|'
            .. world.character .. '|' .. table.concat(world.types, ',') .. '|'
            .. tostring(world.login)
    end)";

    #[test]
    fn the_world_table_holds_its_six_fields() {
        let world = ResolvedWorld {
            types: vec!["pennmush".to_owned(), "tinymux".to_owned()],
            scripts: vec![file("a", WORLD_FIELDS.as_bytes())],
            ..ResolvedWorld::with_default_login(
                "alpha/aria".parse().unwrap(),
                "env:PW".parse().unwrap(),
            )
        };
        let (host, _) = LuaHost::load(&world, &no_id());
        assert_eq!(
            send(&host, "x").0,
            change(
                "character,game,id,login,name,types|alpha/aria|alpha|aria|pennmush,tinymux|aria"
            )
        );
    }

    #[test]
    fn the_key_id_follows_the_cell() {
        let first = Ulid::from_parts(1, 1);
        let second = Ulid::from_parts(2, 2);
        let id = IdCell::fixed(aria(), first);
        let scripts = [("a", "mu.on_input(function() return mu.world.id end)")];
        let (host, notes) = LuaHost::load(&world(&scripts), &id);
        assert_eq!(notes, []);
        assert_eq!(send(&host, "x").0, change(&first.to_string()));
        id.set(second);
        assert_eq!(send(&host, "x").0, change(&second.to_string()));
    }

    #[test]
    fn a_frozen_table_follows_the_cell() {
        let first = Ulid::from_parts(1, 1);
        let second = Ulid::from_parts(2, 2);
        let id = IdCell::fixed(aria(), first);
        let scripts = [(
            "a",
            "table.freeze(mu.world)
             mu.on_input(function()
               return mu.world.id .. ' ' .. tostring(table.isfrozen(mu.world))
             end)",
        )];
        let (host, notes) = LuaHost::load(&world(&scripts), &id);
        assert_eq!(notes, []);
        assert_eq!(send(&host, "x").0, change(&format!("{first} true")));
        id.set(second);
        assert_eq!(send(&host, "x").0, change(&format!("{second} true")));
    }

    #[test]
    fn the_login_of_a_world_with_none_is_nil() {
        assert_eq!(
            send(&host(&[("a", WORLD_FIELDS)]), "x").0,
            change("character,game,id,name,types|alpha/aria|alpha|aria||nil")
        );
    }

    #[test]
    fn the_time_is_a_number_of_seconds() {
        let body = "return type(mu.time()) .. ' ' .. tostring(mu.time() > 1700000000)";
        assert_eq!(send(&function(body), "x").0, change("number true"));
    }

    /// Checks the limit note of a line that went over the step limit.
    fn over_the_budget(host: &LuaHost, line: &str) {
        let (action, notes) = send(host, line);
        over_the_budget_of(&action, &notes, line);
    }

    /// Checks that `action` and `notes` are the hold of `line` at the step limit.
    fn over_the_budget_of(action: &HookAction, notes: &[Note], line: &str) {
        assert_eq!(*action, HookAction::Gag);
        let (kind, text) = one_error(notes);
        assert_eq!(kind, NoteKind::Limit);
        assert!(
            text.starts_with("script a: ") && text.contains("step limit of 1000000"),
            "{text}"
        );
        assert!(text.ends_with(&format!(": {line}")), "{text}");
    }

    #[test]
    fn no_script_runs_past_the_budget() {
        let loops = [
            "while true do end",
            "while true do pcall(function() while true do end end) end",
            "xpcall(function() while true do end end, function() while true do end end)
             return 'caught'",
            "pcall(function() while true do end end) return 'caught'",
            "return tostring(string.find(('a'):rep(40), ('a*'):rep(8) .. 'b'))",
        ];
        for body in loops {
            let host = function(body);
            over_the_budget(&host, "one");
            // The script is off.
            assert_eq!(send(&host, "two"), (HookAction::Pass, vec![]), "{body}");
        }
    }

    #[test]
    fn pcall_gives_each_result_of_its_function() {
        let body = "local function count(...) return select('#', ...) end
            local ok, message = pcall(error, 'bad', 0)
            return table.concat({
                count(pcall(function() end)), count(pcall(function() return 1, nil end)),
                tostring(ok), message, count(xpcall(function() return 1 end, print)),
                select(2, xpcall(error, function(text) return 'handled ' .. text end, 'worse', 0)),
            }, ' ')";
        let result = change("1 3 false bad 2 handled worse");
        assert_eq!(send(&function(body), "x"), (result, vec![]));
    }

    #[test]
    fn a_call_under_the_limit_passes() {
        let host = function("for i = 1, 1000 do end return line .. '!'");
        for line in ["one", "two"] {
            assert_eq!(send(&host, line), (change(&format!("{line}!")), vec![]));
        }
    }

    #[test]
    fn an_endless_loop_fails_the_load() {
        let scripts = [
            file("a", b"while true do end"),
            file("b", b"mu.on_input(function(line) return line .. '!' end)"),
        ];
        let (host, error) = load_error_of(&scripts);
        assert_eq!(
            error,
            "scripts/global/a.lua: the load ran more than the step limit of 1000000 steps"
        );
        assert_eq!(send(&host, "x").0, change("x!"));
    }

    #[test]
    fn a_loop_of_990000_steps_passes() {
        let host = function("for i = 1, 990000 do end");
        for _ in 0..3 {
            assert_eq!(send(&host, "low"), (HookAction::Pass, vec![]));
        }
    }

    #[test]
    fn a_loop_of_1010000_steps_holds_the_line() {
        over_the_budget(&function("for i = 1, 1010000 do end"), "high");
    }

    #[test]
    fn two_scripts_on_one_line_each_get_the_limit() {
        let script = |name: &str| {
            format!(
                "mu.on_input(function(line) for i = 1, 600000 do end return line .. '{name}' end)"
            )
        };
        let host = host(&[("a", &script("a")), ("b", &script("b"))]);
        assert_eq!(send(&host, "x"), (change("xab"), vec![]));
    }

    #[test]
    fn a_call_over_the_memory_limit_holds_the_line() {
        let host = host(&[
            (
                "a",
                "mu.on_input(function() local big = ('x'):rep(32 * 1024 * 1024) end)",
            ),
            ("b", "mu.on_input(function(line) return line .. '!' end)"),
        ]);
        let (action, notes) = send(&host, "one");
        assert_eq!(action, HookAction::Gag);
        assert_eq!(
            one_error(&notes),
            (
                NoteKind::Limit,
                "script a: one call passed the memory limit of 16 MiB, so the engine held the line and the script is off until the world connects again: one"
            )
        );
        assert_eq!(send(&host, "two"), (change("two!"), vec![]));
    }

    #[test]
    fn a_caught_memory_error_passes() {
        let host = function(
            "local ok = pcall(function() return ('x'):rep(32 * 1024 * 1024) end)
             return line .. tostring(ok)",
        );
        for _ in 0..2 {
            assert_eq!(send(&host, "one"), (change("onefalse"), vec![]));
        }
    }

    #[test]
    fn a_slow_call_keeps_its_result() {
        let host = function("return line .. '!'");
        let mut timer = Reports(vec![SLOW_CALL + Duration::from_nanos(1)]);
        let (action, notes) = send_timed(&host, &mut timer, "one");
        assert_eq!(action, change("one!"));
        assert_eq!(
            one_error(&notes),
            (
                NoteKind::Slow,
                "script a: one call took more than 250 ms, so the script is off until the world connects again"
            )
        );
        assert_eq!(
            send_timed(&host, &mut timer, "two"),
            (HookAction::Pass, vec![])
        );
    }

    #[test]
    fn a_slow_call_that_fails_gives_both_notes() {
        let host = function("error('bad')");
        let mut timer = Reports(vec![SLOW_CALL + Duration::from_nanos(1)]);
        let (action, notes) = send_timed(&host, &mut timer, "one");
        assert_eq!(action, HookAction::Gag);
        let kinds: Vec<NoteKind> = notes
            .iter()
            .map(|note| match note {
                Note::Error { kind, .. } => *kind,
                Note::Log { .. } => panic!("a log note"),
            })
            .collect();
        assert_eq!(kinds, [NoteKind::Error, NoteKind::Slow]);
    }

    #[test]
    fn a_call_of_exactly_250_ms_is_not_slow() {
        let host = function("return line .. '!'");
        let mut timer = Reports(vec![SLOW_CALL, SLOW_CALL]);
        for line in ["one", "two"] {
            let sent = send_timed(&host, &mut timer, line);
            assert_eq!(sent, (change(&format!("{line}!")), vec![]));
        }
    }

    #[test]
    fn a_script_that_is_off_runs_no_function() {
        let host = host(&[
            (
                "a",
                "mu.on_input(function(line) mu.log.warn('ran') if line == 'loop' then while true do end end end)",
            ),
            ("b", "mu.on_input(function(line) return line .. '!' end)"),
        ]);
        assert_eq!(send(&host, "loop").0, HookAction::Gag);
        assert_eq!(send(&host, "x"), (change("x!"), vec![]));
        host.on_connect();
        let (action, notes) = send(&host, "x");
        assert_eq!(action, change("x!"));
        assert_eq!(notes.len(), 1);
    }

    fn log(script: &str, level: LogLevel, text: &str) -> Note {
        Note::Log {
            script: script.to_owned(),
            level,
            text: text.to_owned(),
        }
    }

    #[test]
    fn each_log_level_gives_its_note() {
        let host =
            function("mu.log.debug('d') mu.log.info('i') mu.log.warn('w') mu.log.error('e')");
        let notes = vec![
            log("a", LogLevel::Debug, "d"),
            log("a", LogLevel::Info, "i"),
            log("a", LogLevel::Warn, "w"),
            log("a", LogLevel::Error, "e"),
        ];
        assert_eq!(send(&host, "hi"), (HookAction::Pass, notes));
    }

    #[test]
    fn print_gives_an_info_note() {
        let host = function("print('seen', 7, nil, true)");
        let notes = vec![log("a", LogLevel::Info, "seen\t7\tnil\ttrue")];
        assert_eq!(send(&host, "hi"), (HookAction::Pass, notes));
    }

    #[test]
    fn a_long_log_text_is_cut() {
        // Each character takes 2 bytes.
        let host = function("mu.log.warn(('\u{e9}'):rep(2000))");
        let notes = vec![log("a", LogLevel::Warn, &"\u{e9}".repeat(LOG_TEXT_MAX))];
        assert_eq!(send(&host, "hi"), (HookAction::Pass, notes));
    }

    #[test]
    fn a_log_call_does_not_change_the_line() {
        let host = function("mu.log.error('seen') return line .. '!'");
        let (action, notes) = send(&host, "hi");
        assert_eq!(action, change("hi!"));
        assert_eq!(notes, [log("a", LogLevel::Error, "seen")]);
    }

    #[test]
    fn a_log_call_at_a_load_gives_a_note() {
        let (_, notes) = LuaHost::load(&world(&[("a", "print('loaded')")]), &no_id());
        assert_eq!(notes, [log("a", LogLevel::Info, "loaded")]);
    }

    /// The modules of the tests of `require`.
    const TEST_MODULES: &[Module] = &[
        (
            "@mu/leak",
            "leaked = 1 return type(mu) .. ' ' .. type(require)",
        ),
        ("@mu/loop", "while true do end"),
        ("@mu/bad", "error('broken')"),
        ("@mu/none", "for i = 1, 600000 do end"),
    ];

    /// The host of `scripts` with the modules `modules`, and its load notes.
    fn host_with(modules: &'static [Module], scripts: &[(&str, &str)]) -> (LuaHost, Vec<Note>) {
        LuaHost::load_with(&world(scripts), &no_id(), modules, Instant::now)
    }

    /// The host of the one script `a`, whose input function has the body `body`, with the
    /// modules `modules`.
    fn function_with(modules: &'static [Module], body: &str) -> LuaHost {
        let text = format!("mu.on_input(function(line, origin) {body} end)");
        let (host, notes) = host_with(modules, &[("a", &text)]);
        assert_eq!(notes, []);
        host
    }

    /// The text of the one script error of `notes`.
    fn held_of(notes: &[Note]) -> &str {
        let (kind, text) = one_error(notes);
        assert_eq!(kind, NoteKind::Error);
        text
    }

    #[test]
    fn the_names_of_a_module() {
        let host = function_with(
            TEST_MODULES,
            "return require('@mu/leak') .. ' ' .. tostring(leaked)",
        );
        assert_eq!(send(&host, "x"), (change("nil nil nil"), vec![]));
    }

    #[test]
    fn the_steps_of_a_module_count_against_the_load() {
        let (_, notes) = host_with(TEST_MODULES, &[("a", "require('@mu/loop')")]);
        let (kind, text) = one_error(&notes);
        assert_eq!(kind, NoteKind::Load);
        assert!(text.starts_with("scripts/global/a.lua:"), "{text}");
        assert!(text.contains("the step limit"), "{text}");
    }

    #[test]
    fn the_steps_of_a_module_count_against_a_call() {
        let (host, notes) = host_with(
            TEST_MODULES,
            &[
                ("a", "mu.on_input(function() require('@mu/loop') end)"),
                ("b", "mu.on_input(function(line) return line .. '!' end)"),
            ],
        );
        assert_eq!(notes, []);
        let (action, notes) = send(&host, "one");
        let text = limit_of(&notes);
        assert_eq!(action, HookAction::Gag);
        assert!(
            text.starts_with("script a:") && text.contains("the step limit"),
            "{text}"
        );
        assert_eq!(send(&host, "two"), (change("two!"), vec![]));
    }

    #[test]
    fn an_error_in_a_module() {
        let host = function_with(TEST_MODULES, "require('@mu/bad')");
        for line in ["x", "y"] {
            let (action, notes) = send(&host, line);
            let text = held_of(&notes);
            assert_eq!(action, HookAction::Gag);
            assert!(
                text.starts_with("script a:") && text.contains("broken"),
                "{text}"
            );
        }
    }

    #[test]
    fn a_module_that_returns_nothing_runs_once() {
        let host = function_with(
            TEST_MODULES,
            "require('@mu/none') require('@mu/none') return tostring(require('@mu/none'))",
        );
        assert_eq!(send(&host, "x"), (change("nil"), vec![]));
    }

    #[test]
    fn each_built_in_module_has_a_name_of_mu_and_loads() {
        for (at, (name, _)) in BUILT_IN_MODULES.iter().enumerate() {
            assert!(name.starts_with("@mu/"), "{name}");
            assert!(
                BUILT_IN_MODULES[..at]
                    .iter()
                    .all(|(other, _)| other != name),
                "{name}"
            );
            let body = format!("return type(require('{name}'))");
            let host = function_with(BUILT_IN_MODULES, &body);
            assert_eq!(send(&host, "x"), (change("table"), vec![]), "{name}");
        }
    }

    /// A module `@mu/count` that runs a loop of `turns` steps, and a script `a` that runs a
    /// loop of `turns` steps, then requires `@mu/count`, and then adds `!` to the line.
    macro_rules! counted {
        ($turns:literal) => {{
            const MODULES: &[Module] = &[(
                "@mu/count",
                concat!("for i = 1, ", $turns, " do end return {}"),
            )];
            function_with(
                MODULES,
                concat!(
                    "for i = 1, ",
                    $turns,
                    " do end require('@mu/count') return line .. '!'"
                ),
            )
        }};
    }

    #[test]
    fn the_steps_of_a_module_and_of_its_call_add_up() {
        let host = counted!(600_000);
        let (action, notes) = send(&host, "x");
        let text = limit_of(&notes);
        assert_eq!(action, HookAction::Gag);
        assert!(
            text.starts_with("script a:") && text.contains("the step limit"),
            "{text}"
        );
    }

    #[test]
    fn the_steps_of_a_module_and_of_its_call_under_the_limit() {
        let host = counted!(300_000);
        assert_eq!(send(&host, "x"), (change("x!"), vec![]));
    }

    #[test]
    fn each_built_in_type_loads_its_scripts() {
        for built_in in crate::world::BUILT_IN_TYPES {
            let scripts = built_in
                .scripts
                .iter()
                .map(|(name, text)| Script {
                    name: (*name).to_owned(),
                    origin: LayerOrigin::BuiltIn(built_in.name.to_owned()),
                    text: text.as_bytes().to_vec(),
                })
                .collect();
            let world = ResolvedWorld {
                scripts,
                ..ResolvedWorld::new("alpha/aria".parse().unwrap())
            };
            let (host, notes) = LuaHost::load(&world, &no_id());
            assert_eq!(notes, [], "{}", built_in.name);
            assert_eq!(
                host.scripts.len(),
                built_in.scripts.len(),
                "{}",
                built_in.name
            );
        }
    }
}
