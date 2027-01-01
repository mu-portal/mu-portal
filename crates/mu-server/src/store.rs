//! The configuration store: the one owner of the files of the configuration directory. It
//! resolves the worlds at the start, checks each client layer, resolves the configuration of
//! one client, and reads the directory again at a reload.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use mu_config::layout::{
    BUILT_IN, BlockName, BuiltIn, Change, DEFAULT_LAYOUT, Layout, LayoutFile, Leftover, LostSize,
};
use mu_config::theme::{THEME_TABLE, Theme, ThemeTable};
use mu_config::{
    Choice, ClientLayer, Echo, EditorCounts, EditorTarget, FIELD_PATHS, Field, KeyContext,
    KeyError, KeyTables, KeyValue, Kind, LABEL_DEFAULT, LayoutName, NameError, Os, STORE,
    SaveTarget, SeenRules, Segment, SurfaceName, TimeDividers, WORLD_LAYOUTS_TABLE, Ways, WorldKey,
    WorldName, check_fields, check_keys, drop_shadowed, filter, key_tables, keyed_path, layout_for,
    no_way_out, save_target,
};
use mu_core::rules::Rules;
use mu_core::world::{
    CLIENTS_DIR, Changes, ConfigError, DirSnapshot, Hidden, SCRIPTS_DIR, Script, SnapEntry,
    WorldLoad, merge_layers, parse_toml, resolve_with_global,
};
use mu_core::{
    Hook, IdCell, LuaHost, Note, Portal, PortalError, Quote, ResolvedWorld, Retired, Ulid,
    WorldSetup, WorldState,
};
use sha2::{Digest as _, Sha256};
use tokio::sync::{Mutex, watch};

pub(crate) use device::named_notice;
use device::{has_ids, is_surface_place, of_settings, surfaces_dir_of, write_settings};

use crate::devices::id::DeviceId;
use crate::host::WorldRecipe;
use crate::migrate::{self, Outcome, Step, old_form_text, old_forms};
use crate::write;

mod device;
mod edit;
mod rename;
mod worlds;

pub use device::{FieldSaved, NamesOf, SettingsId, SettingsOf, settings_path};
pub use rename::WorldRenamed;
pub use worlds::{AddChange, AddWorld, RemoveChange, WorldAdded, WorldRemoved};

/// The check of `server.toml` that the start of `mu-cli` also runs. It takes the entry of the
/// file in the snapshot, or none when the directory holds no such file, and gives the text of
/// the error.
pub type ServerCheck = Box<dyn Fn(Option<&SnapEntry>) -> Result<(), String> + Send + Sync>;

/// Writes one notice of the store where the server reports its warnings.
pub type NoticeSink = Box<dyn Fn(&Notice) + Send + Sync>;

/// One bad file or place: its path, relative to the configuration directory when it is under
/// it, and the whole text of the notice. Neither holds a control character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// The path of the file.
    pub path: String,
    /// The text of the notice.
    pub text: String,
}

impl Notice {
    /// A notice of `path` with `reason`, each control character written as U+FFFD.
    fn new(path: &str, reason: &str) -> Self {
        Self::whole(path, &format!("{path}: {reason}"))
    }

    /// The notice of a request that names the device `name`, which no device has.
    pub(crate) fn no_device(name: &str) -> Self {
        Self::new(
            DEVICES_DIR,
            &format!("no device has the name {name}, so no settings of a device apply"),
        )
    }

    /// A notice of `path` with the whole text `text`.
    fn whole(path: &str, text: &str) -> Self {
        Self {
            path: filter(path, &STORE),
            text: filter(text, &STORE),
        }
    }
}

impl fmt::Display for Notice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// What the store knows of one path under `clients/`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum State {
    /// A good layer, its keys under their canonical names.
    Good(Box<ClientLayer>),
    /// A good layout file.
    Layout(Layout),
    /// A bad entry, with its notice.
    Bad(Notice),
}

/// The text of an entry that is not a regular file.
const NOT_REGULAR: &str = "not a regular file, so the server does not read it";

/// The client part of the store: each entry under `clients/` and what it holds, and the notice
/// of each bad world file of the last reload, with the store hash of them all. It also holds the
/// steps of the layouts, which the hash does not count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientPart {
    /// The steps that the store keeps of each layout name.
    layout_steps: LayoutSteps,
    store_hash: String,
    entries: BTreeMap<String, SnapEntry>,
    states: BTreeMap<String, State>,
    world_notices: Vec<Notice>,
}

/// One write of a layout file by the server, which the store keeps in memory: a save, an edit, or a
/// rename of a world, which renames no block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutStep {
    /// The name of the layout that the write started from.
    pub started_from: String,
    /// The version of the file before the write. None for a new file.
    pub before: Option<FileVersion>,
    /// The version of the file after the write.
    pub after: FileVersion,
    /// The names of blocks that the write changed, old and new, in their order.
    pub renames: Vec<(BlockName, BlockName)>,
}

/// The steps of each layout name, the oldest first.
type LayoutSteps = BTreeMap<String, Vec<LayoutStep>>;

/// The most steps of one layout that the store keeps.
const STEPS_MAX: usize = 32;

/// The most renames of one save.
pub const RENAMES_MAX: usize = 64;

/// Keeps `step` of the layout `name`, and drops the oldest one past [`STEPS_MAX`].
fn keep_step(steps: &Mutexed, name: &str, step: LayoutStep) {
    let mut steps = steps.lock().unwrap_or_else(PoisonError::into_inner);
    let kept = steps.entry(name.to_owned()).or_default();
    kept.push(step);
    if kept.len() > STEPS_MAX {
        kept.remove(0);
    }
}

type Mutexed = std::sync::Mutex<LayoutSteps>;

/// What a save says about the change that it saves.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveFrom {
    /// The name of the layout that the player changed. Empty for the name of the save.
    pub started_from: String,
    /// The names that the change renamed, old and new, in their order.
    pub renames: Vec<(BlockName, BlockName)>,
}

/// The configuration of one client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientConfig {
    /// The store hash of the client part that it comes from.
    pub store_hash: String,
    /// The revision of the layers of the client.
    pub revision: String,
    /// How the client shows the echo line of a send.
    pub echo: Echo,
    /// Whether text of a game can blink.
    pub game_blink: bool,
    /// Each key, by its canonical name, and the entry that it runs with its argument, or `none`.
    pub bindings: Vec<(String, String)>,
    /// Each key of the modal context, by its canonical name, and the entry that it runs with its
    /// argument, or `none`.
    pub modal_bindings: Vec<(String, String)>,
    /// Each key of the completion context, by its canonical name, and the entry that it runs
    /// with its argument, or `none`.
    pub completion_bindings: Vec<(String, String)>,
    /// Each key of the arrange context, by its canonical name, and the entry that it runs with
    /// its argument, or `none`.
    pub arrange_bindings: Vec<(String, String)>,
    /// Each key of the confirm context, by its canonical name, and the entry that it runs, or
    /// `none`.
    pub confirm_bindings: Vec<(String, String)>,
    /// Each key of `[keys]`, by its canonical name, that a later layer replaced because the two
    /// clash.
    pub shadowed_keys: Vec<String>,
    /// The name of the layout of the screen.
    pub layout_name: String,
    /// The plan of that layout.
    pub layout: LayoutFile,
    /// The version of the file of that layout. None for a built-in layout.
    pub layout_version: Option<FileVersion>,
    /// The steps of that layout that the store keeps, the oldest first.
    pub layout_steps: Vec<LayoutStep>,
    /// The layout of a world or of a game, for each entry of `[world-layouts]` with a good
    /// layout.
    pub world_layouts: Vec<NamedLayout>,
    /// The label of a world tab.
    pub tab_label: String,
    /// The names of the segments of the statusline from the left edge.
    pub statusline_left: Vec<String>,
    /// The names of the segments of the statusline to the right edge.
    pub statusline_right: Vec<String>,
    /// When a line on the screen of the client counts as seen.
    pub seen: SeenRules,
    /// The ways in which the client notifies about a line.
    pub notify: Ways,
    /// Which kinds of time divider the client shows.
    pub time_dividers: TimeDividers,
    /// The readout that each editor shows about its text.
    pub editor_counts: EditorCounts,
    /// The words of a bound editor, and the draft mark.
    pub editor_target: EditorTarget,
    /// The theme, as [`Theme::to_reply`] writes it.
    pub theme: BTreeMap<String, String>,
    /// The path of each field, such as `echo` or `keys.alt+n`, and the layer that set it, or
    /// `default`.
    pub sources: BTreeMap<String, String>,
    /// One notice for each bad layer that applies to the client, and for each bad entry at the
    /// path of a layer directory.
    pub notices: Vec<Notice>,
}

/// The layouts that the layers of one client choose.
struct Chosen {
    /// The name of the layout of the screen.
    name: String,
    /// Its plan, quiet streams and tables.
    plan: LayoutFile,
    /// The version of its file. None for a built-in layout.
    version: Option<FileVersion>,
    /// The layout of each world entry with a good layout.
    worlds: Vec<NamedLayout>,
    /// Each layout name that the layers give, good or not.
    files: Vec<String>,
}

/// One layout with what names it: the key of a `[world-layouts]` entry, or nothing for a row of
/// the list of every layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedLayout {
    /// The key of the entry: a world name or the name of a game. None in a list of layouts.
    pub key: Option<String>,
    /// The name of the layout.
    pub name: String,
    /// The plan, the quiet streams and the tables of the layout.
    pub plan: LayoutFile,
    /// The version of the layout file. None for a built-in layout, which has no file.
    pub version: Option<FileVersion>,
    /// The steps of this layout that the store keeps, the oldest first.
    pub steps: Vec<LayoutStep>,
}

impl NamedLayout {
    /// Whether mu ships the layout.
    #[must_use]
    pub const fn built_in(&self) -> bool {
        self.version.is_none()
    }
}

/// The version of a layout file, or of the settings of a device or of a surface, which comes from its
/// bytes alone. Two files with the same bytes have the same version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileVersion(String);

impl FileVersion {
    /// The version of a file that holds `bytes`.
    fn of(bytes: &[u8]) -> Self {
        Self(digest(bytes))
    }

    /// The version that a client names, or none for an empty text.
    #[must_use]
    pub fn named(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Self(text.to_owned()))
    }

    /// The version as the API gives it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The content of one entry of the input of a hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Content<'a> {
    /// The bytes of a file that the server read.
    Read(&'a [u8]),
    /// The kind of the error of an entry that the server cannot read.
    Unreadable(&'a str),
}

impl<'a> Content<'a> {
    fn of(entry: &'a SnapEntry) -> Self {
        match entry {
            SnapEntry::File(bytes) => Self::Read(bytes),
            SnapEntry::NotRegular => Self::Unreadable(NOT_REGULAR),
            SnapEntry::Error { kind, .. } => Self::Unreadable(kind),
        }
    }
}

/// The framed input of a hash of `entries`: for each entry, the length of the path as 8 bytes
/// big-endian and the path, then the tag 0 and the length and the bytes of a file, or the tag 1
/// and the length and the text of the kind of its error. No two lists give the same input.
#[must_use]
pub fn framed<'a>(entries: impl IntoIterator<Item = (&'a str, Content<'a>)>) -> Vec<u8> {
    fn frame(input: &mut Vec<u8>, bytes: &[u8]) {
        input.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
        input.extend_from_slice(bytes);
    }
    let mut input = Vec::new();
    for (path, content) in entries {
        frame(&mut input, path.as_bytes());
        match content {
            Content::Read(bytes) => {
                input.push(0);
                frame(&mut input, bytes);
            }
            Content::Unreadable(kind) => {
                input.push(1);
                frame(&mut input, kind.as_bytes());
            }
        }
    }
    input
}

