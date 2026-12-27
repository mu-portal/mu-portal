//! The layers of a configuration directory of TOML files.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::world_name::{PART_RULE, WorldName, is_part};

use super::ResolvedWorld;
use super::builtin::BUILT_IN_TYPES;
use super::error::ConfigError;
use super::layer::{
    Layer, LayerFields, LayerFile, LayerKey, LayerOrigin, LayerSource, ScriptFile, Trust,
};
use super::parse::{LAYER_HIDDEN, parse};
use super::resolve::resolve;
use super::snapshot::{DirSnapshot, SCRIPTS_DIR, SnapEntry};

/// The layers of a configuration directory.
///
/// The directory holds `global.toml`, `types/<name>.toml`, `games/<game>.toml` and
/// `characters/<game>/<character>.toml`, and [`SERVER_FILE`] and the directory
/// [`CLIENTS_DIR`](super::CLIENTS_DIR) at the top, which hold no layer of a world.
/// The directory [`SCRIPTS_DIR`] holds the Lua scripts of the layers.
/// Any other file whose name ends in `.toml`, in any case, is an error. So is an entry that
/// cannot be read, such as a link to nothing.
/// A missing directory holds no layers.
#[derive(Clone, Debug)]
pub struct TomlDirSource {
    root: PathBuf,
}

impl TomlDirSource {
    /// The source of the directory `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl LayerSource for TomlDirSource {
    fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
        DirSnapshot::take(&self.root)?.layers()
    }
}

impl LayerSource for DirSnapshot {
    fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
        let entries: Vec<(&str, &SnapEntry)> = self.world_entries().collect();
        if let Some((path, text)) = entries.iter().find_map(|(path, entry)| match entry {
            SnapEntry::Error { text, .. } => Some((*path, text)),
            _ => None,
        }) {
            return Err(ConfigError::new(path, text.clone()));
        }
        let (scripts, files): (Vec<_>, Vec<_>) = entries
            .into_iter()
            .partition(|(path, _)| is_under_scripts(path));
        let keys = files
            .iter()
            .map(|(path, _)| key_of(path))
            .collect::<Result<Vec<_>, _>>()?;
        let mut layers = files
            .iter()
            .zip(keys)
            .map(|((path, entry), key)| layer(path, entry, key))
            .collect::<Result<Vec<_>, _>>()?;
        for (path, entry) in scripts {
            let (key, script) = script_of(path, entry).map_err(|bad| bad.error)?;
            add_script(&mut layers, key, script)?;
        }
        Ok(layers)
    }
}

