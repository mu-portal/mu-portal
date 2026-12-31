//! The resolver: it builds the chain of each world, merges the fields with `figment2`,
//! accumulates the rules, the scripts and the scene commands, and checks the result.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use crate::framer::Charset;
use crate::rules::Rules;
use crate::secret::SecretRef;
use crate::tls::FingerprintError;
use crate::world_name::WorldName;

use super::builtin::built_in_layers;
use super::check::{SERVER_SECRET, check_first_wait, check_layer};
use super::error::ConfigError;
use super::layer::{
    AntiIdleFields, DisableFields, EscapeFields, IcFields, ImagesFields, KeepaliveFields, Layer,
    LayerFields, LayerKey, LayerOrigin, LayerSource, LoginFields, NamesFields, QuoteFields,
    ReconnectFields, TlsFields, WhoFields,
};
use super::merge::merge_layers;
use super::{
    AntiIdle, Backoff, Entry, Ic, Keepalive, KeepaliveMode, LineBreak, Login, MatchKib, Names,
    QuitPattern, Quote, Reconnect, ReconnectMode, ResolvedWorld, Script, TlsSettings,
    WorldDefaults,
};

/// The paths of the fields that a resolved world can have, in the order of `mu world show`. A
/// field of [`LayerFields`] that is not here gets no source.
pub const FIELD_PATHS: &[&str] = &[
    "host",
    "port",
    "autoconnect",
    "charset",
    "columns",
    "rows",
    "line_break",
    "quit_pattern",
    "match_kib",
    "tls.enabled",
    "tls.pin",
    "login.template",
    "login.name",
    "login.secret",
    "keepalive.mode",
    "keepalive.seconds",
    "anti_idle.mode",
    "anti_idle.command",
    "anti_idle.seconds",
    "reconnect.mode",
    "reconnect.initial",
    "reconnect.max",
    "reconnect.attempts",
    "reconnect.secret_factor",
    "reconnect.secret_max",
    "names.commands",
    "names.patterns",
    "names.who.command",
    "names.who.first",
    "names.who.row",
    "names.who.last",
    "names.who.auto",
    "names.reply",
    "names.pages",
    "images.mode",
    "quote.prefix",
    "quote.escape",
    "quote.max_bytes",
    "quote.wait_ms",
    "quote.header",
    "quote.footer",
    "quote.exclude",
    IC_COMMANDS,
    "ic.answer_ms",
    "ic.login_ms",
];

/// The field of the scene commands, whose lists add up over the layers.
const IC_COMMANDS: &str = "ic.commands";

/// The field of the names of the rules that a layer disables.
const DISABLE_RULES: &str = "disable.rules";

/// The field of the names of the scripts that a layer disables.
const DISABLE_SCRIPTS: &str = "disable.scripts";

/// Resolves each world of the layers of `sources`, in the order of their names.
///
/// The resolver reads no secret.
///
/// # Errors
///
/// The first error of a layer, a chain, the merge or a world. It names the file or the world,
/// and the field.
pub fn resolve(sources: &[&dyn LayerSource]) -> Result<Vec<ResolvedWorld>, ConfigError> {
    resolve_with_global(sources).map(|(worlds, _)| worlds)
}

/// What the global layer alone gives. With no global layer, it is empty.
#[derive(Clone, Debug, Default)]
pub struct GlobalLayer {
    /// The line rules.
    pub rules: Rules,
    /// The scripts, in the byte order of their file names.
    pub scripts: Vec<Script>,
    /// The table `quote`. A field that the global layer does not set has its default.
    pub quote: Quote,
}

/// Resolves each world as [`resolve`] does, and also gives the line rules, the scripts and the
/// quote values of the global layer alone.
///
/// # Errors
///
/// The errors of [`resolve`].
pub fn resolve_with_global(
    sources: &[&dyn LayerSource],
) -> Result<(Vec<ResolvedWorld>, GlobalLayer), ConfigError> {
    let mut layers = Vec::new();
    for source in sources {
        layers.extend(source.layers()?);
    }
    resolve_layers(&layers, built_in_layers()?)
}

/// Resolves each world of `layers` with the built-in types `built_in`.
fn resolve_layers(
    layers: &[Layer],
    built_in: &[Layer],
) -> Result<(Vec<ResolvedWorld>, GlobalLayer), ConfigError> {
    for layer in layers {
        check_layer(layer)?;
    }
    for layer in layers {
        if let LayerKey::Type(name) = &layer.key
            && built_in.iter().any(|built| built.key == layer.key)
        {
            return Err(ConfigError::new(
                &layer.origin,
                format!("{name} is the name of a built-in type"),
            ));
        }
    }
    let index = Index::new(layers, built_in);
    if let Some(global) = index.global {
        check_global_disable(global, built_in)?;
    }
    for layer in layers {
        if matches!(layer.key, LayerKey::Game(_) | LayerKey::Type(_)) {
            index.types_of(layer)?;
        }
    }
    let mut worlds = Vec::new();
    for layer in layers {
        if let LayerKey::Character(name) = &layer.key {
            let chain = index.chain(name, layer)?;
            worlds.push(world(name.clone(), &chain)?);
        }
    }
    worlds.sort_by(|a, b| a.name.cmp(&b.name));
    let global: Vec<&Layer> = index.global.into_iter().collect();
    let quote = match index
        .global
        .and_then(|layer| Some((layer, layer.fields.quote.as_ref()?)))
    {
        Some((layer, fields)) => {
            Quote::new(fields).map_err(|error| ConfigError::of_field(&layer.origin, &error))?
        }
        None => Quote::default(),
    };
    let global = GlobalLayer {
        rules: Rules::new(accumulate_rules(&global)?)?,
        scripts: accumulate_scripts(&global)?,
        quote,
    };
    Ok((worlds, global))
}