/// The first 16 hex digits of the SHA-256 hash of `input`.
fn digest(input: &[u8]) -> String {
    Sha256::digest(input)[..8]
        .iter()
        .fold(String::with_capacity(16), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// The layer that applies to every client.
const GLOBAL: &str = "clients/global.toml";

/// A directory of layer files under `clients/`: its path, the name of a layer in it as the
/// notice writes it, and the check of that name.
struct Place {
    dir: &'static str,
    shown: &'static str,
    check: fn(&str) -> Result<(), String>,
}

/// The reason of a file of a device layer whose name is no id.
const NOT_AN_ID: &str = "the name is not the id of a device, so the server does not use the file";

/// The reason of a file of a surface layer whose two names are no ids.
const NOT_TWO_IDS: &str = "the names are not the id of a device and the id of a surface, so the server does not use the file";

/// Whether `parsed` is good, or the text of its error.
fn named<T>(parsed: Result<T, NameError>) -> Result<(), String> {
    parsed.map(drop).map_err(|error| error.to_string())
}

/// The directories of the kind, the OS and the device layers, in the order of the merge.
const PLACES: [Place; 3] = [
    Place {
        dir: "clients/kinds",
        shown: "<kind>",
        check: |name| named(Kind::parse(name)),
    },
    Place {
        dir: "clients/os",
        shown: "<os>",
        check: |name| named(Os::parse(name)),
    },
    Place {
        dir: DEVICES_DIR,
        shown: "<id>",
        check: |name| match DeviceId::parse(name) {
            Some(_) => Ok(()),
            None => Err(NOT_AN_ID.to_owned()),
        },
    },
];

/// The directory of the layout files.
pub const LAYOUTS_DIR: &str = "clients/layouts";
/// The directory of the device layers.
pub const DEVICES_DIR: &str = "clients/devices";
/// The directory of the surface layers. It holds one directory for each device.
pub const SURFACES_DIR: &str = "clients/surfaces";

/// The path of the layout file of `name`.
#[must_use]
pub fn layout_path(name: &str) -> String {
    path_in(LAYOUTS_DIR, name)
}

/// The path of the TOML file `name` right under the directory `dir`. [`name_in`] reads it back.
fn path_in(dir: &str, name: &str) -> String {
    format!("{dir}/{name}.toml")
}

/// The name of the layout file at `path`, or none for a path that is not in the directory of
/// the layout files.
fn layout_file(path: &str) -> Option<&str> {
    name_in(path, LAYOUTS_DIR)
}

/// The choice that `key` names: the entry of a world name or of a game, or the field `layout`
/// for no key.
fn choice_of(key: Option<&str>) -> Result<Choice, WriteError> {
    match key {
        Some(key) => key
            .parse::<WorldKey>()
            .map(Choice::Entry)
            .map_err(|error| refused(&error)),
        None => Ok(Choice::Default),
    }
}

/// The name of the file at `path`, if it is a TOML file right under the directory `dir`.
fn name_in<'a>(path: &'a str, dir: &str) -> Option<&'a str> {
    path.strip_prefix(dir)?
        .strip_prefix('/')?
        .strip_suffix(".toml")
        .filter(|name| !name.contains('/'))
}

/// What the layout file `name` at `path` holds.
fn layout_state(path: &str, name: &str, entry: &SnapEntry) -> Result<Layout, Notice> {
    let bad = |reason: &str| Notice::new(path, reason);
    LayoutName::new(name).map_err(|error| bad(&error.to_string()))?;
    let text = entry.text().map_err(|reason| bad(&reason))?;
    let file: LayoutFile = parse_toml(&path, text, Hidden::All)
        .map_err(|error| Notice::whole(path, &error.to_string()))?;
    Layout::from_file(&file).map_err(|error| bad(&error.to_string()))
}

/// The directories on the path of each layer of a client. The settings of the surfaces of one device
/// have one more, as [`surfaces_dir_of`] says.
fn layer_dirs<'a>() -> impl Iterator<Item = &'a str> {
    let places = PLACES.iter().map(|place| place.dir);
    std::iter::once(CLIENTS_DIR)
        .chain(places)
        .chain([SURFACES_DIR])
}

/// The text of a path under `clients/` that is not a layer file.
fn not_a_layer() -> String {
    let places: Vec<String> = PLACES
        .iter()
        .map(|place| path_in(place.dir, place.shown))
        .chain([format!("{SURFACES_DIR}/<id>/<id of the surface>.toml")])
        .collect();
    format!(
        "not a layer file: the layer files are {GLOBAL}, {}. A layout file is {LAYOUTS_DIR}/<name>.toml",
        mu_config::listed(&places)
    )
}

/// Whether `path` is a layer file, or the reason that it is not.
fn layer_rule(path: &str) -> Result<(), String> {
    if path == GLOBAL {
        return Ok(());
    }
    for place in &PLACES {
        if let Some(name) = name_in(path, place.dir) {
            return (place.check)(name);
        }
    }
    if is_surface_place(path) {
        return if has_ids(path) {
            Ok(())
        } else {
            Err(NOT_TWO_IDS.to_owned())
        };
    }
    Err(not_a_layer())
}

/// The note of the steps of `steps` that find an old form in the file at `path` of `snapshot`,
/// or none.
fn old_form_note(steps: &[Step], snapshot: &DirSnapshot, path: &str) -> Option<String> {
    let SnapEntry::File(bytes) = snapshot.get(path)? else {
        return None;
    };
    old_form_text_of(steps, path, std::str::from_utf8(bytes).ok()?)
}

/// The note of the steps of `steps` that find an old form in `text`, the text of the file at
/// `path`, or none.
fn old_form_text_of(steps: &[Step], path: &str, text: &str) -> Option<String> {
    let names = old_forms(steps, path, text);
    (!names.is_empty()).then(|| old_form_text(&names))
}

/// One notice for each error of the world files of `snapshot`, with the note of each old form.
fn world_notices(steps: &[Step], snapshot: &DirSnapshot) -> Vec<Notice> {
    let notices = WorldLoad::of(snapshot)
        .errors()
        .iter()
        .map(|error| Notice::whole(error.path(), &error.to_string()))
        .collect();
    noted(steps, snapshot, notices)
}

/// Each notice that a reload of `snapshot` gives, with no write and no server: the world files,
/// `server.toml` through `server_check`, then the entries under `clients/`. Each notice of a file
/// in an old form names the steps of `steps` that find it.
#[must_use]
pub fn load_notices(
    snapshot: &DirSnapshot,
    steps: &[Step],
    server_check: migrate::ServerFileCheck<'_>,
) -> Vec<Notice> {
    let mut notices = world_notices(steps, snapshot);
    if let Err(error) = server_check(snapshot.server_file()) {
        notices.push(Notice::whole(mu_core::world::SERVER_FILE, &error));
    }
    notices.extend(ClientPart::new(snapshot).with_old_forms(steps).notices());
    notices
}

/// `notices` with the note of [`old_form_note`] at the end of each one whose file has an old
/// form.
fn noted(steps: &[Step], snapshot: &DirSnapshot, notices: Vec<Notice>) -> Vec<Notice> {
    notices
        .into_iter()
        .map(|notice| with_note(steps, snapshot, notice))
        .collect()
}

/// `notice` with the note of [`old_form_note`] at its end, if its file has an old form.
fn with_note(steps: &[Step], snapshot: &DirSnapshot, notice: Notice) -> Notice {
    match old_form_note(steps, snapshot, &notice.path) {
        Some(note) => Notice::whole(&notice.path, &format!("{}; {note}", notice.text)),
        None => notice,
    }
}

/// The reason that the entry at `path` under `clients/` does not load, or none for a good layer
/// or layout file.
pub(crate) fn client_error(path: &str, entry: &SnapEntry) -> Option<String> {
    match state(path, entry) {
        State::Bad(notice) => Some(notice.text),
        State::Good(_) | State::Layout(_) => None,
    }
}

/// Whether `path` is the path of a layout file.
pub(crate) fn is_layout_path(path: &str) -> bool {
    layout_file(path).is_some()
}

/// Whether `path` is the path of a client layer.
pub(crate) fn is_layer_path(path: &str) -> bool {
    layer_rule(path).is_ok()
}

/// What the entry at `path` under `clients/` holds.
fn state(path: &str, entry: &SnapEntry) -> State {
    if let Some(name) = layout_file(path) {
        return layout_state(path, name, entry).map_or_else(State::Bad, State::Layout);
    }
    if let SnapEntry::File(_) = entry
        && let Err(reason) = layer_rule(path)
    {
        return State::Bad(Notice::new(path, &reason));
    }
    layer_state(path, entry)
}

/// The state of the text of a client layer, with `path` as its name in a notice.
fn layer_state(path: &str, entry: &SnapEntry) -> State {
    let bad = |reason: &str| State::Bad(Notice::new(path, reason));
    let text = match entry.text() {
        Ok(text) => text,
        Err(reason) => return bad(&reason),
    };
    let mut layer: ClientLayer = match parse_toml(&path, text, Hidden::All) {
        Ok(layer) => layer,
        Err(error) => return State::Bad(Notice::whole(path, &error.to_string())),
    };
    if let Some(keys) = &layer.keys {
        match canonical_keys(keys) {
            Ok(keys) => layer.keys = Some(keys),
            Err(reason) => return bad(&reason),
        }
    }
    if let Err((path, error)) = check_fields(&layer) {
        return bad(&format!("{path}: {error}"));
    }
    State::Good(Box::new(layer))
}

/// Drops each key of `[keys]` that clashes with a key of a later layer, with its source, and
/// gives the dropped keys. `places` gives the layer that set each path. Only `[keys]` holds key
/// sequences, so the other tables hold no clash.
fn drop_clashes(
    keys: &mut KeyTables,
    places: &BTreeMap<String, usize>,
    sources: &mut BTreeMap<String, String>,
) -> Vec<String> {
    let context = KeyContext::Panes;
    let place_of = |key: &str| places.get(&context.path(key)).copied().unwrap_or(0);
    let dropped = drop_shadowed(keys.of_mut(context), place_of);
    for key in &dropped {
        sources.remove(&context.path(key));
    }
    dropped
}

/// Puts the default keys in the place of each table of `keys` that [`no_way_out`] refuses, with a
/// notice. The notice names no file, because only the merge of the layers leaves no way out.
fn keep_ways_out(
    keys: &mut KeyTables,
    sources: &mut BTreeMap<String, String>,
    notices: &mut Vec<Notice>,
) {
    for context in KeyContext::ALL {
        let Some(reason) = no_way_out(context, keys.of(context)) else {
            continue;
        };
        notices.push(Notice::whole(CLIENTS_DIR, &reason));
        for key in keys.of(context).keys() {
            sources.remove(&context.path(key));
        }
        let defaults = std::mem::take(KeyTables::defaults().of_mut(context));
        let paths = defaults.keys().map(|key| context.path(key));
        sources.extend(paths.map(|path| (path, "default".to_owned())));
        *keys.of_mut(context) = defaults;
    }
}

/// The table `[keys]` of a layer with each key by its canonical name, or the text of the notice
/// of its first bad binding.
fn canonical_keys(keys: &BTreeMap<String, KeyValue>) -> Result<BTreeMap<String, KeyValue>, String> {
    let notice_of = |error: KeyError, context: KeyContext| {
        format!("{}: {}", context.path(&error.key), error.reason)
    };
    let tables = key_tables(keys).map_err(|error| notice_of(error, KeyContext::Panes))?;
    let mut canonical = KeyTables::default();
    for context in KeyContext::ALL {
        let table = tables.of(context);
        let bindings = check_keys(context, table).map_err(|error| notice_of(error, context))?;
        let names: BTreeMap<String, String> = bindings
            .iter()
            .zip(table.values())
            .map(|((name, _), value)| (name.to_string(), value.clone()))
            .collect();
        *canonical.of_mut(context) = names;
    }
    Ok(canonical.to_keys())
}