/// Whether `path` is the directory of the scripts or under it.
fn is_under_scripts(path: &str) -> bool {
    path == SCRIPTS_DIR
        || path
            .strip_prefix(SCRIPTS_DIR)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Gives `script` to the layer `key` of `layers`. The global layer needs no file.
fn add_script(
    layers: &mut Vec<Layer>,
    key: LayerKey,
    script: ScriptFile,
) -> Result<(), ConfigError> {
    if let Some(layer) = layers.iter_mut().find(|layer| layer.key == key) {
        layer.fields.scripts.push(script);
        return Ok(());
    }
    if let LayerKey::Type(name) = &key
        && BUILT_IN_TYPES.iter().any(|built_in| built_in.name == name)
    {
        return Err(ConfigError::new(
            &script.path,
            format!("{name} is a built-in type, which takes no script file"),
        ));
    }
    if key != LayerKey::Global {
        return Err(ConfigError::new(
            &script.path,
            format!("the layer of the script has no file {}", file_of(&key)),
        ));
    }
    layers.push(Layer {
        key,
        origin: LayerOrigin::File(GLOBAL_FILE.to_owned()),
        trust: Trust::Owner,
        extends: None,
        fields: LayerFields {
            scripts: vec![script],
            ..LayerFields::default()
        },
    });
    Ok(())
}

/// The file of the layer `key`, relative to the configuration directory.
fn file_of(key: &LayerKey) -> String {
    match key {
        LayerKey::Global => GLOBAL_FILE.to_owned(),
        LayerKey::Type(name) | LayerKey::Plugin(name) => format!("types/{name}.toml"),
        LayerKey::Game(game) => format!("games/{game}.toml"),
        LayerKey::Character(world) => {
            format!(
                "{CHARACTERS_DIR}/{}/{}.toml",
                world.game(),
                world.character()
            )
        }
    }
}

/// Reads the file at `path` as the layer `key`.
fn layer(path: &str, entry: &SnapEntry, key: LayerKey) -> Result<Layer, ConfigError> {
    let origin = LayerOrigin::File(path.to_owned());
    let text = entry
        .text()
        .map_err(|reason| ConfigError::new(&origin, reason))?;
    let (extends, fields) = parse::<LayerFile>(&origin, text, LAYER_HIDDEN)?.split();
    match (&key, &extends) {
        (LayerKey::Game(_), None) => {
            return Err(ConfigError::field(
                &origin,
                "extends",
                "a game must name its type",
            ));
        }
        (LayerKey::Global | LayerKey::Character(_), Some(_)) => {
            return Err(ConfigError::field(
                &origin,
                "extends",
                "only a game or a type names a parent",
            ));
        }
        _ => {}
    }
    Ok(Layer {
        key,
        origin,
        trust: Trust::Owner,
        extends,
        fields,
    })
}

/// The file of the layer that each world takes.
const GLOBAL_FILE: &str = "global.toml";

/// The directory of the character files.
const CHARACTERS_DIR: &str = "characters";

/// The file of the server at the top of the directory. It holds no layer.
pub const SERVER_FILE: &str = "server.toml";

/// The name of the game whose file is at `path`, also a name outside the rule of a world name.
fn game_of(path: &str) -> Option<&str> {
    path.strip_prefix("games/")?.strip_suffix(".toml")
}

/// The layer that the file at `path` holds.
fn key_of(path: &str) -> Result<LayerKey, ConfigError> {
    let parts: Vec<&str> = path.split('/').collect();
    let stem = |file: &str| -> Result<String, ConfigError> {
        let stem = file.strip_suffix(".toml").unwrap_or(file);
        if is_part(stem) {
            Ok(stem.to_owned())
        } else {
            Err(ConfigError::new(path, format!("the name {PART_RULE}")))
        }
    };
    match parts.as_slice() {
        [file] if *file == GLOBAL_FILE => Ok(LayerKey::Global),
        [directory, file] if *directory == "types" => Ok(LayerKey::Type(stem(file)?)),
        [directory, file] if *directory == "games" => Ok(LayerKey::Game(stem(file)?)),
        [directory, game, file] if *directory == CHARACTERS_DIR => {
            let character = stem(file)?;
            let world: WorldName = format!("{game}/{character}")
                .parse()
                .map_err(|_| ConfigError::new(path, format!("the game {PART_RULE}")))?;
            Ok(LayerKey::Character(world))
        }
        _ => Err(ConfigError::new(
            path,
            "not a file of the configuration: global.toml, types/<name>.toml, \
             games/<game>.toml or characters/<game>/<character>.toml",
        )),
    }
}

/// The most characters of the name of a script.
const SCRIPT_NAME_MAX: usize = 64;

/// A script file that the configuration cannot take.
struct BadScript {
    /// The layer of the file, when its directory is the directory of a layer.
    layer: Option<LayerKey>,
    error: ConfigError,
}

/// The layer and the name of the Lua file at `path`.
fn script_key_of(path: &str) -> Result<(LayerKey, String), BadScript> {
    let parts: Vec<&str> = path.split('/').collect();
    let no_layer = || BadScript {
        layer: None,
        error: ConfigError::new(
            path,
            "not a script of a layer: scripts/global/<script>.lua, \
             scripts/types/<name>/<script>.lua, scripts/games/<game>/<script>.lua or \
             scripts/characters/<game>/<character>/<script>.lua",
        ),
    };
    let (key, file) = match parts.as_slice() {
        [_, "global", file] => (LayerKey::Global, *file),
        [_, "types", name, file] => (LayerKey::Type((*name).to_owned()), *file),
        [_, "games", game, file] => (LayerKey::Game((*game).to_owned()), *file),
        [_, "characters", game, character, file] => {
            let world = format!("{game}/{character}")
                .parse()
                .map_err(|_| no_layer())?;
            (LayerKey::Character(world), *file)
        }
        _ => return Err(no_layer()),
    };
    let is_name = |stem: &str| {
        (1..=SCRIPT_NAME_MAX).contains(&stem.len())
            && stem
                .bytes()
                .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
    };
    match file.strip_suffix(".lua") {
        Some(stem) if is_name(stem) => Ok((key, stem.to_owned())),
        _ => Err(BadScript {
            layer: Some(key),
            error: ConfigError::new(
                path,
                format!(
                    "the name of a script is 1 to {SCRIPT_NAME_MAX} characters from a to z, \
                     0 to 9, - and _, and then .lua"
                ),
            ),
        }),
    }
}

/// The layer and the script of the Lua file at `path`.
fn script_of(path: &str, entry: &SnapEntry) -> Result<(LayerKey, ScriptFile), BadScript> {
    let (key, name) = script_key_of(path)?;
    let text = match entry {
        SnapEntry::File(bytes) => bytes.clone(),
        other => {
            let reason = other.text().err().unwrap_or_default();
            return Err(BadScript {
                layer: Some(key),
                error: ConfigError::new(path, reason),
            });
        }
    };
    let script = ScriptFile {
        name,
        path: path.to_owned(),
        text,
    };
    Ok((key, script))
}

/// Layers that a caller already read.
struct ReadLayers(Vec<Layer>);

impl LayerSource for ReadLayers {
    fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
        Ok(self.0.clone())
    }
}

/// The worlds of a snapshot, each resolved on its own, so a bad file holds back only the worlds
/// that take values from it.
#[derive(Debug)]
pub struct WorldLoad<'a> {
    snapshot: &'a DirSnapshot,
    worlds: Vec<ResolvedWorld>,
    errors: Vec<ConfigError>,
    bad_global: bool,
}