/// The layers by what they configure.
struct Index<'a> {
    global: Option<&'a Layer>,
    types: BTreeMap<&'a str, &'a Layer>,
    games: BTreeMap<&'a str, &'a Layer>,
    plugins: Vec<&'a Layer>,
}

impl<'a> Index<'a> {
    fn new(layers: &'a [Layer], built_in: &'a [Layer]) -> Self {
        let mut index = Self {
            global: None,
            types: BTreeMap::new(),
            games: BTreeMap::new(),
            plugins: Vec::new(),
        };
        for layer in built_in.iter().chain(layers) {
            match &layer.key {
                LayerKey::Global => index.global = Some(layer),
                LayerKey::Type(name) => {
                    index.types.insert(name, layer);
                }
                LayerKey::Game(name) => {
                    index.games.insert(name, layer);
                }
                LayerKey::Plugin(_) => index.plugins.push(layer),
                LayerKey::Character(_) => {}
            }
        }
        index
    }

    /// The types that `layer` extends, from the most specific to the most general.
    fn types_of(&self, layer: &'a Layer) -> Result<Vec<&'a Layer>, ConfigError> {
        let mut seen: Vec<&Layer> = Vec::new();
        if matches!(layer.key, LayerKey::Type(_)) {
            seen.push(layer);
        }
        let mut current = layer;
        while let Some(name) = &current.extends {
            let Some(&parent) = self.types.get(name.as_str()) else {
                return Err(ConfigError::field(
                    &current.origin,
                    "extends",
                    format!("{name} is neither a built-in type nor a file in types/"),
                ));
            };
            if let Some(start) = seen.iter().position(|type_| type_.key == parent.key) {
                let files: Vec<String> = seen[start..]
                    .iter()
                    .map(|type_| type_.origin.to_string())
                    .collect();
                return Err(ConfigError::field(
                    &parent.origin,
                    "extends",
                    format!("the types make a loop: {}", files.join(", ")),
                ));
            }
            seen.push(parent);
            current = parent;
        }
        if matches!(layer.key, LayerKey::Type(_)) {
            seen.remove(0);
        }
        Ok(seen)
    }

    /// The layers of the world `world`, from the most general to the character.
    fn chain(
        &self,
        world: &WorldName,
        character: &'a Layer,
    ) -> Result<Vec<&'a Layer>, ConfigError> {
        let game = self.games.get(world.game()).ok_or_else(|| {
            ConfigError::new(
                &character.origin,
                format!("the game has no file games/{}.toml", world.game()),
            )
        })?;
        let mut chain: Vec<&Layer> = self.global.into_iter().collect();
        chain.extend(self.types_of(game)?.into_iter().rev());
        chain.push(game);
        chain.extend(&self.plugins);
        chain.push(character);
        Ok(chain)
    }
}

/// The TLS of the world `world`. A pin turns TLS on when no layer sets `tls.enabled`, so a pin
/// never goes with a plain TCP connection that sends the password in clear text. The source
/// of `tls.enabled` is then the source of the pin, and the server logs a warning.
fn tls(
    world: &WorldName,
    fields: TlsFields,
    sources: &mut BTreeMap<String, LayerOrigin>,
) -> Result<TlsSettings, ConfigError> {
    let pin =
        fields
            .pin
            .map(|pin| pin.parse())
            .transpose()
            .map_err(|error: FingerprintError| {
                ConfigError::field(world, "tls.pin", error.to_string())
            })?;
    let enabled = fields.enabled.unwrap_or(WorldDefaults::default().tls);
    if pin.is_some() && !enabled {
        let set_by = sources
            .get("tls.enabled")
            .filter(|origin| **origin != LayerOrigin::Default);
        if let Some(origin) = set_by {
            return Err(ConfigError::field(
                world,
                "tls.pin",
                format!("needs TLS, but {origin} sets tls.enabled = false"),
            ));
        }
        tracing::warn!("{world}: the pin turns TLS on. Add `enabled = true` to the table `tls`.");
        if let Some(origin) = sources.get("tls.pin").cloned() {
            sources.insert("tls.enabled".to_owned(), origin);
        }
    }
    Ok(if enabled || pin.is_some() {
        TlsSettings::On { pin }
    } else {
        TlsSettings::Off
    })
}

/// The layer of the defaults.
fn defaults() -> LayerFields {
    let defaults = WorldDefaults::default();
    LayerFields {
        tls: Some(TlsFields {
            enabled: Some(defaults.tls),
            pin: None,
        }),
        charset: Some(defaults.charset.name().to_owned()),
        columns: Some(defaults.columns),
        rows: Some(defaults.rows),
        match_kib: Some(defaults.match_kib.kib()),
        login: Some(LoginFields {
            template: Some(defaults.login_template.to_owned()),
            ..LoginFields::default()
        }),
        autoconnect: Some(defaults.autoconnect),
        keepalive: Some(KeepaliveFields {
            mode: Some(defaults.keepalive_mode),
            seconds: Some(defaults.keepalive_seconds),
        }),
        anti_idle: Some(AntiIdleFields {
            mode: Some(defaults.anti_idle_mode),
            seconds: Some(defaults.anti_idle_seconds),
            command: None,
        }),
        reconnect: Some(ReconnectFields {
            mode: Some(ReconnectMode::Backoff),
            initial: Some(defaults.reconnect.initial()),
            max: Some(defaults.reconnect.max()),
            attempts: Some(defaults.reconnect.attempts()),
            secret_factor: Some(defaults.reconnect.secret_factor()),
            secret_max: Some(defaults.reconnect.secret_max()),
        }),
        names: Some(NamesFields {
            commands: Some(Vec::new()),
            patterns: Some(Vec::new()),
            reply: Some(String::new()),
            pages: Some(Vec::new()),
            who: Some(WhoFields {
                auto: Some(true),
                ..WhoFields::default()
            }),
        }),
        images: Some(ImagesFields {
            mode: Some(defaults.images_mode),
        }),
        quote: Some(QuoteFields {
            prefix: Some(String::new()),
            escape: Some(EscapeFields::default()),
            max_bytes: Some(0),
            wait_ms: Some(Quote::DEFAULT_WAIT_MS),
            header: Some(String::new()),
            footer: Some(String::new()),
            exclude: Some(Vec::new()),
        }),
        ic: Some(IcFields {
            commands: None,
            answer_ms: Some(Ic::DEFAULT_ANSWER_MS),
            login_ms: Some(Ic::DEFAULT_LOGIN_MS),
        }),
        ..LayerFields::default()
    }
}