impl ClientPart {
    /// The client part of `snapshot`.
    #[must_use]
    pub fn new(snapshot: &DirSnapshot) -> Self {
        let entries: BTreeMap<String, SnapEntry> = snapshot
            .clients()
            .map(|(path, entry)| (path.to_owned(), entry.clone()))
            .collect();
        let states = entries
            .iter()
            .map(|(path, entry)| (path.clone(), state(path, entry)))
            .collect();
        let mut part = Self {
            store_hash: String::new(),
            entries,
            states,
            world_notices: Vec::new(),
            layout_steps: LayoutSteps::new(),
        };
        part.rehash();
        part
    }

    /// The same part whose notice of each bad file in an old form names the steps of `steps`
    /// that find it.
    fn with_old_forms(mut self, steps: &[Step]) -> Self {
        for (path, state) in &mut self.states {
            if let (State::Bad(notice), Some(SnapEntry::File(bytes))) =
                (&*state, self.entries.get(path))
                && let Some(note) = std::str::from_utf8(bytes)
                    .ok()
                    .and_then(|text| old_form_text_of(steps, path, text))
            {
                *state = State::Bad(Notice::whole(
                    &notice.path,
                    &format!("{}; {note}", notice.text),
                ));
            }
        }
        self
    }

    /// The same part with the steps of the layouts that the store keeps.
    fn with_layout_steps(mut self, steps: LayoutSteps) -> Self {
        self.layout_steps = steps;
        self
    }

    /// The steps of the layout `name`.
    fn steps_of(&self, name: &str) -> Vec<LayoutStep> {
        self.layout_steps.get(name).cloned().unwrap_or_default()
    }

    /// The same part with `notices` for the bad world files, which each client gets.
    fn with_world_notices(mut self, notices: Vec<Notice>) -> Self {
        self.world_notices = notices;
        self.rehash();
        self
    }

    /// The input of a hash that [`Self::world_notices`] give. No path of a world file is under
    /// `clients/`, so it takes the place of no client entry.
    fn noticed(&self) -> impl Iterator<Item = (&str, Content<'_>)> {
        self.world_notices
            .iter()
            .map(|notice| (notice.path.as_str(), Content::Read(notice.text.as_bytes())))
    }

    fn rehash(&mut self) {
        let entries = self
            .entries
            .iter()
            .map(|(path, entry)| (path.as_str(), Content::of(entry)));
        self.store_hash = digest(&framed(entries.chain(self.noticed())));
    }

    /// The hash of every entry under `clients/` and of every notice of a world file.
    #[must_use]
    pub fn store_hash(&self) -> &str {
        &self.store_hash
    }

    /// One notice for each bad entry under `clients/`.
    #[must_use]
    pub fn notices(&self) -> Vec<Notice> {
        self.states
            .values()
            .filter_map(|state| match state {
                State::Bad(notice) => Some(notice.clone()),
                State::Good(_) | State::Layout(_) => None,
            })
            .collect()
    }

    /// The content of the good layout `name`, and the version of its file. A layout that mu ships
    /// has no version.
    fn layout_named(&self, name: &str) -> Option<(LayoutFile, Option<FileVersion>)> {
        if let Some(built_in) = BuiltIn::named(name) {
            return Some((built_in.file(), None));
        }
        let path = layout_path(name);
        match (self.states.get(&path), self.entries.get(&path)) {
            (Some(State::Layout(layout)), Some(SnapEntry::File(bytes))) => {
                Some((layout.file(), Some(FileVersion::of(bytes))))
            }
            _ => None,
        }
    }

    /// Each built-in layout and each good layout file, in the order of the names, and the
    /// notice of each bad layout file.
    #[must_use]
    pub fn layouts(&self) -> (Vec<NamedLayout>, Vec<Notice>) {
        let mut names: BTreeSet<&str> = BUILT_IN.iter().map(|each| each.name).collect();
        let mut notices = Vec::new();
        for (path, state) in &self.states {
            let Some(name) = layout_file(path) else {
                continue;
            };
            match state {
                State::Layout(_) => {
                    names.insert(name);
                }
                State::Bad(notice) => notices.push(notice.clone()),
                State::Good(_) => {}
            }
        }
        let layouts = names
            .into_iter()
            .filter_map(|name| {
                let (plan, version) = self.layout_named(name)?;
                Some(NamedLayout {
                    steps: self.steps_of(name),
                    key: None,
                    name: name.to_owned(),
                    plan,
                    version,
                })
            })
            .collect();
        (layouts, notices)
    }

    /// The notice of the layout file `name`, if the file is bad.
    #[must_use]
    pub fn layout_notice(&self, name: &str) -> Option<Notice> {
        match self.states.get(&layout_path(name)) {
            Some(State::Bad(notice)) => Some(notice.clone()),
            _ => None,
        }
    }

    /// Whether the entry at `path` is a bad layer, with its notice.
    #[must_use]
    pub fn bad_at(&self, path: &str) -> Option<Notice> {
        match self.states.get(path) {
            Some(State::Bad(notice)) => Some(notice.clone()),
            _ => None,
        }
    }

    /// The layout of the screen and the layout of each world entry. A name of no good layout
    /// gives a notice, and the next choice applies.
    fn chosen(
        &self,
        layout: Option<String>,
        entries: BTreeMap<String, String>,
        sources: &mut BTreeMap<String, String>,
        notices: &mut Vec<Notice>,
    ) -> Chosen {
        let wanted = layout.unwrap_or_else(|| DEFAULT_LAYOUT.to_owned());
        let mut files = vec![wanted.clone()];
        let (name, plan, version) = if let Some((plan, version)) = self.layout_named(&wanted) {
            (wanted, plan, version)
        } else {
            let source = sources.insert("layout".to_owned(), "default".to_owned());
            notices.push(Notice::new(
                source.as_deref().unwrap_or(CLIENTS_DIR),
                &format!(
                    "layout: no good layout is named {wanted}, so the layout is {DEFAULT_LAYOUT}"
                ),
            ));
            let plan = self
                .layout_named(DEFAULT_LAYOUT)
                .map_or_else(Default::default, |(plan, _)| plan);
            (DEFAULT_LAYOUT.to_owned(), plan, None)
        };
        let mut worlds = Vec::new();
        for (key, entry) in entries {
            files.push(entry.clone());
            let path = keyed_path(WORLD_LAYOUTS_TABLE, &key);
            if let Some((plan, version)) = self.layout_named(&entry) {
                worlds.push(NamedLayout {
                    steps: self.steps_of(&entry),
                    key: Some(key),
                    name: entry,
                    plan,
                    version,
                });
            } else {
                let source = sources.remove(&path);
                notices.push(Notice::new(
                    source.as_deref().unwrap_or(CLIENTS_DIR),
                    &format!(
                        "{path}: no good layout is named {entry}, so the entry does not apply"
                    ),
                ));
            }
        }
        Chosen {
            name,
            plan,
            version,
            worlds,
            files,
        }
    }

    /// The configuration of a client of `kind` on `os`, with the settings of `of`. The settings of a
    /// surface come after the ones of its device.
    #[must_use]
    pub fn resolve(&self, kind: Kind, os: Os, of: Option<SettingsId>) -> ClientConfig {
        let (dirs, files) = layer_paths(kind, os, of);
        let mut notices = self.world_notices.clone();
        let mut good: Vec<(&str, &ClientLayer)> = Vec::new();
        for path in dirs.iter().chain(&files).map(String::as_str) {
            match self.states.get(path) {
                Some(State::Bad(notice)) => notices.push(notice.clone()),
                Some(State::Good(layer)) => good.push((path, layer)),
                Some(State::Layout(_)) | None => {}
            }
        }
        let (mut merged, places, mut sources) = merged_layers(&good, &mut notices);
        let chosen = self.chosen(
            merged.layout.take(),
            merged.world_layouts.take().unwrap_or_default(),
            &mut sources,
            &mut notices,
        );
        let layout_files: Vec<String> = chosen.files.iter().map(|name| layout_path(name)).collect();
        let revision = digest(&framed(
            dirs.iter()
                .chain(&files)
                .chain(&layout_files)
                .map(String::as_str)
                .collect::<BTreeSet<&str>>()
                .into_iter()
                .filter_map(|path| Some((path, Content::of(self.entries.get(path)?))))
                // The world notices count in the revision.
                .chain(self.noticed()),
        ));
        let theme = theme_of(
            &merged.theme.take().unwrap_or_default(),
            &mut sources,
            &mut notices,
        );
        // Each good layer passed `key_tables`, so the merge of their `[keys]` passes it too.
        let mut keys = key_tables(&merged.keys.take().unwrap_or_default()).unwrap_or_default();
        let shadowed_keys = drop_clashes(&mut keys, &places, &mut sources);
        keep_ways_out(&mut keys, &mut sources, &mut notices);
        let tabs = merged.tabs.unwrap_or_default();
        let statusline = merged.statusline.unwrap_or_default();
        let segments = |list: Option<Vec<String>>, default: &[Segment]| {
            list.unwrap_or_else(|| default.iter().map(|each| each.name().to_owned()).collect())
        };
        ClientConfig {
            store_hash: self.store_hash.clone(),
            revision,
            echo: merged.echo.unwrap_or_default(),
            game_blink: merged.game_blink.unwrap_or_default(),
            bindings: keys.panes.into_iter().collect(),
            modal_bindings: keys.modal.into_iter().collect(),
            completion_bindings: keys.completion.into_iter().collect(),
            arrange_bindings: keys.arrange.into_iter().collect(),
            confirm_bindings: keys.confirm.into_iter().collect(),
            shadowed_keys,
            layout_steps: self.steps_of(&chosen.name),
            layout_name: chosen.name,
            layout: chosen.plan,
            layout_version: chosen.version,
            world_layouts: chosen.worlds,
            tab_label: tabs.label.unwrap_or_else(|| LABEL_DEFAULT.to_owned()),
            statusline_left: segments(statusline.left, &Segment::LEFT_DEFAULT),
            statusline_right: segments(statusline.right, &Segment::RIGHT_DEFAULT),
            seen: merged.seen.unwrap_or_default().rules(),
            notify: merged.notify.unwrap_or_default().ways(),
            time_dividers: merged.time_dividers.unwrap_or_default().kinds(),
            // Each good layer passed `check_fields`, so the merged table is good too.
            editor_counts: merged
                .editor_counts
                .unwrap_or_default()
                .counts()
                .unwrap_or_default(),
            editor_target: merged
                .editor_target
                .unwrap_or_default()
                .target()
                .unwrap_or_default(),
            theme: theme.to_reply(),
            sources,
            notices,
        }
    }
}

/// The merge of the layers of `good` over the defaults, with the place of each field among the
/// layers, the defaults first, and with the file that set it.
fn merged_layers(
    good: &[(&str, &ClientLayer)],
    notices: &mut Vec<Notice>,
) -> (
    ClientLayer,
    BTreeMap<String, usize>,
    BTreeMap<String, String>,
) {
    let defaults = ClientLayer::defaults();
    let mut layers = vec![&defaults];
    layers.extend(good.iter().map(|(_, layer)| *layer));
    let paths = merge_paths(&layers);
    let (merged, places) = merge_layers(&layers, &paths).unwrap_or_else(|error| {
        notices.push(Notice::new(
            CLIENTS_DIR,
            &format!("the merge of the layers failed, so the defaults apply: {error}"),
        ));
        (defaults.clone(), BTreeMap::new())
    });
    let sources = places
        .iter()
        .map(|(path, place)| {
            let source = place
                .checked_sub(1)
                .and_then(|place| good.get(place))
                .map_or("default", |(path, _)| path);
            (path.clone(), source.to_owned())
        })
        .collect();
    (merged, places, sources)
}