impl<'a> WorldLoad<'a> {
    /// Loads the worlds of `snapshot`. It reports each entry that cannot be read, each stray file
    /// and each name outside the rule of a world name, and parses each world file once. It resolves
    /// the shared files without a character, drops each one that fails, and resolves the next one.
    /// Then it resolves each character on its own with the good shared files. A character of a bad
    /// game gives no error of its own. A bad `global.toml` gives no world.
    #[must_use]
    pub fn of(snapshot: &'a DirSnapshot) -> Self {
        let mut errors: BTreeMap<String, ConfigError> = BTreeMap::new();
        let mut add = |error: ConfigError| {
            errors.entry(error.path().to_owned()).or_insert(error);
        };
        let mut layers = Vec::new();
        let mut bad_games = BTreeSet::new();
        let mut scripts = Vec::new();
        // The layers that did not read, or that hold a bad script. A script of such a layer
        // gives no error of its own.
        let mut bad_layers: Vec<LayerKey> = Vec::new();
        // A bad script of the global layer, or an entry under the directory of the scripts
        // that cannot be read, holds each world as a bad `global.toml` does.
        let mut bad_global = false;
        for (path, entry) in snapshot.world_entries() {
            if is_under_scripts(path) {
                match entry {
                    SnapEntry::Error { text, .. } => {
                        bad_global = true;
                        add(ConfigError::new(path, text.clone()));
                    }
                    _ => scripts.push((path, entry)),
                }
                continue;
            }
            let read = match entry {
                SnapEntry::Error { text, .. } => Err(ConfigError::new(path, text.clone())),
                _ => key_of(path).and_then(|key| layer(path, entry, key)),
            };
            match read {
                Ok(layer) => layers.push(layer),
                Err(error) => {
                    bad_games.extend(game_of(path).map(str::to_owned));
                    bad_layers.extend(key_of(path).ok());
                    add(error);
                }
            }
        }
        for (path, entry) in scripts {
            let bad = match script_of(path, entry) {
                Ok((key, _)) if bad_layers.contains(&key) => continue,
                Ok((key, script)) => match add_script(&mut layers, key, script) {
                    Ok(()) => continue,
                    // The script has no layer, so it is the error of no world.
                    Err(error) => BadScript { layer: None, error },
                },
                Err(bad) => bad,
            };
            match &bad.layer {
                Some(LayerKey::Global) => bad_global = true,
                Some(LayerKey::Game(game)) => {
                    bad_games.insert(game.clone());
                }
                _ => {}
            }
            if let Some(key) = bad.layer {
                layers.retain(|layer| layer.key != key);
                bad_layers.push(key);
            }
            add(bad.error);
        }
        let (characters, mut shared): (Vec<Layer>, Vec<Layer>) = layers
            .into_iter()
            .partition(|layer| matches!(layer.key, LayerKey::Character(_)));
        while let Err(error) = resolve(&[&ReadLayers(shared.clone())]) {
            let Some(place) = shared
                .iter()
                .position(|layer| layer.origin.to_string() == error.path())
            else {
                add(error);
                break;
            };
            if let LayerKey::Game(game) = &shared.remove(place).key {
                bad_games.insert(game.clone());
            }
            add(error);
        }
        let mut worlds = Vec::new();
        for character in characters {
            if let LayerKey::Character(world) = &character.key
                && bad_games.contains(world.game())
            {
                continue;
            }
            let mut set = shared.clone();
            set.push(character);
            match resolve(&[&ReadLayers(set)]) {
                Ok(resolved) => worlds.extend(resolved),
                Err(error) => add(error),
            }
        }
        let bad_global = bad_global || errors.contains_key(GLOBAL_FILE);
        if bad_global {
            worlds.clear();
        }
        worlds.sort_by(|a, b| a.name.cmp(&b.name));
        Self {
            snapshot,
            worlds,
            errors: errors.into_values().collect(),
            bad_global,
        }
    }

    /// The good worlds, in the order of their names.
    #[must_use]
    pub fn worlds(&self) -> &[ResolvedWorld] {
        &self.worlds
    }

    /// Every error of the world files, at most one for each path, in the order of the paths.
    #[must_use]
    pub fn errors(&self) -> &[ConfigError] {
        &self.errors
    }

    /// Whether a world with the name `name` stays as it is, because [`WorldLoad::worlds`] does not
    /// hold it and the directory does not show that it is gone: `global.toml` is bad, its
    /// character file is there, or a directory above that file cannot be read.
    #[must_use]
    pub fn keeps(&self, name: &WorldName) -> bool {
        if self
            .worlds
            .binary_search_by(|world| world.name.cmp(name))
            .is_ok()
        {
            return false;
        }
        let game = format!("{CHARACTERS_DIR}/{}", name.game());
        let file = format!("{game}/{}.toml", name.character());
        self.bad_global
            || self.snapshot.get(&file).is_some()
            || [CHARACTERS_DIR, &game]
                .iter()
                .any(|above| matches!(self.snapshot.get(above), Some(SnapEntry::Error { .. })))
    }
}