/// Merges `chain` into the world `world`.
fn world(world: WorldName, chain: &[&Layer]) -> Result<ResolvedWorld, ConfigError> {
    let defaults = defaults();
    let mut origins = vec![LayerOrigin::Default];
    let mut layers = vec![&defaults];
    for layer in chain {
        origins.push(layer.origin.clone());
        layers.push(&layer.fields);
    }
    let paths: Vec<String> = FIELD_PATHS.iter().map(|path| (*path).to_owned()).collect();
    let (merged, places) =
        merge_layers(&layers, &paths).map_err(|error| ConfigError::new(&world, error))?;
    let mut sources: BTreeMap<String, LayerOrigin> = places
        .into_iter()
        .filter_map(|(path, place)| origins.get(place).map(|origin| (path, origin.clone())))
        .collect();
    let (scene_commands, origin) = accumulate_scene_commands(chain);
    sources.insert(IC_COMMANDS.to_owned(), origin);
    let rules = accumulate_rules(chain)?;
    let scripts = accumulate_scripts(chain)?;
    // The chain goes from the most general layer to the character.
    let types = chain
        .iter()
        .rev()
        .filter_map(|layer| match &layer.key {
            LayerKey::Type(name) => Some(name.clone()),
            _ => None,
        })
        .collect();
    let merged_ic = merged.ic.clone().unwrap_or_default();
    let ic = Ic::of_layers(scene_commands, merged_ic.answer_ms, merged_ic.login_ms);
    finish(world, merged, sources, ic, rules, scripts, types)
}

/// The rank of the layer at `place` of `chain` in the run order of the scripts. The character
/// is first, then a plugin, the game and the global layer. The types are last, from the type
/// of the game to the last type of its chain.
fn rank(chain: &[&Layer], place: usize) -> usize {
    match &chain[place].key {
        LayerKey::Character(_) => 0,
        LayerKey::Plugin(_) => 1,
        LayerKey::Game(_) => 2,
        LayerKey::Global => 3,
        // The types are in the chain from the last type to the type of the game.
        LayerKey::Type(_) => {
            let after = chain[place..]
                .iter()
                .filter(|layer| matches!(layer.key, LayerKey::Type(_)))
                .count();
            3 + after
        }
    }
}

/// Removes the inherited entries of `names`, which `layer` lists in the field `field`. The global
/// layer disables the entries of `off`.
fn remove<T>(
    items: &mut Vec<T>,
    name_of: fn(&T) -> &str,
    layer: &Layer,
    field: &str,
    names: &[String],
    off: &[String],
) -> Result<(), ConfigError> {
    for name in names {
        let Some(place) = items.iter().position(|item| name_of(item) == name) else {
            let reason = if off.contains(name) {
                ", because global.toml disables it"
            } else {
                ""
            };
            return Err(ConfigError::field(
                &layer.origin,
                field,
                format!("{name} names no inherited entry of this kind{reason}"),
            ));
        };
        items.remove(place);
    }
    Ok(())
}

/// What the global layer of `chain` disables in the built-in types.
fn global_disable(chain: &[&Layer]) -> DisableFields {
    chain
        .iter()
        .find(|layer| layer.key == LayerKey::Global)
        .map_or_default(|layer| layer.fields.disable.clone())
}

/// Checks that some type of `built_in` holds each name that the layer `global` disables. The
/// global layer inherits nothing, so its lists name the entries of those types.
fn check_global_disable(global: &Layer, built_in: &[Layer]) -> Result<(), ConfigError> {
    let disable = &global.fields.disable;
    let unknown = |field: &str, name: &str| {
        ConfigError::field(
            &global.origin,
            field,
            format!("no built-in type has an entry of this kind with the name {name}"),
        )
    };
    for name in &disable.rules {
        if !built_in
            .iter()
            .any(|layer| layer.fields.rules.contains_key(name))
        {
            return Err(unknown(DISABLE_RULES, name));
        }
    }
    for name in &disable.scripts {
        if !built_in.iter().any(|layer| {
            layer
                .fields
                .scripts
                .iter()
                .any(|script| script.name == *name)
        }) {
            return Err(unknown(DISABLE_SCRIPTS, name));
        }
    }
    Ok(())
}

/// The place of the rules of `layer`, the layer at `place` of its chain, in the order of the
/// check. The smallest one is first: the character, a plugin, the game, the user types and the
/// global layer, and then the built-in types. So the order is the reverse of the merge order,
/// but the built-in types are last. Their merge place is after the global layer, because a
/// global default must not override a quirk.
fn check_place(layer: &Layer, place: usize) -> (bool, Reverse<usize>) {
    (is_built_in(layer), Reverse(place))
}