/// The directories and the files of the layers of a client of `kind` on `os` with the settings of
/// `of`, in the order of the merge.
fn layer_paths(kind: Kind, os: Os, of: Option<SettingsId>) -> (Vec<String>, Vec<String>) {
    let device = of.map(|of| of.device().to_string());
    let names = [Some(kind.name()), Some(os.name()), device.as_deref()];
    let surface = of.filter(|of| matches!(of, SettingsId::Surface(_)));
    let dirs = layer_dirs().map(str::to_owned);
    let dirs = dirs.chain(surface.map(|of| surfaces_dir_of(of.device())));
    let places = PLACES.iter().zip(names);
    let files = std::iter::once(GLOBAL.to_owned())
        .chain(places.filter_map(|(place, name)| Some(path_in(place.dir, name?))))
        .chain(surface.map(settings_path));
    (dirs.collect(), files.collect())
}

/// The theme of `table`. A bad table gives the built-in theme and a notice, and each of its fields
/// then has the source `default`.
fn theme_of(
    table: &ThemeTable,
    sources: &mut BTreeMap<String, String>,
    notices: &mut Vec<Notice>,
) -> Theme {
    Theme::from_table(table).unwrap_or_else(|(path, error)| {
        notices.push(Notice::new(
            CLIENTS_DIR,
            &format!("{path}: {error}, so the built-in theme applies"),
        ));
        let prefix = format!("{THEME_TABLE}.");
        for (_, source) in sources
            .iter_mut()
            .filter(|(path, _)| path.starts_with(&prefix))
        {
            "default".clone_into(source);
        }
        Theme::builtin()
    })
}

/// The path of each field that a merge of `layers` gives a source: the paths of
/// [`FIELD_PATHS`], and each binding, entry of `[world-layouts]` and field of `[theme]` that a
/// layer sets.
fn merge_paths(layers: &[&ClientLayer]) -> Vec<String> {
    let mut paths: Vec<String> = FIELD_PATHS.iter().map(|path| (*path).to_owned()).collect();
    let keyed = |table: &str, keys: BTreeSet<&String>| {
        keys.into_iter()
            .map(|key| keyed_path(table, key))
            .collect::<Vec<_>>()
    };
    let tables: Vec<KeyTables> = layers
        .iter()
        .filter_map(|layer| layer.keys.as_ref())
        .filter_map(|keys| key_tables(keys).ok())
        .collect();
    for context in KeyContext::ALL {
        paths.extend(keyed(
            &context.table(),
            tables
                .iter()
                .flat_map(|table| table.of(context).keys())
                .collect(),
        ));
    }
    paths.extend(keyed(
        WORLD_LAYOUTS_TABLE,
        layers
            .iter()
            .filter_map(|layer| layer.world_layouts.as_ref())
            .flat_map(BTreeMap::keys)
            .collect(),
    ));
    let theme: BTreeSet<String> = layers
        .iter()
        .filter_map(|layer| layer.theme.as_ref())
        .flat_map(|theme| {
            theme.iter().flat_map(|(part, fields)| {
                fields
                    .keys()
                    .map(move |field| format!("{THEME_TABLE}.{part}.{field}"))
            })
        })
        .collect();
    paths.extend(theme);
    paths
}

/// What [`Store::open`] gives.
pub struct Opened {
    /// The store.
    pub store: Store,
    /// The resolved worlds.
    pub worlds: Vec<ResolvedWorld>,
    /// The line rules of `global.toml` alone, which a fake world takes.
    pub global_rules: Rules,
    /// The scripts of `scripts/global` alone, which a fake world takes.
    pub global_scripts: Vec<Script>,
    /// The table `quote` of `global.toml` alone, which a fake world takes.
    pub global_quote: Quote,
    /// One notice for each bad entry under `clients/`.
    pub notices: Vec<Notice>,
}

/// What a reload gives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reloaded {
    /// One notice for each bad file.
    pub notices: Vec<Notice>,
    /// The path `server.toml`, if the file differs from the snapshot of the start. The change
    /// applies at the next start.
    pub restart: Vec<String>,
    /// Each world that the reload changed in the engine, in the order of the names.
    pub worlds: Vec<(WorldName, WorldChange)>,
    /// The id of each world of `worlds`, by the name of the world. A world that the journal
    /// does not know has none. The reload reads each id while it holds the lock of the store.
    pub ids: BTreeMap<WorldName, Ulid>,
    /// One notice for each change of a world that the engine could not make: a refused connect
    /// or a failed retire.
    pub failures: Vec<Notice>,
    /// Whether the reload read the directory. If not, the store serves what it served before.
    pub read: bool,
}

impl Reloaded {
    /// A reload that read no snapshot.
    fn failed(notice: Notice) -> Self {
        Self {
            notices: vec![notice],
            restart: Vec::new(),
            worlds: Vec::new(),
            ids: BTreeMap::new(),
            failures: Vec::new(),
            read: false,
        }
    }

    /// Adds the change `change` of `world`, which has the id `id`.
    fn push(&mut self, world: WorldName, id: Option<Ulid>, change: WorldChange) {
        self.ids.extend(id.map(|id| (world.clone(), id)));
        self.worlds.push((world, change));
    }
}

/// What a reload did with a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldChange {
    /// The world is new.
    Added,
    /// The values of the world changed. A setting waits for the next connect only when the
    /// world has a connection or a connect now.
    Changed(Changes),
    /// The world left the list.
    Removed,
    /// The world is connected, so it leaves the list when it disconnects.
    RemovedAfterDisconnect,
    /// The changed scripts of the world run from its next line on.
    ScriptsApplied,
    /// The world has this name from a rename.
    Renamed,
}

/// The longest wait of a reload for the answer of one session.
const ANSWER_LIMIT: Duration = Duration::from_secs(1);

/// `changes`, which the engine has, with no waiting setting when the session of `world` took each
/// of them. A session that gives no answer in [`ANSWER_LIMIT`], such as one that waits for a write
/// to a slow game, counts as one with settings that wait.
async fn waiting(changes: Changes, portal: &Portal, world: &WorldName) -> Changes {
    let none = Changes::default().waits;
    if changes.waits == none {
        return changes;
    }
    let wait = tokio::time::timeout(ANSWER_LIMIT, portal.settings_wait(world)).await;
    if wait.unwrap_or(true) {
        changes
    } else {
        Changes {
            waits: none,
            ..changes
        }
    }
}

/// Ends a change of the worlds in `portal`: each line of the journal then has the streams of the
/// line rules in use. Gives one notice for each world for which the journal failed.
async fn settled(portal: &Portal) -> Vec<Notice> {
    portal
        .settle_streams()
        .await
        .into_iter()
        .map(|(world, cause)| {
            Notice::new(
                &world.to_string(),
                &format!(
                    "the pass over the older lines failed, so they keep the streams that they have: {cause}; run mu config reload again"
                ),
            )
        })
        .collect()
}

/// The scripts that the store serves for one world.
struct Served {
    /// The world whose scripts they are.
    world: ResolvedWorld,
    /// The hooks that run them. A world with no script has none.
    hooks: Vec<Arc<dyn Hook>>,
    /// The world whose scripts did not load at the last try, while these scripts stay.
    failed: Option<ResolvedWorld>,
}

/// Whether a load of scripts that did not load at the last try loads them again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Retry {
    /// A reload or an add loads them again, and records each error again.
    Again,
    /// A pass of the watcher skips them, so one change records each error once.
    Skip,
}

impl Served {
    /// The scripts of `world`, which `hooks` run.
    fn new(world: ResolvedWorld, hooks: Vec<Arc<dyn Hook>>) -> Self {
        Self {
            world,
            hooks,
            failed: None,
        }
    }

    /// Loads the scripts of `world` if they differ from these scripts. None when they are the
    /// same, or with [`Retry::Skip`] when they are the scripts that did not load at the last
    /// try. If each script loads, the session of the world in `portal` takes the new hooks, and
    /// these scripts become the scripts of `world`. If not, the session keeps its hooks and
    /// records the failed scripts, and these scripts stay. It gives one notice for each script
    /// that did not load.
    fn swap(
        &mut self,
        world: &ResolvedWorld,
        portal: &Portal,
        retry: Retry,
    ) -> Option<Vec<Notice>> {
        if self.world.same_scripts(world) {
            self.failed = None;
            return None;
        }
        if retry == Retry::Skip
            && self
                .failed
                .as_ref()
                .is_some_and(|failed| failed.same_scripts(world))
        {
            return None;
        }
        // A world that left the list in the meantime has no id and takes no request.
        let id = portal.ids().known(&world.name)?;
        let load = load_scripts(world, &id);
        if load.notices.is_empty() {
            let _ = portal.set_hooks(&world.name, Some(load.hooks.clone()), load.notes, true);
            *self = Self::new(world.clone(), load.hooks);
        } else {
            let _ = portal.set_hooks(&world.name, None, load.notes, false);
            self.failed = Some(world.clone());
        }
        Some(load.notices)
    }
}

/// One load of the scripts of a world.
#[derive(Default)]
pub(crate) struct ScriptLoad {
    /// The hooks that run the scripts that loaded. A world with no script has none.
    pub(crate) hooks: Vec<Arc<dyn Hook>>,
    /// The notes of the load, for the session of the world: one for each script that did not
    /// load, and one for each log call of a script.
    pub(crate) notes: Vec<Note>,
    /// One notice for each script that did not load, with the path of the script.
    notices: Vec<Notice>,
}

/// Loads the scripts of `world` into a new Lua state, which reads the id of the world from `id`.
pub(crate) fn load_scripts(world: &ResolvedWorld, id: &Arc<IdCell>) -> ScriptLoad {
    if world.scripts.is_empty() {
        return ScriptLoad::default();
    }
    let (host, notes) = LuaHost::load(world, id);
    let failed = world
        .scripts
        .iter()
        .filter(|script| host.failed().contains(&script.name));
    let texts = notes.iter().filter_map(|note| match note {
        Note::Error { text, .. } => Some(text),
        Note::Log { .. } => None,
    });
    let notices = failed
        .zip(texts)
        .map(|(script, text)| {
            let path = script.origin.to_string();
            Notice::whole(&path, &format!("{}: {text}", world.name))
        })
        .collect();
    ScriptLoad {
        hooks: vec![Arc::new(host)],
        notes,
        notices,
    }
}

/// `setup` with `hooks`, and with `notes` for its session to record.
pub(crate) fn with_hooks(
    setup: WorldSetup,
    hooks: Vec<Arc<dyn Hook>>,
    notes: Vec<Note>,
) -> WorldSetup {
    hooks
        .into_iter()
        .fold(setup, WorldSetup::with_hook)
        .with_notes(notes)
}

/// What one edit of a world did.
struct EditDone {
    world: WorldName,
    /// The change, or none for an edit that the engine could not make.
    change: Option<WorldChange>,
    /// The notice of a refused connect or a failed retire.
    failure: Option<Notice>,
    /// One notice for each script of an added world that did not load.
    scripts: Vec<Notice>,
    /// Whether the edit was an add that the engine did not make, because the world got no id.
    not_added: bool,
}

/// One change of a world in the engine, from a reload or a write of a world.
enum WorldEdit {
    Add(ResolvedWorld),
    /// New settings, and what differs from the applied ones.
    Change(ResolvedWorld, Changes),
    Remove(WorldName),
}

impl WorldEdit {
    /// The edit from `old`, the applied world of a name if there is one, to `new`, its world in
    /// the files. None when the values are the same.
    fn of(old: Option<&ResolvedWorld>, new: &ResolvedWorld) -> Option<Self> {
        match old {
            None => Some(Self::Add(new.clone())),
            Some(old) => {
                let changes = new.changes_from(old);
                (changes != Changes::default()).then(|| Self::Change(new.clone(), changes))
            }
        }
    }

    fn name(&self) -> &WorldName {
        match self {
            Self::Add(world) | Self::Change(world, _) => &world.name,
            Self::Remove(name) => name,
        }
    }

