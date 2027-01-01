//! The client configuration of mu: the fields of a client layer, the grammar of key names, the
//! names of the entries that a key can run, the names of a client, the theme, and the match rule
//! of a search text. It finds the URLs of a line. The server checks a layer with this crate, and
//! the terminal client applies it. It also reads the header of a SQLite file, and names the copy of
//! a file of an older format, for each crate that keeps one, takes the lock of a file, and writes a
//! report on stderr.

pub mod ansi;
mod default_keys;
mod entries;
mod field;
mod filter;
pub mod format_copy;
mod key;
mod label;
mod layer;
pub mod layout;
pub mod line_style;
pub mod lock;
pub mod matching;
mod names;
pub mod pattern;
mod player_name;
mod quote_text;
mod reply_form;
mod report;
pub mod sqlite;
pub mod stream;
pub mod theme;
pub mod urls;
mod ways;
mod world_name;

pub use default_keys::{DefaultKeys, default_keys, parse_default_keys};
pub use entries::{
    ARRANGE_TABLE, ArgUse, COMPLETION_TABLE, CONFIRM_TABLE, Contexts, ENTRY_NAMES, EntryName,
    KEY_ARGUMENT_VALUES, KeyContext, MODAL_TABLE, PICK_PREFIX, PICK_SLOTS, RENAMED_ENTRIES,
    WORLD_ENTRIES,
};
pub use field::{BadField, Field, field_text};
pub use filter::{ControlMap, REPORT, STORE, filter};
pub use key::{Key, KeyName, KeyNameError, KeySequence, LEADER, Modifiers, SEQUENCE_MAX, Step};
pub use label::{
    CountPart, FieldError, LABEL_DEFAULT, LABEL_MAX, Label, LabelField, Segment, TargetLabel,
};
pub use layer::{
    ANSWERS, Binding, ClientLayer, CountLabels, Echo, EditorCounts, EditorCountsTable,
    EditorTarget, EditorTargetTable, FIELD_PATHS, IdleMinutes, KEYS_TABLE, KeyError, KeyTables,
    KeyValue, LEADER_ENTRY, NONE, NotifyTable, Seen, SeenRules, Statusline, Tabs, TimeDividers,
    TimeDividersTable, WORLD_LAYOUTS_TABLE, check_fields, check_keys, drop_shadowed, key_tables,
    keyed_path, no_way_out, world_of_binding,
};
pub use names::{
    DEVICE_MAX, DeviceName, Kind, LayoutName, NameError, Os, SurfaceName, free_name, listed,
};
pub use player_name::{NameList, PLAYER_NAME_MAX, PlayerName, is_name_space};
pub use quote_text::{QUOTE_END_MAX, QUOTE_PREFIX_MAX, QuoteTextError, check_quote_text};
pub use reply_form::{REPLY_MAX, ReplyForm};
pub use report::report;
pub use ways::{Way, Ways};
pub use world_name::{
    BadWorldKey, BadWorldName, Choice, GameName, PART_MAX, PART_RULE, SaveTarget, WORLD_KEY_MAX,
    WORLDS_ALL, WORLDS_CURRENT, WorldKey, WorldName, WorldPattern, WorldPatterns, base_name,
    is_part, layout_for, save_target, worlds_value,
};