/// The scene commands of `chain`, from the most general layer to the character, and the source of
/// the list: each layer that gave an item. An item that an earlier layer has in any case counts
/// one time.
fn accumulate_scene_commands(chain: &[&Layer]) -> (Vec<String>, LayerOrigin) {
    let mut commands: Vec<String> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut origins: Vec<LayerOrigin> = Vec::new();
    for layer in chain {
        let own = layer.fields.ic.as_ref().and_then(|ic| ic.commands.as_ref());
        let before = commands.len();
        for command in own.into_iter().flatten() {
            if seen.insert(command.to_lowercase()) {
                commands.push(command.clone());
            }
        }
        if commands.len() > before {
            origins.push(layer.origin.clone());
        }
    }
    let origin = match origins.len() {
        0 => LayerOrigin::Default,
        1 => origins.remove(0),
        _ => LayerOrigin::Several(origins),
    };
    (commands, origin)
}

/// The rules of `chain` in the order of the check. The rules of one layer keep the order of
/// its file. Of two rules with one name, the rule that is first in the order of the check stays.
fn accumulate_rules(chain: &[&Layer]) -> Result<Vec<Entry>, ConfigError> {
    let off = global_disable(chain).rules;
    let mut rules: Vec<((bool, Reverse<usize>), Entry)> = Vec::new();
    for (place, layer) in chain.iter().enumerate() {
        let check_place = check_place(layer, place);
        let fields = &layer.fields;
        if layer.key != LayerKey::Global {
            remove(
                &mut rules,
                |(_, rule)| &rule.name,
                layer,
                DISABLE_RULES,
                &fields.disable.rules,
                &off,
            )?;
        }
        for (name, rule) in &fields.rules {
            if is_built_in(layer) && off.contains(name) {
                continue;
            }
            let table = rule.as_table().ok_or_else(|| {
                ConfigError::field(&layer.origin, format!("rules.{name}"), "must be a table")
            })?;
            let entry = Entry {
                name: name.clone(),
                table: table.clone(),
                origin: layer.origin.clone(),
            };
            if let Some(old) = rules.iter().position(|(_, old)| old.name == entry.name) {
                if rules[old].0 < check_place {
                    continue;
                }
                rules.remove(old);
            }
            rules.push((check_place, entry));
        }
    }
    rules.sort_by_key(|(check_place, _)| *check_place);
    Ok(rules.into_iter().map(|(_, rule)| rule).collect())
}

/// The scripts of `chain` in their run order.
fn accumulate_scripts(chain: &[&Layer]) -> Result<Vec<Script>, ConfigError> {
    let off = global_disable(chain).scripts;
    // Each script has the rank of the layer that first held its place.
    let mut scripts: Vec<(usize, Script)> = Vec::new();
    for (place, layer) in chain.iter().enumerate() {
        let fields = &layer.fields;
        if layer.key != LayerKey::Global {
            remove(
                &mut scripts,
                |(_, script)| &script.name,
                layer,
                DISABLE_SCRIPTS,
                &fields.disable.scripts,
                &off,
            )?;
        }
        for file in &fields.scripts {
            if is_built_in(layer) && off.contains(&file.name) {
                continue;
            }
            let script = Script {
                name: file.name.clone(),
                origin: match &layer.origin {
                    LayerOrigin::File(_) => LayerOrigin::File(file.path.clone()),
                    origin => origin.clone(),
                },
                text: file.text.clone(),
            };
            match scripts.iter_mut().find(|(_, old)| old.name == script.name) {
                Some((_, old)) => *old = script,
                None => scripts.push((rank(chain, place), script)),
            }
        }
    }
    // The file name is the name and then `.lua`, so `a-x` is before `a`.
    let name = |script: &Script| format!("{}.lua", script.name).into_bytes();
    scripts
        .sort_by(|(a_rank, a), (b_rank, b)| a_rank.cmp(b_rank).then_with(|| name(a).cmp(&name(b))));
    Ok(scripts.into_iter().map(|(_, script)| script).collect())
}

/// Whether `layer` is a built-in type.
fn is_built_in(layer: &Layer) -> bool {
    matches!(layer.origin, LayerOrigin::BuiltIn(_))
}

/// The quit pattern of the world `world`. An empty text turns the pattern of an earlier layer off.
fn quit_pattern(world: &WorldName, text: Option<&str>) -> Result<Option<QuitPattern>, ConfigError> {
    text.filter(|text| !text.is_empty())
        .map(QuitPattern::new)
        .transpose()
        .map_err(|error| ConfigError::of_field(world, &error))
}