    /// Makes the change in `portal`. A connect that the world refuses, or a retire that fails,
    /// gives a notice of the world. An added world loads its scripts as at a start, and a
    /// changed world keeps the scripts that `store` serves for it.
    async fn apply(self, portal: &Portal, recipe: &WorldRecipe, store: &Store) -> EditDone {
        let name = self.name().clone();
        let mut scripts = Vec::new();
        let (change, failed) = match self {
            Self::Add(world) => {
                // A world is listed only with an id, and its scripts read the cell of the id.
                let id = match portal.ids().cell(&name) {
                    Ok(id) => id,
                    Err(error) => {
                        let error = PortalError::Journal(error.cause());
                        tracing::error!(mu.world.name = %name, "the world is not added: {error}");
                        return EditDone {
                            failure: Some(Notice::new(&name.to_string(), &error.to_string())),
                            world: name,
                            change: None,
                            scripts,
                            not_added: true,
                        };
                    }
                };
                let (setup, hooks, notices) = store.setup_added(recipe, world, id);
                scripts = notices;
                let connected = portal.add(setup).await;
                // A listed world that was to leave has an open session, which takes the hooks
                // now. A world that left in the meantime takes none.
                let _ = portal.set_hooks(&name, Some(hooks), Vec::new(), false);
                (Some(WorldChange::Added), connected.err())
            }
            Self::Change(world, changes) => {
                let connect = changes.autoconnect && world.autoconnect;
                // `add` gives a listed world its new settings.
                let _ = portal.add(store.setup_served(recipe, world)).await;
                let changes = waiting(changes, portal, &name).await;
                let down = portal
                    .state(&name)
                    .is_ok_and(|status| status.borrow().state == WorldState::Disconnected);
                let connected = if connect && down {
                    portal.connect_as_server(&name).await
                } else {
                    Ok(())
                };
                (Some(WorldChange::Changed(changes)), connected.err())
            }
            Self::Remove(_) => match portal.retire(&name).await {
                Ok(Retired::Stays) => {
                    store.served().remove(&name);
                    (Some(WorldChange::RemovedAfterDisconnect), None)
                }
                // A world that is not listed left before.
                Ok(Retired::Left) | Err(PortalError::UnknownWorld(_)) => {
                    store.served().remove(&name);
                    (Some(WorldChange::Removed), None)
                }
                Err(error) => {
                    let id = portal.ids().get(&name).map(tracing::field::display);
                    tracing::error!(mu.world.name = %name, mu.world.id = id, "the retire failed: {error}");
                    (None, Some(error))
                }
            },
        };
        let failure = failed.map(|error| Notice::new(&name.to_string(), &error.to_string()));
        EditDone {
            world: name,
            change,
            failure,
            scripts,
            not_added: false,
        }
    }
}

/// The store of one server.
pub struct Store {
    root: Option<PathBuf>,
    start: DirSnapshot,
    client: watch::Sender<Arc<ClientPart>>,
    /// The lock of the reloads, the writes and the passes of the watcher of the scripts. It
    /// holds the worlds that the engine has from the directory, with the values of the files.
    reload: Mutex<BTreeMap<WorldName, ResolvedWorld>>,
    /// The values of each world that a remove or a reload took out of the applied set while the
    /// engine keeps it until it disconnects. An entry can stay after the disconnect, so a reader
    /// checks the state of the engine first. Only a holder of the `reload` lock changes it.
    leaving: std::sync::Mutex<BTreeMap<WorldName, ResolvedWorld>>,
    /// The scripts that the store serves for each world of the engine from the directory. After
    /// the start, only a holder of the `reload` lock changes it.
    scripts: std::sync::Mutex<BTreeMap<WorldName, Served>>,
    /// The texts of the errors of the files under `scripts/` that the last pass of the watcher
    /// reported. Only a holder of the `reload` lock changes it.
    script_file_errors: std::sync::Mutex<BTreeSet<String>>,
    /// The names of the fake worlds, which no configured world can take.
    fake_worlds: BTreeSet<WorldName>,
    server_check: ServerCheck,
    names_of: NamesOf,
    report: NoticeSink,
    /// The steps of the layouts since the start. Only a holder of the `reload` lock changes it.
    layout_steps: Arc<Mutexed>,
    /// The steps of the migration: the ones that `migrate` runs, and whose old forms a notice
    /// names.
    steps: &'static [Step],
}

impl Store {
    /// The store of the directory `root`, from `snapshot`, its snapshot at the start. It gives
    /// each notice of the start and of each reload to `report`.
    ///
    /// # Errors
    ///
    /// The first [`ConfigError`] of the worlds: a bad world stops the start.
    pub fn open(
        root: Option<&Path>,
        snapshot: DirSnapshot,
        server_check: ServerCheck,
        report: NoticeSink,
    ) -> Result<Opened, ConfigError> {
        Self::open_with_steps(root, snapshot, server_check, Box::new(|| None), report, &[])
    }

    /// The store of [`Self::open`], whose errors and notices name each step of `steps` that
    /// finds an old form in a bad file. A notice of the settings of a device or of a
    /// surface takes its name from `names_of`.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::open`].
    pub fn open_with_steps(
        root: Option<&Path>,
        snapshot: DirSnapshot,
        server_check: ServerCheck,
        names_of: NamesOf,
        report: NoticeSink,
        steps: &'static [Step],
    ) -> Result<Opened, ConfigError> {
        let (worlds, global) = resolve_with_global(&[&snapshot]).map_err(|error| {
            match old_form_note(steps, &snapshot, error.path()) {
                Some(note) => error.with_note(&note),
                None => error,
            }
        })?;
        let (global_rules, global_scripts, global_quote) =
            (global.rules, global.scripts, global.quote);
        let names = names_of();
        let part = ClientPart::new(&snapshot)
            .with_old_forms(steps)
            .with_names(names.as_ref());
        let notices = part.named_notices(names.as_ref());
        for notice in &notices {
            report(notice);
        }
        let applied = worlds
            .iter()
            .map(|world| (world.name.clone(), world.clone()))
            .collect();
        let store = Self {
            root: root.map(Path::to_path_buf),
            start: snapshot,
            client: watch::Sender::new(Arc::new(part)),
            reload: Mutex::new(applied),
            leaving: std::sync::Mutex::default(),
            scripts: std::sync::Mutex::default(),
            script_file_errors: std::sync::Mutex::default(),
            fake_worlds: BTreeSet::new(),
            server_check,
            names_of,
            report,
            layout_steps: Arc::default(),
            steps,
        };
        Ok(Opened {
            store,
            worlds,
            global_rules,
            global_scripts,
            global_quote,
            notices,
        })
    }

    /// The setup of `world`, a world that is new to the engine, with `recipe` and with `id`,
    /// the cell of its id. Its scripts load as at a start: a script that does not load is left
    /// out, and the session records it. The store then serves these scripts. It also gives one
    /// notice for each script that did not load.
    pub fn setup_new(
        &self,
        recipe: &WorldRecipe,
        world: ResolvedWorld,
        id: Arc<IdCell>,
    ) -> (WorldSetup, Vec<Notice>) {
        let (setup, _, notices) = self.setup_added(recipe, world, id);
        (setup, notices)
    }

    /// The setup of [`Self::setup_new`], and also its hooks.
    fn setup_added(
        &self,
        recipe: &WorldRecipe,
        world: ResolvedWorld,
        id: Arc<IdCell>,
    ) -> (WorldSetup, Vec<Arc<dyn Hook>>, Vec<Notice>) {
        let load = load_scripts(&world, &id);
        let served = Served::new(world.clone(), load.hooks.clone());
        self.served().insert(world.name.clone(), served);
        let setup = with_hooks(recipe.setup(world), load.hooks.clone(), load.notes).with_id(id);
        (setup, load.hooks, load.notices)
    }

    /// The setup of `world` with `recipe`, and with the hooks that the store serves for it.
    fn setup_served(&self, recipe: &WorldRecipe, world: ResolvedWorld) -> WorldSetup {
        let hooks = self
            .served()
            .get(&world.name)
            .map_or_else(Vec::new, |served| served.hooks.clone());
        with_hooks(recipe.setup(world), hooks, Vec::new())
    }

    fn served(&self) -> std::sync::MutexGuard<'_, BTreeMap<WorldName, Served>> {
        self.scripts.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Loads the scripts of each world of `applied` that `load` resolved, if they differ from
    /// the scripts that the store serves for it. A world that `load` keeps keeps the scripts
    /// that the store serves, which a pass can have swapped. If each script loads, the session
    /// of the world in `portal` takes the new hooks, and the store serves them. If not, the
    /// session keeps its hooks and records the failed scripts, and the store keeps the old
    /// scripts, so the next reload loads them again. It gives the worlds with new hooks, and
    /// one notice for each script that did not load.
    fn swap_scripts(
        &self,
        applied: &BTreeMap<WorldName, ResolvedWorld>,
        load: &WorldLoad,
        portal: &Portal,
    ) -> (Vec<WorldName>, Vec<Notice>) {
        let mut served = self.served();
        served.retain(|name, _| applied.contains_key(name));
        let mut swapped = Vec::new();
        let mut notices = Vec::new();
        for (name, world) in applied
            .iter()
            .filter(|(world_name, _)| !load.keeps(world_name))
        {
            match served
                .get_mut(name)
                .and_then(|old| old.swap(world, portal, Retry::Again))
            {
                None => {}
                Some(failed) if failed.is_empty() => swapped.push(name.clone()),
                Some(failed) => notices.extend(failed),
            }
        }
        (swapped, notices)
    }

    /// Does for the one world `world` what [`Self::swap_scripts`] does for each world, with
    /// `retry` for scripts that did not load at the last try. It gives one notice for each
    /// script that did not load.
    fn swap_scripts_of(&self, world: &ResolvedWorld, portal: &Portal, retry: Retry) -> Vec<Notice> {
        self.served()
            .get_mut(&world.name)
            .and_then(|old| old.swap(world, portal, retry))
            .unwrap_or_default()
    }

    /// The configuration directory, if the store has one.
    #[must_use]
    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    /// The world `world` as the engine has it from the directory, if it has it.
    pub async fn applied_world(&self, world: &WorldName) -> Option<ResolvedWorld> {
        self.reload.lock().await.get(world).cloned()
    }

