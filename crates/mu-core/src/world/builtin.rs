//! The built-in types, which ship inside the binary. Each one sets quirks and line rules, can
//! hold Lua scripts, and can extend another built-in type.

use std::sync::LazyLock;

use super::Names;
use super::check::check_layer;
use super::error::ConfigError;
use super::layer::{Layer, LayerKey, LayerOrigin, Quirks, ScriptFile, Trust};
use super::parse::{LAYER_HIDDEN, parse};

/// One built-in type.
#[derive(Clone, Copy, Debug)]
pub struct BuiltInType {
    /// The name of the type.
    pub name: &'static str,
    /// The TOML text of the quirks and the line rules.
    pub quirks: &'static str,
    /// The name and the Lua text of each script of the type.
    pub scripts: &'static [(&'static str, &'static str)],
}

/// Each built-in type.
pub const BUILT_IN_TYPES: &[BuiltInType] = &[
    BuiltInType {
        name: "aresmush",
        quirks: include_str!("types/aresmush.toml"),
        scripts: &[("mux-page", include_str!("types/aresmush/mux-page.lua"))],
    },
    BuiltInType {
        name: "evennia",
        quirks: include_str!("types/evennia.toml"),
        scripts: &[
            ("mux-page", include_str!("types/evennia/mux-page.lua")),
            ("mux-pose", include_str!("types/evennia/mux-pose.lua")),
            ("mux-whisper", include_str!("types/evennia/mux-whisper.lua")),
        ],
    },
    BuiltInType {
        name: "pennmush",
        quirks: include_str!("types/pennmush.toml"),
        scripts: &[],
    },
    BuiltInType {
        name: "rhostmush",
        quirks: include_str!("types/rhostmush.toml"),
        scripts: &[
            ("mux-emit", include_str!("types/rhostmush/mux-emit.lua")),
            ("mux-page", include_str!("types/rhostmush/mux-page.lua")),
        ],
    },
    BuiltInType {
        name: "tinymux",
        quirks: include_str!("types/tinymux.toml"),
        scripts: &[
            ("mux-emit", include_str!("types/tinymux/mux-emit.lua")),
            ("mux-page", include_str!("types/tinymux/mux-page.lua")),
            ("mux-whisper", include_str!("types/tinymux/mux-whisper.lua")),
        ],
    },
];

/// Reads `text` as the built-in type `name`, through the schema of the quirk fields and the
/// line rules, and the checks of the values of each layer.
///
/// # Errors
///
/// An error that names the type, for a TOML syntax error, or with the field, for a field that is
/// no quirk and no rule, or a value that fails a check.
pub fn parse_quirks(name: &str, text: &str) -> Result<Layer, ConfigError> {
    let origin = LayerOrigin::BuiltIn(name.to_owned());
    let quirks: Quirks = parse(&origin, text, LAYER_HIDDEN)?;
    let (extends, fields) = quirks.split();
    let layer = Layer {
        key: LayerKey::Type(name.to_owned()),
        origin,
        trust: Trust::Owner,
        extends,
        fields,
    };
    check_layer(&layer)?;
    Ok(layer)
}

/// The layer of each built-in type, with the scripts of the type. The types are a part of the
/// binary, so the process reads them one time, and each call gives the same layers.
///
/// # Errors
///
/// An error of [`parse_quirks`] for a built-in type, or an error that names the type for a
/// script with the name of another script of the type.
pub fn built_in_layers() -> Result<&'static [Layer], ConfigError> {
    // Each resolve of a world calls this function, and a read compiles each pattern of each
    // type. Keep the read out of the call.
    static LAYERS: LazyLock<Result<Vec<Layer>, ConfigError>> = LazyLock::new(read_layers);
    LAYERS.as_deref().map_err(Clone::clone)
}

/// Reads the layer of each built-in type from the texts in the binary.
fn read_layers() -> Result<Vec<Layer>, ConfigError> {
    BUILT_IN_TYPES
        .iter()
        .map(|built_in| {
            let mut layer = parse_quirks(built_in.name, built_in.quirks)?;
            layer.fields.scripts = built_in
                .scripts
                .iter()
                .map(|(name, text)| ScriptFile {
                    name: (*name).to_owned(),
                    path: String::new(),
                    text: text.as_bytes().to_vec(),
                })
                .collect();
            check_layer(&layer)?;
            Ok(layer)
        })
        .collect()
}

/// The table `names` of the built-in type `name`, without the tables of the types that it extends.
///
/// # Errors
///
/// An error of [`parse_quirks`], or an error that names the type for an unknown type.
pub fn built_in_names(name: &str) -> Result<Names, ConfigError> {
    let origin = LayerOrigin::BuiltIn(name.to_owned());
    let built_in = BUILT_IN_TYPES
        .iter()
        .find(|built_in| built_in.name == name)
        .ok_or_else(|| ConfigError::new(&origin, "no such built-in type"))?;
    let layer = parse_quirks(built_in.name, built_in.quirks)?;
    let names = layer.fields.names.unwrap_or_default();
    Names::new(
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
    .map_err(|error| ConfigError::of_field(&origin, &error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_call_gives_the_layers_of_the_first_read() {
        let first = built_in_layers().unwrap();
        let second = built_in_layers().unwrap();
        assert!(std::ptr::eq(first, second));
    }

    #[test]
    fn quirks_refuse_connection_fields() {
        for (text, field) in [
            ("[keepalive]\nmode = \"off\"\n", "keepalive"),
            ("[anti_idle]\nmode = \"idle\"\n", "anti_idle.mode"),
            ("[anti_idle]\nseconds = 60\n", "anti_idle.seconds"),
            ("autoconnect = true\n", "autoconnect"),
            ("[reconnect]\nmode = \"off\"\n", "reconnect"),
        ] {
            let error = parse_quirks("bad", text).unwrap_err().to_string();
            assert!(error.contains(field), "{text:?}: {error}");
        }
    }

    #[test]
    fn bad_quirk_fails_the_value_checks() {
        let error = parse_quirks("bad", "[login]\ntemplate = \"connect {login}\"\n").unwrap_err();
        assert!(error.to_string().contains("login.template"), "{error}");
    }
}