/// Checks the merged fields of the world `world`, and builds the world.
fn finish(
    world: WorldName,
    merged: LayerFields,
    sources: BTreeMap<String, LayerOrigin>,
    ic: Ic,
    rules: Vec<Entry>,
    scripts: Vec<Script>,
    types: Vec<String>,
) -> Result<ResolvedWorld, ConfigError> {
    let missing = |field: &str| ConfigError::field(&world, field, "no layer sets it");
    let host = merged
        .host
        .filter(|host| !host.is_empty())
        .ok_or_else(|| missing("host"))?;
    let port = merged.port.ok_or_else(|| missing("port"))?;
    let charset = merged
        .charset
        .as_deref()
        .and_then(Charset::from_name)
        .ok_or_else(|| missing("charset"))?;
    let line_break = merged
        .line_break
        .map(LineBreak::new)
        .transpose()
        .map_err(|error| ConfigError::of_field(&world, &error))?;
    let quit_pattern = quit_pattern(&world, merged.quit_pattern.as_deref())?;
    let defaults = WorldDefaults::default();
    let match_kib = merged
        .match_kib
        .map(MatchKib::new)
        .transpose()
        .map_err(|error| ConfigError::of_field(&world, &error))?
        .unwrap_or(defaults.match_kib);
    let login = merged.login.unwrap_or_default();
    let login = match (login.name, login.secret) {
        (Some(name), Some(secret)) => {
            let template = login.template.ok_or_else(|| missing("login.template"))?;
            let secret = secret.parse::<SecretRef>().map_err(|_| {
                ConfigError::field(&world, "login.secret", "is not a secret reference")
            })?;
            if secret.is_of_the_server() {
                return Err(ConfigError::field(&world, "login.secret", SERVER_SECRET));
            }
            Some(
                Login::new(template, name, secret)
                    .map_err(|error| ConfigError::of_field(&world, &error))?,
            )
        }
        (Some(_), None) => return Err(missing("login.secret")),
        (None, Some(_)) => return Err(missing("login.name")),
        (None, None) => None,
    };
    let keepalive_fields = merged.keepalive.unwrap_or_default();
    let keepalive = keepalive(&world, &keepalive_fields)?;
    let anti_idle = anti_idle(&world, merged.anti_idle.unwrap_or_default())?;
    let reconnect = reconnect(&world, &merged.reconnect.unwrap_or_default())?;
    let names = merged.names.unwrap_or_default();
    let names = Names::new(
        names.commands.unwrap_or_default(),
        &names.patterns.unwrap_or_default(),
        &names.who.unwrap_or_default(),
    )
    .and_then(|found| {
        found.with_pages(
            names.reply.as_deref().unwrap_or_default(),
            &names.pages.unwrap_or_default(),
        )
    })
    .map_err(|error| ConfigError::of_field(&world, &error))?;
    let quote = Quote::new(&merged.quote.unwrap_or_default())
        .map_err(|error| ConfigError::of_field(&world, &error))?;
    let mut sources = sources;
    let tls = tls(&world, merged.tls.unwrap_or_default(), &mut sources)?;
    if login.is_none() {
        sources.retain(|path, _| !path.starts_with("login."));
    }
    if names.who().is_none() {
        sources.retain(|path, _| !path.starts_with("names.who."));
    }
    let rules = Rules::new(rules)?;
    Ok(ResolvedWorld {
        name: world,
        host,
        port,
        tls,
        autoconnect: merged.autoconnect.unwrap_or(defaults.autoconnect),
        charset,
        columns: merged.columns.unwrap_or(defaults.columns),
        rows: merged.rows.unwrap_or(defaults.rows),
        match_kib,
        line_break,
        quit_pattern,
        login,
        keepalive,
        anti_idle,
        reconnect,
        names,
        images: merged
            .images
            .and_then(|images| images.mode)
            .unwrap_or(defaults.images_mode),
        quote,
        ic,
        rules,
        scripts,
        types,
        sources,
    })
}

/// The keepalive of the world `world` from its merged table. The mode `off` has no keepalive.
fn keepalive(
    world: &WorldName,
    fields: &KeepaliveFields,
) -> Result<Option<Keepalive>, ConfigError> {
    if fields.mode == Some(KeepaliveMode::Off) {
        return Ok(None);
    }
    let seconds = fields
        .seconds
        .unwrap_or(WorldDefaults::default().keepalive_seconds);
    Keepalive::new(seconds)
        .map(Some)
        .map_err(|error| ConfigError::of_field(world, &error))
}

/// The anti-idle line of the world `world` from its merged table. The mode `idle` needs a command.
fn anti_idle(world: &WorldName, fields: AntiIdleFields) -> Result<AntiIdle, ConfigError> {
    let defaults = WorldDefaults::default();
    AntiIdle::new(
        fields.mode.unwrap_or(defaults.anti_idle_mode),
        fields.command,
        fields.seconds.unwrap_or(defaults.anti_idle_seconds),
    )
    .map_err(|error| ConfigError::of_field(world, &error))
}

/// The reconnect of the world `world` from its merged table.
fn reconnect(world: &WorldName, fields: &ReconnectFields) -> Result<Reconnect, ConfigError> {
    let defaults = WorldDefaults::default().reconnect;
    let initial = fields.initial.unwrap_or(defaults.initial());
    let max = fields.max.unwrap_or(defaults.max());
    // The rule holds for the merged values whatever the mode.
    check_first_wait(initial, max).map_err(|error| ConfigError::of_field(world, &error))?;
    if fields.mode == Some(ReconnectMode::Off) {
        return Ok(Reconnect::Off);
    }
    Backoff::new(initial, max, fields.attempts.unwrap_or(defaults.attempts()))
        .and_then(|backoff| {
            backoff.with_secret(
                fields.secret_factor.unwrap_or(defaults.secret_factor()),
                fields.secret_max.unwrap_or(defaults.secret_max()),
            )
        })
        .map(Reconnect::Backoff)
        .map_err(|error| ConfigError::of_field(world, &error))
}

#[cfg(test)]
mod tests {
    use figment2::Figment;
    use figment2::providers::Serialized;
    use proptest::prelude::*;

    use super::*;
    use crate::world::layer::{LayerKey, ScriptFile, Trust};