    /// Holds the lock of the store until the result drops, so that a test sees a call that
    /// waits for the store.
    #[cfg(test)]
    pub(crate) async fn held(&self) -> impl Sized + '_ {
        self.reload.lock().await
    }

    /// A pass of the watcher of the scripts. It reads the directory, and swaps the scripts of
    /// each applied world whose scripts changed, as a reload does. It changes nothing else: not
    /// the applied set, the client part, a connection, or the notices of a world file. A world
    /// whose files do not resolve keeps its scripts. Scripts that did not load at the last try
    /// do not load again. It gives the sink of the store each notice of a script that did not
    /// load, and each error of a file under `scripts/` that the last pass did not give.
    pub async fn apply_scripts(&self, portal: &Portal) {
        let applied = self.reload.lock().await;
        let Some(root) = self.root.clone() else {
            return;
        };
        let shown = root.display().to_string();
        let snapshot = match tokio::task::spawn_blocking(move || DirSnapshot::take(&root)).await {
            Ok(Ok(snapshot)) => snapshot,
            Ok(Err(error)) => {
                tracing::warn!("{shown}: the watcher of the scripts cannot read: {error}");
                return;
            }
            Err(error) => {
                tracing::error!("{shown}: the pass of the scripts failed: {error}");
                return;
            }
        };
        let load = WorldLoad::of(&snapshot);
        let file_errors: Vec<Notice> = load
            .errors()
            .iter()
            .filter(|error| Path::new(error.path()).starts_with(SCRIPTS_DIR))
            .map(|error| Notice::whole(error.path(), &error.to_string()))
            .collect();
        {
            let mut reported = self
                .script_file_errors
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            for notice in file_errors.iter().filter(|n| !reported.contains(&n.text)) {
                (self.report)(notice);
            }
            *reported = file_errors.into_iter().map(|notice| notice.text).collect();
        }
        let notices: Vec<Notice> = load
            .worlds()
            .iter()
            .filter(|world| applied.contains_key(&world.name))
            .flat_map(|world| self.swap_scripts_of(world, portal, Retry::Skip))
            .collect();
        for notice in &notices {
            (self.report)(notice);
        }
    }

    /// Keeps each name of `worlds`, the fake worlds of the server, from the configured worlds.
    pub fn reserve(&mut self, worlds: impl IntoIterator<Item = WorldName>) {
        self.fake_worlds.extend(worlds);
    }

    /// The current client part.
    #[must_use]
    pub fn client(&self) -> Arc<ClientPart> {
        Arc::clone(&self.client.borrow())
    }

    /// A receiver that sees each new client part.
    #[must_use]
    pub fn watch(&self) -> watch::Receiver<Arc<ClientPart>> {
        self.client.subscribe()
    }

    /// Reads the directory again. A new client part replaces the current one if its store hash
    /// differs. A change to `server.toml` is listed, and applies at the next start. The worlds
    /// of the engine do not change: [`Store::apply`], [`Store::add_world`],
    /// [`Store::remove_world`] and [`Store::rename_world`] change them.
    pub async fn reload(&self) -> Reloaded {
        let _one = self.reload.lock().await;
        self.reload_locked(WorldNotices::Keep).await.0
    }

    /// Reads the directory again as [`Store::reload`] does, and makes each change of the worlds
    /// in `portal`, with `recipe` for the setup of a world. A bad world keeps its last good
    /// configuration.
    ///
    /// The lock, the reload and the changes run in a task of their own. So a caller that goes
    /// away in the middle leaves no change half made.
    pub async fn apply(self: &Arc<Self>, portal: Portal, recipe: Arc<WorldRecipe>) -> Reloaded {
        let store = Arc::clone(self);
        let task = tokio::spawn(async move {
            let mut applied = store.reload.lock().await;
            // One change of many worlds resets each client one time.
            let _versions = portal.journal().stream_versions().hold();
            let (mut reloaded, snapshot) = store.reload_locked(WorldNotices::Read).await;
            let Some(snapshot) = snapshot else {
                return reloaded;
            };
            let load = WorldLoad::of(&snapshot);
            let (edits, notices, mut gone) = store.world_edits(&mut applied, &load);
            for notice in &notices {
                (store.report)(notice);
            }
            reloaded.notices.extend(notices);
            let (swapped, mut script_notices) = store.swap_scripts(&applied, &load, &portal);
            let ids = portal.ids();
            for name in swapped {
                let id = ids.held(&name);
                reloaded.push(name, id, WorldChange::ScriptsApplied);
            }
            for edit in edits {
                // A world that leaves has its cell only until the edit, so its id is read
                // before. Each other world is listed after the edit, and its id is read then.
                let leaves = matches!(edit, WorldEdit::Remove(_));
                let before = if leaves { ids.held(edit.name()) } else { None };
                let done = edit.apply(&portal, &recipe, &store).await;
                if done.not_added {
                    // The next reload finds the world as new, and tries the add again.
                    applied.remove(&done.world);
                }
                // A later add compares its values with the values of the session.
                if let (Some(WorldChange::RemovedAfterDisconnect), Some(world)) =
                    (&done.change, gone.remove(&done.world))
                {
                    store
                        .leaving
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .insert(done.world.clone(), world);
                }
                if let Some(change) = done.change {
                    let id = if leaves {
                        before
                    } else {
                        ids.held(&done.world)
                    };
                    reloaded.push(done.world, id, change);
                }
                reloaded.failures.extend(done.failure);
                script_notices.extend(done.scripts);
            }
            for notice in &script_notices {
                (store.report)(notice);
            }
            reloaded.notices.extend(script_notices);
            reloaded.failures.extend(settled(&portal).await);
            // The sort keeps the two changes of one world in the order that they have.
            reloaded.worlds.sort_by(|a, b| a.0.cmp(&b.0));
            reloaded
        });
        task.await.unwrap_or_else(|error| {
            tracing::error!("the reload failed: {error}");
            Reloaded::failed(Notice::new("reload", &error.to_string()))
        })
    }

    /// The changes from `applied` to the worlds of `load`, as [`edits_between`] gives them. A
    /// world of `load` is no longer one that leaves.
    fn world_edits(
        &self,
        applied: &mut BTreeMap<WorldName, ResolvedWorld>,
        load: &WorldLoad,
    ) -> (
        Vec<WorldEdit>,
        Vec<Notice>,
        BTreeMap<WorldName, ResolvedWorld>,
    ) {
        let mut leaving = self.leaving.lock().unwrap_or_else(PoisonError::into_inner);
        for world in load.worlds() {
            leaving.remove(&world.name);
        }
        drop(leaving);
        edits_between(
            applied,
            load.worlds(),
            |name| load.keeps(name),
            &self.fake_worlds,
        )
    }

    /// The reload, for a caller that holds the lock of the reloads. It also gives the snapshot,
    /// if it read the directory. `kept` says which notices of bad world files the client part
    /// has after the read.
    async fn reload_locked(&self, kept: WorldNotices<'_>) -> (Reloaded, Option<DirSnapshot>) {
        let root = self.root.clone();
        let taken = tokio::task::spawn_blocking(move || match root {
            Some(root) if matches!(root.try_exists(), Ok(false)) => {
                let shown = root.display().to_string();
                Err(Notice::new(
                    &shown,
                    "the configuration directory does not exist",
                ))
            }
            Some(root) => DirSnapshot::take(&root)
                .map_err(|error| Notice::whole(error.place(), &error.to_string())),
            None => Ok(DirSnapshot::default()),
        })
        .await;
        let (reloaded, snapshot) = match taken {
            Ok(Ok(snapshot)) => (self.reload_from(&snapshot, kept), Some(snapshot)),
            Ok(Err(notice)) => (Reloaded::failed(notice), None),
            Err(error) => {
                tracing::error!("the reload failed: {error}");
                let notice = Notice::new("reload", &error.to_string());
                (Reloaded::failed(notice), None)
            }
        };
        for notice in &reloaded.notices {
            (self.report)(notice);
        }
        (reloaded, snapshot)
    }

    /// The reload of `snapshot`.
    fn reload_from(&self, snapshot: &DirSnapshot, kept: WorldNotices<'_>) -> Reloaded {
        let mut notices = world_notices(self.steps, snapshot);
        let world_notices = match kept {
            WorldNotices::Read => notices.clone(),
            WorldNotices::Keep => self.client().world_notices.clone(),
            WorldNotices::KeepBut(gone) => self
                .client()
                .world_notices
                .iter()
                .filter(|notice| notice.path != gone)
                .cloned()
                .collect(),
        };
        if let Err(error) = (self.server_check)(snapshot.server_file()) {
            notices.push(Notice::whole(mu_core::world::SERVER_FILE, &error));
        }
        let layout_steps = self
            .layout_steps
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let names = (self.names_of)();
        let part = ClientPart::new(snapshot)
            .with_layout_steps(layout_steps)
            .with_old_forms(self.steps)
            .with_names(names.as_ref())
            .with_world_notices(world_notices);
        notices.extend(part.named_notices(names.as_ref()));
        // The hash does not count the layout steps. So the part goes in place each time, and only
        // another hash wakes the watchers.
        self.client.send_if_modified(|current| {
            let changed = current.store_hash != part.store_hash;
            *current = Arc::new(part);
            changed
        });
        Reloaded {
            notices,
            restart: changed_server_file(&self.start, snapshot),
            worlds: Vec::new(),
            ids: BTreeMap::new(),
            failures: Vec::new(),
            read: true,
        }
    }
}

/// The notices of bad world files that the client part has after a reload.
#[derive(Clone, Copy, Debug)]
enum WorldNotices<'a> {
    /// The notices of this read, as `mu config reload` applies the worlds.
    Read,
    /// The notices that the client part has, for a read that applies no world or only the world
    /// of an add. The notices of the other world files stay until `mu config reload`.
    Keep,
    /// The notices that the client part has, but none of the file at this path: the character
    /// file of a remove, or the old character file of a rename.
    KeepBut(&'a str),
}

/// Why a write of the store did not happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteError {
    /// The request is one that the rules refuse. The store checks a request before its first
    /// write, so it wrote no file and made no directory.
    Refused(String),
    /// The world of an add exists. The store wrote no file.
    Exists(String),
    /// Only a caller on the host of the server can make this request. The store wrote no file.
    OnlyOnHost(String),
    /// The layout file is not the one that the request replaces. The store wrote no file.
    Conflict(LayoutConflict),
    /// The world of this name does not have the id of the request: another write gave the name
    /// to another world, or took its world away. The store changed nothing.
    OtherWorld(WorldName),
    /// The device of the settings is gone. The store wrote no file.
    UnknownDevice,
    /// The surface of the settings is gone. The store wrote no file.
    UnknownSurface,
    /// What the server holds now refuses the request: the settings are not the ones that the save
    /// replaces, or a file cannot be read. The store wrote no file.
    State(String),
    /// The server could not write.
    Failed(String),
}

/// A layout file that is not the one that a save replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutConflict {
    /// The name of the layout.
    pub name: LayoutName,
    /// What the store found.
    pub kind: ConflictKind,
}

/// What the store found in place of the file that a save replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConflictKind {
    /// A file with this version, for a save of a new layout.
    Exists(FileVersion),
    /// A file with this version, which is not the one that the save names.
    Changed(FileVersion),
    /// No file, for a save that names a version.
    Gone,
}

impl LayoutConflict {
    /// The version of the file that exists.
    #[must_use]
    pub const fn existing(&self) -> Option<&FileVersion> {
        match &self.kind {
            ConflictKind::Exists(version) | ConflictKind::Changed(version) => Some(version),
            ConflictKind::Gone => None,
        }
    }
}

impl fmt::Display for LayoutConflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = &self.name;
        match self.kind {
            ConflictKind::Exists(_) => write!(f, "a layout named {name} exists"),
            ConflictKind::Changed(_) => {
                write!(f, "the layout {name} changed first, so nothing is saved")
            }
            ConflictKind::Gone => write!(f, "the layout {name} is gone, so nothing is saved"),
        }
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(reason)
            | Self::Exists(reason)
            | Self::OnlyOnHost(reason)
            | Self::State(reason)
            | Self::Failed(reason) => f.write_str(reason),
            Self::UnknownDevice => f.write_str("the device is not paired, so nothing is written"),
            Self::UnknownSurface => {
                f.write_str("the device does not have the surface, so nothing is written")
            }
            Self::Conflict(conflict) => conflict.fmt(f),
            Self::OtherWorld(name) => write!(f, "unknown world {:?}", name.as_str()),
        }
    }
}

impl std::error::Error for WriteError {}

fn refused(error: &dyn fmt::Display) -> WriteError {
    WriteError::Refused(error.to_string())
}

/// The result of an edit of a layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edited {
    /// The name of the layout that the edit wrote.
    pub name: String,
    /// The plan of that layout.
    pub plan: LayoutFile,
    /// Whether mu wrote the whole plan again.
    pub rewritten: bool,
    /// What a rename did with a leftover table.
    pub leftover: Option<Leftover>,
    /// Each size that the edit could not keep.
    pub lost: Vec<LostSize>,
    /// The version of the file that the edit wrote, or of the file that it left as it is. None
    /// for a built-in layout that the edit left as it is.
    pub version: Option<FileVersion>,
    /// For a new choice in the settings of a device: the surfaces whose settings hold the same one.
    pub kept_by: Vec<SurfaceName>,
}

/// Makes the directories of the client configuration under `root`, for a write that also writes the
/// settings of `of`. It checks each one before it makes the first.
fn ensure_dirs(root: &Path, of: Option<&SettingsOf>) -> Result<(), WriteError> {
    let of_surface = of.and_then(SettingsOf::surfaces_dir);
    let of_surface = of_surface.iter().flat_map(|dir| [SURFACES_DIR, dir]);
    let dirs = [CLIENTS_DIR, LAYOUTS_DIR, DEVICES_DIR].into_iter();
    let dirs: Vec<&str> = dirs.chain(of_surface).collect();
    let refused = |error| match error {
        write::DirError::NotADirectory(reason) => WriteError::Refused(reason),
        write::DirError::Failed(reason) => WriteError::Failed(reason),
    };
    for dir in &dirs {
        write::is_dir(&root.join(dir), dir).map_err(refused)?;
    }
    for dir in dirs {
        write::ensure_dir(&root.join(dir), dir).map_err(refused)?;
    }
    Ok(())
}

/// The bytes of the layout file `name` under `root` now, or none if no file exists.
fn layout_bytes(root: &Path, name: &LayoutName) -> Result<Option<Vec<u8>>, WriteError> {
    let path = layout_path(name.as_str());
    write::read_whole(&root.join(&path), &path).map_err(WriteError::Failed)
}

/// Makes sure that the layout file `name` under `root` is the one with the version `base`, or that
/// no file is there for no version.
fn check_base(
    root: &Path,
    name: &LayoutName,
    base: Option<&FileVersion>,
) -> Result<(), WriteError> {
    let found = layout_bytes(root, name)?.map(|bytes| FileVersion::of(&bytes));
    let conflict = match (base, found) {
        (None, Some(found)) => Some(ConflictKind::Exists(found)),
        (Some(base), Some(found)) if *base != found => Some(ConflictKind::Changed(found)),
        (Some(_), None) => Some(ConflictKind::Gone),
        (None, None) | (Some(_), Some(_)) => None,
    };
    conflict.map_or(Ok(()), |kind| {
        Err(WriteError::Conflict(LayoutConflict {
            name: name.clone(),
            kind,
        }))
    })
}

/// Writes the layout file `name` of `layout` under `root`. It gives the version of the file.
fn put_layout(root: &Path, name: &LayoutName, layout: &Layout) -> Result<FileVersion, WriteError> {
    let path = layout_path(name.as_str());
    let text = layout.file_text();
    write::write_whole(&root.join(&path), &path, &text).map_err(WriteError::Failed)?;
    Ok(FileVersion::of(text.as_bytes()))
}

/// The field of a layer that holds the choice `choice`.
fn field_of(choice: &Choice) -> Field {
    match choice {
        Choice::Default => Field::Plain("layout"),
        Choice::Entry(key) => Field::WorldLayout(key.clone()),
    }
}

/// Whether the settings `text` hold the choice `choice`.
fn holds_choice(text: &str, choice: &Choice) -> Result<bool, String> {
    write::has_field(text, &field_of(choice))
}

/// Where to remove the entry `key` that a surface does not hold: in the settings of its device `id`
/// under `root`, if they hold the entry. Else an empty text.
fn device_holds(root: &Path, id: DeviceId, key: &WorldKey) -> String {
    let path = settings_path(SettingsId::Device(id));
    let bytes = write::read_whole(&root.join(&path), &path).ok().flatten();
    let text = String::from_utf8(bytes.unwrap_or_default()).unwrap_or_default();
    if !holds_choice(&text, &Choice::Entry(key.clone())).unwrap_or(false) {
        return String::new();
    }
    let flag = match key {
        WorldKey::World(_) => "world",
        WorldKey::Game(_) => "game",
    };
    let key = key.as_str();
    format!(". The settings of the device hold it: mu layout forget --{flag} {key} removes it")
}

/// The settings of a device or of a surface, before and after the change of one field.
struct FieldChange {
    /// The text before the change. Empty if no settings exist.
    old: String,
    /// The text after it, or none if the settings hold what the change asks for.
    new: Option<String>,
}

/// The settings of `of` under `root` with the value `new` of `field`, or with no value of it for
/// none. It writes no file and makes no directory. The host before its first use has no settings.
/// The layer must be good before the change and after it. A caller makes this check before its
/// first write, so a refused request writes nothing.
fn with_field(
    root: &Path,
    part: &ClientPart,
    of: &SettingsOf,
    field: &Field,
    new: Option<&toml::Value>,
) -> Result<FieldChange, WriteError> {
    let path = of.known()?.map(settings_path);
    if let Some(notice) = path.as_deref().and_then(|path| part.bad_at(path)) {
        return Err(WriteError::Refused(of_settings(notice, of.name()?).text));
    }
    let old = match &path {
        Some(path) => {
            let bytes = write::read_whole(&root.join(path), path).map_err(WriteError::Failed)?;
            String::from_utf8(bytes.unwrap_or_default())
                .map_err(|error| WriteError::Failed(format!("{path}: {error}")))?
        }
        None => String::new(),
    };
    let new = write::edit_field(&old, field, new).map_err(|error| {
        WriteError::Refused(format!("{}: {error}", shown_settings(path.as_deref())))
    })?;
    let text = new.as_ref().unwrap_or(&old);
    if let Some(path) = &path
        && let State::Bad(notice) = state(path, &SnapEntry::File(text.clone().into_bytes()))
    {
        return Err(WriteError::Refused(notice.text));
    }
    Ok(FieldChange { old, new })
}

/// The name of the settings at `path` in an error. The host before its first use has no path.
fn shown_settings(path: Option<&str>) -> &str {
    path.unwrap_or("the settings of the host")
}

/// The text of the settings of `of` under `root` with the choice `choice` set to the layout
/// `name`, or with no such choice for no name, as [`with_field`] gives it. A removal must find its
/// entry.
fn with_choice(
    root: &Path,
    part: &ClientPart,
    of: &SettingsOf,
    choice: &Choice,
    name: Option<&str>,
) -> Result<String, WriteError> {
    let value = name.map(toml::Value::from);
    let edited = with_field(root, part, of, &field_of(choice), value.as_ref())?;
    if let (None, None, Choice::Entry(key)) = (&edited.new, name, choice) {
        let id = of.known()?;
        let hint = match id {
            Some(SettingsId::Surface((device, _))) => device_holds(root, device, key),
            Some(SettingsId::Device(_)) | None => String::new(),
        };
        return Err(WriteError::Refused(format!(
            "{}: no entry {:?} in [{WORLD_LAYOUTS_TABLE}]{hint}",
            shown_settings(id.map(settings_path).as_deref()),
            key.as_str()
        )));
    }
    Ok(edited.new.unwrap_or(edited.old))
}

/// Writes `text` as the settings of `id` after the write of the layout file `layout`. An
/// error says that the layout file is written, because the call fails with one of its two files
/// changed.
fn write_choice(
    root: &Path,
    id: SettingsId,
    text: &str,
    layout: &LayoutName,
) -> Result<(), WriteError> {
    write_settings(root, id, text).map_err(|error| {
        let layout = layout_path(layout.as_str());
        WriteError::Failed(format!("{error}. The layout file {layout} is written"))
    })
}

/// The error of a request that names the layout `name`, which is no good layout. It holds the
/// notice of a layout file with that name that is bad.
fn no_layout(part: &ClientPart, name: &str) -> WriteError {
    part.layout_notice(name).map_or_else(
        || unknown_layout(name),
        |notice| WriteError::Refused(notice.text),
    )
}

fn unknown_layout(name: &str) -> WriteError {
    WriteError::Refused(format!("no good layout is named {name:?}"))
}

/// The layout file `name` under `root` as it is now, and its version. `part` gives the notice of
/// a file whose name is no layout name.
fn layout_now(
    root: &Path,
    part: &ClientPart,
    name: &str,
) -> Result<(Layout, FileVersion), WriteError> {
    // A name that is no name of a layout can lead to another directory.
    let file = LayoutName::new(name).map_err(|_| no_layout(part, name))?;
    let bytes = layout_bytes(root, &file)?.ok_or_else(|| unknown_layout(name))?;
    let version = FileVersion::of(&bytes);
    layout_state(&layout_path(name), name, &SnapEntry::File(bytes))
        .map(|layout| (layout, version))
        .map_err(|notice| WriteError::Refused(notice.text))
}