    /// The paths of `fields` that a figment of it holds.
    fn keys(fields: &LayerFields) -> Vec<&'static str> {
        let figment = Figment::from(Serialized::defaults(fields));
        FIELD_PATHS
            .iter()
            .copied()
            .filter(|path| figment.find_value(path).is_ok())
            .collect()
    }

    #[test]
    fn empty_layer_gives_figment_no_keys() {
        assert_eq!(keys(&LayerFields::default()), Vec::<&str>::new());
    }

    #[test]
    fn each_nested_field_alone_gives_one_key() {
        let text = || Some("x".to_owned());
        let login = |login: LoginFields| LayerFields {
            login: Some(login),
            ..LayerFields::default()
        };
        let keepalive = |keepalive: KeepaliveFields| LayerFields {
            keepalive: Some(keepalive),
            ..LayerFields::default()
        };
        let anti_idle = |anti_idle: AntiIdleFields| LayerFields {
            anti_idle: Some(anti_idle),
            ..LayerFields::default()
        };
        let cases = [
            (
                "login.template",
                login(LoginFields {
                    template: text(),
                    ..LoginFields::default()
                }),
            ),
            (
                "login.name",
                login(LoginFields {
                    name: text(),
                    ..LoginFields::default()
                }),
            ),
            (
                "login.secret",
                login(LoginFields {
                    secret: text(),
                    ..LoginFields::default()
                }),
            ),
            (
                "anti_idle.command",
                anti_idle(AntiIdleFields {
                    command: text(),
                    ..AntiIdleFields::default()
                }),
            ),
            (
                "anti_idle.seconds",
                anti_idle(AntiIdleFields {
                    seconds: Some(600),
                    ..AntiIdleFields::default()
                }),
            ),
            (
                "keepalive.seconds",
                keepalive(KeepaliveFields {
                    seconds: Some(60),
                    ..KeepaliveFields::default()
                }),
            ),
        ];
        for (path, fields) in cases {
            assert_eq!(keys(&fields), [path], "{path}");
        }
    }

    /// The names of one kind in one layer of the model: the ones that it disables, and the ones
    /// that it holds, in the order of the file.
    #[derive(Clone, Debug)]
    struct Names {
        disable: Vec<&'static str>,
        held: Vec<&'static str>,
    }

    /// One layer of the model.
    #[derive(Clone, Debug)]
    struct Step {
        rules: Names,
        scripts: Names,
    }

    fn model_names() -> impl Strategy<Value = Names> {
        let names = ["a", "b", "c", "d"];
        let disable = prop_oneof![
            3 => Just(Vec::new()),
            1 => prop::sample::select(names.to_vec()).prop_map(|name| vec![name]),
        ];
        let held = prop::sample::subsequence(names.to_vec(), 0..=3).prop_shuffle();
        (disable, held).prop_map(|(disable, held)| Names { disable, held })
    }

    /// From `least` to `most` layers of the model.
    fn steps(least: usize, most: usize) -> impl Strategy<Value = Vec<Step>> {
        let step =
            (model_names(), model_names()).prop_map(|(rules, scripts)| Step { rules, scripts });
        prop::collection::vec(step, least..=most)
    }

    /// The layer `key` with the entries of `step`. The origin of its scripts is
    /// `<origin>/<name>.lua`, or the origin alone for a built-in type.
    fn layer(key: LayerKey, origin: LayerOrigin, step: &Step) -> Layer {
        let directory = origin.to_string();
        let own = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        Layer {
            key,
            origin,
            trust: Trust::Owner,
            extends: None,
            fields: LayerFields {
                rules: rule_tables(&step.rules.held),
                scripts: script_files(&directory, &step.scripts.held),
                disable: DisableFields {
                    rules: own(&step.rules.disable),
                    scripts: own(&step.scripts.disable),
                },
                ..LayerFields::default()
            },
        }
    }

    /// An empty rule for each name of `names`.
    fn rule_tables(names: &[impl AsRef<str>]) -> toml::Table {
        names
            .iter()
            .map(|name| (name.as_ref().to_owned(), toml::Table::new().into()))
            .collect()
    }

    /// An empty script in `directory` for each name of `names`.
    fn script_files(directory: &str, names: &[impl AsRef<str>]) -> Vec<ScriptFile> {
        names
            .iter()
            .map(|name| ScriptFile {
                name: name.as_ref().to_owned(),
                path: format!("{directory}/{}.lua", name.as_ref()),
                text: Vec::new(),
            })
            .collect()
    }

    /// The places of the layers that hold each name since its last disable, in the merge order.
    /// The first layer is the global one, and the next `built_in` layers are built-in types. A
    /// name that a layer disables and no earlier layer holds gives `None`.
    fn holders(layers: &[&Names], built_in: usize) -> Option<BTreeMap<&'static str, Vec<usize>>> {
        let mut held: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (place, layer) in layers.iter().enumerate() {
            let is_built_in = (1..=built_in).contains(&place);
            if place > 0 {
                for name in &layer.disable {
                    held.remove(name)?;
                }
            }
            for name in &layer.held {
                if !(is_built_in && layers[0].disable.contains(name)) {
                    held.entry(name).or_default().push(place);
                }
            }
        }
        Some(held)
    }

    /// A layer with the key `key`, the parent `extends`, and one script for each name of `names`.
    fn scripted(key: LayerKey, extends: Option<&str>, names: &[&str]) -> Layer {
        let (origin, directory) = match &key {
            LayerKey::Global => ("global.toml".to_owned(), "scripts/global".to_owned()),
            LayerKey::Type(name) | LayerKey::Plugin(name) => (
                format!("types/{name}.toml"),
                format!("scripts/types/{name}"),
            ),
            LayerKey::Game(game) => (
                format!("games/{game}.toml"),
                format!("scripts/games/{game}"),
            ),
            LayerKey::Character(world) => (
                format!("characters/{world}.toml"),
                format!("scripts/characters/{world}"),
            ),
        };
        let fields = match &key {
            LayerKey::Game(_) => LayerFields {
                host: Some("mux.example.org".to_owned()),
                port: Some(4201),
                ..LayerFields::default()
            },
            _ => LayerFields::default(),
        };
        Layer {
            key,
            origin: LayerOrigin::File(origin),
            trust: Trust::Owner,
            extends: extends.map(str::to_owned),
            fields: LayerFields {
                scripts: script_files(&directory, names),
                ..fields
            },
        }
    }

    fn character(names: &[&str]) -> Layer {
        scripted(
            LayerKey::Character("alpha/aria".parse().unwrap()),
            None,
            names,
        )
    }

    /// The built-in type `tinymux` with one script for each name of `names`.
    fn tinymux(names: &[&str]) -> Layer {
        Layer {
            origin: LayerOrigin::BuiltIn("tinymux".to_owned()),
            ..scripted(LayerKey::Type("tinymux".to_owned()), None, names)
        }
    }

    /// The one world of `layers` with the built-in types `built_in`.
    fn one_world(layers: &[Layer], built_in: &[Layer]) -> ResolvedWorld {
        let (mut worlds, _) = resolve_layers(layers, built_in).unwrap();
        assert_eq!(worlds.len(), 1);
        worlds.remove(0)
    }

    fn script_names(world: &ResolvedWorld) -> Vec<&str> {
        world
            .scripts
            .iter()
            .map(|script| script.name.as_str())
            .collect()
    }

    #[test]
    fn the_types_of_a_world_are_its_chain() {
        let layers = [
            scripted(LayerKey::Game("alpha".to_owned()), Some("pennmush"), &[]),
            character(&[]),
        ];
        let world = one_world(&layers, built_in_layers().unwrap());
        assert_eq!(world.types, ["pennmush", "tinymux"]);
    }

    #[test]
    fn a_name_that_is_the_start_of_another_name() {
        let layers = [
            scripted(LayerKey::Global, None, &["a", "a-x"]),
            scripted(LayerKey::Game("alpha".to_owned()), Some("tinymux"), &[]),
            character(&[]),
        ];
        let world = one_world(&layers, &[tinymux(&[])]);
        assert_eq!(script_names(&world), ["a-x", "a"]);
    }

    #[test]
    fn no_layer_sets_the_page_keys() {
        let layers = [
            scripted(LayerKey::Game("alpha".to_owned()), Some("tinymux"), &[]),
            character(&[]),
        ];
        let world = one_world(&layers, &[tinymux(&[])]);
        assert_eq!(
            (world.names.reply().is_empty(), world.names.pages().len()),
            (true, 0)
        );
    }

    #[test]
    fn a_script_of_a_built_in_type() {
        let layers = [
            scripted(LayerKey::Game("alpha".to_owned()), Some("tinymux"), &[]),
            character(&[]),
        ];
        let world = one_world(&layers, &[tinymux(&["t"])]);
        assert_eq!(script_names(&world), ["t"]);
        assert_eq!(world.scripts[0].origin.to_string(), "built-in tinymux");
    }

    #[test]
    fn a_character_disables_the_script_of_a_built_in_type() {
        let mut aria = character(&[]);
        aria.fields.disable.scripts = vec!["t".to_owned()];
        let layers = [
            scripted(LayerKey::Game("alpha".to_owned()), Some("tinymux"), &[]),
            aria,
        ];
        let world = one_world(&layers, &[tinymux(&["t"])]);
        assert_eq!(script_names(&world), Vec::<&str>::new());
    }

    /// The global layer with the rules `rules`, which disables `disable`.
    fn global(rules: &[&str], disable: DisableFields) -> Layer {
        let mut layer = scripted(LayerKey::Global, None, &[]);
        layer.fields.rules = rule_tables(rules);
        layer.fields.disable = disable;
        layer
    }

    /// A `disable` of the rules `names`.
    fn no_rules(names: &[&str]) -> DisableFields {
        DisableFields {
            rules: names.iter().map(|name| (*name).to_owned()).collect(),
            scripts: Vec::new(),
        }
    }

    /// The built-in type `tinymux` with the rules `rules` and the scripts `scripts`.
    fn tinymux_with_rules(rules: &[&str], scripts: &[&str]) -> Layer {
        let mut layer = tinymux(scripts);
        layer.fields.rules = rule_tables(rules);
        layer
    }

    /// The global layer `global`, and the world `alpha/aria` on the type `tinymux`.
    fn on_tinymux(global: Layer) -> [Layer; 3] {
        [
            global,
            scripted(LayerKey::Game("alpha".to_owned()), Some("tinymux"), &[]),
            character(&[]),
        ]
    }

    /// The name and the source of each rule of `rules`.
    fn rule_sources(rules: &Rules) -> Vec<(String, String)> {
        rules
            .entries()
            .iter()
            .map(|rule| (rule.name.clone(), rule.origin.to_string()))
            .collect()
    }

    #[test]
    fn the_global_layer_disables_a_built_in_rule() {
        let layers = on_tinymux(global(&[], no_rules(&["page"])));
        let world = one_world(&layers, &[tinymux_with_rules(&["page"], &[])]);
        assert_eq!(rule_sources(&world.rules), []);
    }

    #[test]
    fn a_rule_of_a_built_in_type_is_last() {
        let mut layers = on_tinymux(global(&["g"], DisableFields::default()));
        layers[2].fields.rules = rule_tables(&["c"]);
        let world = one_world(&layers, &[tinymux_with_rules(&["t"], &[])]);
        let names: Vec<&str> = world
            .rules
            .entries()
            .iter()
            .map(|rule| rule.name.as_str())
            .collect();
        assert_eq!(names, ["c", "g", "t"]);
    }

    #[test]
    fn a_global_rule_replaces_a_built_in_rule() {
        let layers = on_tinymux(global(&["page"], DisableFields::default()));
        let world = one_world(&layers, &[tinymux_with_rules(&["page"], &[])]);
        assert_eq!(
            rule_sources(&world.rules),
            [("page".to_owned(), "global.toml".to_owned())]
        );
    }

    #[test]
    fn a_game_disables_a_rule_of_two_layers() {
        let mut layers = on_tinymux(global(&["page"], DisableFields::default()));
        layers[1].fields.disable = no_rules(&["page"]);
        let world = one_world(&layers, &[tinymux_with_rules(&["page"], &[])]);
        assert_eq!(rule_sources(&world.rules), []);
    }

    #[test]
    fn a_global_disable_keeps_the_other_kind() {
        let layers = on_tinymux(global(&[], no_rules(&["page"])));
        let world = one_world(&layers, &[tinymux_with_rules(&["page"], &["page"])]);
        assert_eq!(
            (rule_sources(&world.rules), script_names(&world)),
            (vec![], vec!["page"])
        );
    }

    #[test]
    fn a_global_disable_keeps_the_global_entry() {
        let layers = on_tinymux(global(&["page"], no_rules(&["page"])));
        let built_in = [tinymux_with_rules(&["page"], &[])];
        let (worlds, alone) = resolve_layers(&layers, &built_in).unwrap();
        let page = [("page".to_owned(), "global.toml".to_owned())];
        assert_eq!(
            (rule_sources(&worlds[0].rules), rule_sources(&alone.rules)),
            (page.to_vec(), page.to_vec())
        );
    }

    /// The names that a layer of the run-order model can hold.
    const RUN_NAMES: [&str; 6] = ["a", "a-x", "b", "10", "9", "z_1"];

    fn run_names() -> impl Strategy<Value = Vec<&'static str>> {
        prop::collection::btree_set(prop::sample::select(RUN_NAMES.to_vec()), 0..4)
            .prop_map(|names| names.into_iter().collect())
    }

    proptest! {
        #[test]
        fn the_run_order_holds_for_any_layers(
            global in run_names(),
            last_type in run_names(),
            first_type in run_names(),
            game in run_names(),
            aria in run_names(),
        ) {
            // The chain of the game: `one`, which extends `two`, which extends `tinymux`.
            let layers = [
                scripted(LayerKey::Global, None, &global),
                scripted(LayerKey::Type("two".to_owned()), Some("tinymux"), &last_type),
                scripted(LayerKey::Type("one".to_owned()), Some("two"), &first_type),
                scripted(LayerKey::Game("alpha".to_owned()), Some("one"), &game),
                character(&aria),
            ];
            let world = one_world(&layers, &[tinymux(&[])]);
            // The model: a name runs in the place of the layer that held it first in the
            // merge order. Inside a layer, the file names are in byte order.
            let merge_order = [&global, &last_type, &first_type, &game, &aria];
            let run_order = [&aria, &game, &global, &first_type, &last_type];
            let mut want: Vec<&str> = Vec::new();
            for layer in run_order {
                let mut held: Vec<&str> = RUN_NAMES
                    .into_iter()
                    .filter(|name| {
                        let first = merge_order.iter().find(|names| names.contains(name));
                        first.is_some_and(|first| std::ptr::eq(*first, layer))
                    })
                    .collect();
                held.sort_by_key(|name| format!("{name}.lua"));
                want.extend(held);
            }
            prop_assert_eq!(script_names(&world), want);
        }
    }

    proptest! {
        #[test]
        fn accumulation_matches_a_model(
            global in steps(1, 1),
            mut built_in in steps(0, 2),
            user in steps(0, 2),
            // The game, zero or one plugin, and the character.
            rest in steps(2, 3),
        ) {
            // The quirks of a built-in type have no table `disable`.
            for step in &mut built_in {
                step.rules.disable.clear();
                step.scripts.disable.clear();
            }
            let steps = [&global[..], &built_in, &user, &rest].concat();
            let (types, game) = (1 + built_in.len(), 1 + built_in.len() + user.len());
            let layers: Vec<Layer> = steps
                .iter()
                .enumerate()
                .map(|(place, step)| {
                    let name = place.to_string();
                    let key = match place {
                        0 => LayerKey::Global,
                        _ if place < game => LayerKey::Type(name.clone()),
                        _ if place == game => LayerKey::Game(name.clone()),
                        _ if place + 1 < steps.len() => LayerKey::Plugin(name.clone()),
                        _ => LayerKey::Character("alpha/aria".parse().unwrap()),
                    };
                    let origin = match place {
                        _ if (1..types).contains(&place) => LayerOrigin::BuiltIn(name),
                        _ => LayerOrigin::File(name),
                    };
                    layer(key, origin, step)
                })
                .collect();
            let chain: Vec<&Layer> = layers.iter().collect();

            // Each layer gives the names for which no other holder is before it in the order of
            // the check.
            let names: Vec<&Names> = steps.iter().map(|step| &step.rules).collect();
            let check_order: Vec<usize> =
                (types..steps.len()).rev().chain([0]).chain((1..types).rev()).collect();
            let want = holders(&names, built_in.len()).map(|held| {
                let first = |script_name: &str| {
                    let holders = held.get(script_name)?;
                    check_order.iter().copied().find(|place| holders.contains(place))
                };
                check_order
                    .iter()
                    .flat_map(|place| names[*place].held.iter().map(move |script_name| (*script_name, *place)))
                    .filter(|(script_name, place)| first(script_name) == Some(*place))
                    .map(|(script_name, place)| (script_name.to_owned(), layers[place].origin.to_string()))
                    .collect::<Vec<_>>()
            });
            let got = accumulate_rules(&chain).ok().map(|rules| {
                rules
                    .into_iter()
                    .map(|rule| (rule.name, rule.origin.to_string()))
                    .collect::<Vec<_>>()
            });
            prop_assert_eq!(got, want);

            // A script has the text of its last holder, and the place of its first one. All types
            // run after the global layer.
            let names: Vec<&Names> = steps.iter().map(|step| &step.scripts).collect();
            let run_order = (game..steps.len()).rev().chain([0]).chain((1..game).rev());
            let want = holders(&names, built_in.len()).map(|held| {
                run_order
                    .flat_map(|place| held.iter().filter(move |(_, holders)| holders[0] == place))
                    .map(|(script_name, holders)| {
                        let last = &layers[holders[holders.len() - 1]].origin;
                        let origin = match last {
                            LayerOrigin::File(name) => format!("{name}/{script_name}.lua"),
                            origin => origin.to_string(),
                        };
                        ((*script_name).to_owned(), origin)
                    })
                    .collect::<Vec<_>>()
            });
            let got = accumulate_scripts(&chain).ok().map(|scripts| {
                scripts
                    .into_iter()
                    .map(|script| (script.name, script.origin.to_string()))
                    .collect::<Vec<_>>()
            });
            prop_assert_eq!(got, want);
        }
    }
}