impl Store {
    /// Runs `work` with the root of the configuration directory and the current client part,
    /// then reads the directory again, also after a `work` that failed, because it can fail
    /// after a write. One write or reload runs at a time.
    ///
    /// A `work` that is done with a reload that failed is an error: the files hold the change,
    /// and the server does not serve it yet.
    ///
    /// The lock, the work and the reload run in a task of their own. So a caller that goes
    /// away in the middle, such as a call with a deadline that ends, does not stop the write
    /// between its files or before the reload.
    async fn write<T: Send + 'static>(
        self: &Arc<Self>,
        work: impl FnOnce(&Path, &ClientPart) -> Result<T, WriteError> + Send + 'static,
    ) -> Result<T, WriteError> {
        let store = Arc::clone(self);
        tokio::spawn(async move { store.write_locked(work).await })
            .await
            .map_err(|error| WriteError::Failed(error.to_string()))?
    }

    /// The write of [`Self::write`], in the task that the caller cannot stop.
    async fn write_locked<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Path, &ClientPart) -> Result<T, WriteError> + Send + 'static,
    ) -> Result<T, WriteError> {
        let _one = self.reload.lock().await;
        let root = self.root.clone().ok_or_else(|| {
            WriteError::Failed("the server has no configuration directory".to_owned())
        })?;
        let part = self.client();
        let done = tokio::task::spawn_blocking(move || work(&root, &part))
            .await
            .map_err(|error| WriteError::Failed(error.to_string()));
        let (reloaded, _) = self.reload_locked(WorldNotices::Keep).await;
        let done = done??;
        if reloaded.read {
            Ok(done)
        } else {
            let reasons: Vec<&str> = reloaded
                .notices
                .iter()
                .map(|notice| notice.text.as_str())
                .collect();
            Err(WriteError::Failed(format!(
                "the files hold the change, but the server could not read the configuration directory again: {}",
                reasons.join("; ")
            )))
        }
    }

    /// Runs the migration of the configuration directory with the steps of the store under the
    /// lock of the writes, or with `restore` puts back each migrated file. The client layers
    /// then load again.
    ///
    /// # Errors
    ///
    /// [`WriteError::Failed`] with the text of a failed run, which names the file. Also for a
    /// store with no configuration directory, for a directory that the restore cannot read, and
    /// for a reload after the work that cannot read the directory.
    pub async fn migrate(self: &Arc<Self>, restore: bool) -> Result<Outcome, WriteError> {
        let store = Arc::clone(self);
        self.write(move |root, _| {
            let failed = WriteError::Failed;
            if restore {
                return migrate::restore(root, store.steps, true)
                    .map(Outcome::Restored)
                    .map_err(failed);
            }
            let snapshot = DirSnapshot::take(root).map_err(|error| failed(error.to_string()))?;
            migrate::run(root, &snapshot, store.steps, &|entry| {
                (store.server_check)(entry)
            })
            .map(Outcome::Migrated)
            .map_err(|error| failed(error.to_string()))
        })
        .await
    }

    /// Writes the layout file `name` with `plan` over the file with the version `base`, or as a new
    /// file for no version. With `of`, those settings then name it: in the field `layout`, or with
    /// `key` in the entry of that key of `[world-layouts]`. It gives the version of the file that it
    /// wrote.
    ///
    /// # Errors
    ///
    /// A [`WriteError`] for a bad name, a bad plan, a device or a surface that is gone, a bad key, a
    /// key with no settings, a bad layer, a layout file that is not the one of `base`, and for a failed
    /// write.
    pub async fn save_layout(
        self: &Arc<Self>,
        name: &str,
        plan: LayoutFile,
        base: Option<FileVersion>,
        of: Option<SettingsOf>,
        key: Option<&str>,
        from: SaveFrom,
    ) -> Result<FileVersion, WriteError> {
        if from.renames.len() > RENAMES_MAX {
            return Err(WriteError::Refused(format!(
                "a save has at most {RENAMES_MAX} renames"
            )));
        }
        let name = LayoutName::new(name).map_err(|error| refused(&error))?;
        // The file holds the layout as mu writes it, not the text of the request.
        let layout =
            Layout::from_file(&plan).map_err(|error| refused(&format!("{name}: {error}")))?;
        let choice = choice_of(key)?;
        if of.is_none() && choice != Choice::Default {
            return Err(WriteError::Refused(
                "a key needs a device: the entry of a key is in the settings of a device"
                    .to_owned(),
            ));
        }
        let steps = Arc::clone(&self.layout_steps);
        self.write(move |root, part| {
            // Each check runs before the first write.
            let chosen = of
                .as_ref()
                .map(|of| with_choice(root, part, of, &choice, Some(name.as_str())))
                .transpose()?;
            check_base(root, &name, base.as_ref())?;
            ensure_dirs(root, of.as_ref())?;
            let chosen = of
                .zip(chosen)
                .map(|(of, text)| Ok((of.made()?, text)))
                .transpose()?;
            let version = put_layout(root, &name, &layout)?;
            let started_from = if from.started_from.is_empty() {
                name.as_str().to_owned()
            } else {
                from.started_from
            };
            let step = LayoutStep {
                started_from,
                before: base,
                after: version.clone(),
                renames: from.renames,
            };
            keep_step(&steps, name.as_str(), step);
            if let Some((id, text)) = chosen {
                write_choice(root, id, &text, &name)?;
            }
            Ok(version)
        })
        .await
    }

    /// Sets the layout in the settings of `of` to `name`. With `key`, a world name or the name of a
    /// game, it sets that entry of `[world-layouts]`, and an empty `name` removes the entry. For the
    /// settings of a device, it gives the surfaces whose settings hold the same choice.
    ///
    /// # Errors
    ///
    /// A [`WriteError`] for an unknown layout, a device or a surface that is gone, a bad key, a bad
    /// layer, and a failed write.
    pub async fn use_layout(
        self: &Arc<Self>,
        of: SettingsOf,
        name: &str,
        key: Option<&str>,
    ) -> Result<Vec<SurfaceName>, WriteError> {
        let choice = choice_of(key)?;
        let name = (!name.is_empty()).then(|| name.to_owned());
        if name.is_none() && choice == Choice::Default {
            return Err(WriteError::Refused(
                "a layout name is needed: only an entry of a world or of a game can be removed"
                    .to_owned(),
            ));
        }
        self.write(move |root, part| {
            if let Some(name) = &name
                && part.layout_named(name).is_none()
            {
                return Err(no_layout(part, name));
            }
            let text = with_choice(root, part, &of, &choice, name.as_deref())?;
            let keeps = |text: &str| holds_choice(text, &choice).unwrap_or(false);
            let kept_by = of.surfaces_that(root, keeps)?;
            ensure_dirs(root, Some(&of))?;
            write_settings(root, of.made()?, &text)?;
            Ok(kept_by)
        })
        .await
    }

    /// Applies `change` to the layout `name`, as its file is now, and saves the result. A change of
    /// a built-in layout saves a new layout with the name that [`save_target`] gives for the base name
    /// of `of`, and the choice in those settings then names it. If a layout file has the name of the new
    /// layout, only `replace` writes over it. With `world`, the choice is the one that gives the
    /// layout of that world. A rename to the same name writes nothing.
    ///
    /// # Errors
    ///
    /// A [`WriteError`] for an unknown layout, a bad layout file, a change that the layout rules
    /// refuse, a device or a surface that is gone, a bad world, a new layout whose name is taken, and a
    /// failed write.
    pub async fn edit_layout(
        self: &Arc<Self>,
        name: &str,
        change: Change,
        of: SettingsOf,
        world: Option<&str>,
        replace: bool,
    ) -> Result<Edited, WriteError> {
        let world = world
            .map(str::parse::<WorldName>)
            .transpose()
            .map_err(|error| refused(&error))?;
        let name = name.to_owned();
        let steps = Arc::clone(&self.layout_steps);
        self.write(move |root, part| {
            // A rename to the name that the block has changes nothing, so it writes nothing.
            let same = matches!(&change, Change::Rename(old, new) if old == new);
            let renames = match &change {
                Change::Rename(old, new) if old != new => vec![(old.clone(), new.clone())],
                _ => Vec::new(),
            };
            let (layout, version) = match BuiltIn::named(&name) {
                Some(built_in) => {
                    let layout = Layout::from_file(&built_in.file());
                    (layout.map_err(|error| refused(&error))?, None)
                }
                None => {
                    layout_now(root, part, &name).map(|(layout, found)| (layout, Some(found)))?
                }
            };
            let built_in = version.is_none();
            let changed = layout.apply(change).map_err(|error| refused(&error))?;
            if same {
                return Ok(Edited {
                    name,
                    plan: changed.layout.file(),
                    rewritten: false,
                    leftover: None,
                    lost: Vec::new(),
                    version,
                    kept_by: Vec::new(),
                });
            }
            // Each check runs before the first write. A layout of the player keeps its name and its
            // choice, so it asks for no device and no surface.
            let (target, chosen) = if built_in {
                let id = of.known()?;
                let entries: BTreeMap<String, String> = part
                    .resolve(Kind::Tui, Os::current(), id)
                    .world_layouts
                    .into_iter()
                    .filter_map(|entry| Some((entry.key?, entry.name)))
                    .collect();
                let choice = layout_for(world.as_ref(), &entries);
                let target = save_target(&choice, &name, &of.base_name()?)
                    .map_err(|error| refused(&error))?;
                let new = target.name().as_str();
                let text = with_choice(root, part, &of, &choice, Some(new))?;
                let keeps = |text: &str| holds_choice(text, &choice).unwrap_or(false);
                let kept_by = of.surfaces_that(root, keeps)?;
                (target, Some((text, kept_by)))
            } else {
                let target = LayoutName::new(&name).map_err(|error| refused(&error))?;
                (SaveTarget::Same(target), None)
            };
            let base = match &target {
                SaveTarget::New(new) if replace => {
                    layout_bytes(root, new)?.map(|bytes| FileVersion::of(&bytes))
                }
                SaveTarget::New(_) => None,
                SaveTarget::Same(_) => version,
            };
            check_base(root, target.name(), base.as_ref())?;
            ensure_dirs(root, chosen.is_some().then_some(&of))?;
            let chosen = chosen
                .map(|(text, kept_by)| Ok((of.made()?, text, kept_by)))
                .transpose()?;
            let version = put_layout(root, target.name(), &changed.layout)?;
            let step = LayoutStep {
                started_from: name.clone(),
                before: base,
                after: version.clone(),
                renames,
            };
            keep_step(&steps, target.name().as_str(), step);
            let mut kept_by = Vec::new();
            if let Some((id, text, surfaces)) = chosen {
                write_choice(root, id, &text, target.name())?;
                kept_by = surfaces;
            }
            let saved = target.name().as_str().to_owned();
            Ok(Edited {
                name: saved,
                plan: changed.layout.file(),
                rewritten: changed.rewritten,
                leftover: changed.leftover,
                lost: changed.lost,
                version: Some(version),
                kept_by,
            })
        })
        .await
    }
}

/// The changes from `applied` to `worlds`, in the order of the names, a notice for each world
/// of `worlds` with a name of `fake_worlds`, and the values of each world that leaves. A world
/// leaves when `worlds` does not hold its name and `keeps` does not accept it. `applied` then
/// holds the new set.
fn edits_between(
    applied: &mut BTreeMap<WorldName, ResolvedWorld>,
    worlds: &[ResolvedWorld],
    keeps: impl Fn(&WorldName) -> bool,
    fake_worlds: &BTreeSet<WorldName>,
) -> (
    Vec<WorldEdit>,
    Vec<Notice>,
    BTreeMap<WorldName, ResolvedWorld>,
) {
    let mut edits = Vec::new();
    let mut notices = Vec::new();
    let gone: Vec<WorldName> = applied
        .keys()
        .filter(|name| !keeps(name) && !worlds.iter().any(|world| world.name == **name))
        .cloned()
        .collect();
    let mut removed = BTreeMap::new();
    for name in gone {
        if let Some(world) = applied.remove(&name) {
            removed.insert(name.clone(), world);
        }
        edits.push(WorldEdit::Remove(name));
    }
    for world in worlds {
        if fake_worlds.contains(&world.name) {
            let name = &world.name;
            let path = format!("characters/{}/{}.toml", name.game(), name.character());
            notices.push(Notice::new(
                &path,
                &format!("a fake world has the name {name}, so the server ignores this world"),
            ));
            continue;
        }
        let old = applied.insert(world.name.clone(), world.clone());
        edits.extend(WorldEdit::of(old.as_ref(), world));
    }
    edits.sort_by(|a, b| a.name().cmp(b.name()));
    (edits, notices, removed)
}

/// The path of `server.toml`, if its entry differs between `before` and `after`.
fn changed_server_file(before: &DirSnapshot, after: &DirSnapshot) -> Vec<String> {
    (before.server_file() != after.server_file())
        .then(|| mu_core::world::SERVER_FILE.to_owned())
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const NAMES: [&str; 5] = [
        "alpha/aria",
        "alpha/bea",
        "beta/cy",
        "beta/dot",
        "gamma/eve",
    ];

    /// A set of worlds: some of [`NAMES`], each with one of three window widths, so two sets
    /// often hold the same world.
    fn worlds() -> impl Strategy<Value = BTreeMap<WorldName, ResolvedWorld>> {
        proptest::collection::btree_map(proptest::sample::select(&NAMES[..]), 1..=3_u16, 0..=5)
            .prop_map(|widths| {
                widths
                    .into_iter()
                    .map(|(name, columns)| {
                        let name: WorldName = name.parse().unwrap();
                        let secret = "env:UNUSED".parse().unwrap();
                        let world = ResolvedWorld {
                            columns,
                            ..ResolvedWorld::with_default_login(name.clone(), secret)
                        };
                        (name, world)
                    })
                    .collect()
            })
    }

    /// Whether an edit adds, changes or removes, and the world that it names.
    fn listed(edits: &[WorldEdit]) -> Vec<(&'static str, WorldName)> {
        edits
            .iter()
            .map(|edit| {
                let kind = match edit {
                    WorldEdit::Add(_) => "add",
                    WorldEdit::Change(..) => "change",
                    WorldEdit::Remove(_) => "remove",
                };
                (kind, edit.name().clone())
            })
            .collect()
    }

    proptest! {
        #[test]
        fn the_change_list_of_the_same_worlds_is_empty(set in worlds()) {
            let mut applied = set.clone();
            let same: Vec<ResolvedWorld> = set.values().cloned().collect();
            let (edits, ..) = edits_between(&mut applied, &same, |_| false, &BTreeSet::new());
            prop_assert_eq!(listed(&edits), []);
            prop_assert_eq!(applied, set);
        }

        #[test]
        fn the_change_list_leads_to_the_new_worlds_in_any_order(
            (old, new, shuffled) in (worlds(), worlds()).prop_flat_map(|(old, new)| {
                let list: Vec<ResolvedWorld> = new.values().cloned().collect();
                (Just(old), Just(new), Just(list).prop_shuffle())
            }),
        ) {
            let sorted: Vec<ResolvedWorld> = new.values().cloned().collect();
            let mut applied = old.clone();
            let (edits, ..) = edits_between(&mut applied, &shuffled, |_| false, &BTreeSet::new());
            let (in_order, ..) =
                edits_between(&mut old.clone(), &sorted, |_| false, &BTreeSet::new());
            prop_assert_eq!(listed(&edits), listed(&in_order));

            let mut led = old;
            for edit in edits {
                // An add is for a world that is not there, and each other edit for one that is.
                let fits = match edit {
                    WorldEdit::Add(world) => led.insert(world.name.clone(), world).is_none(),
                    WorldEdit::Change(world, _) => {
                        led.insert(world.name.clone(), world).is_some()
                    }
                    WorldEdit::Remove(name) => led.remove(&name).is_some(),
                };
                prop_assert!(fits);
            }
            prop_assert_eq!(&led, &new);
            prop_assert_eq!(applied, new);
        }
    }
}
