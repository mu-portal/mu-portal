//! The names of a client: its kind, its OS and its device.

use std::fmt;

/// A name that a check refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameError {
    /// What the name is for: `kind`, `os`, `device` or `layout`.
    pub what: &'static str,
    /// The name.
    pub name: String,
    /// What is wrong with it.
    pub reason: String,
}

impl fmt::Display for NameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {:?}: {}", self.what, self.name, self.reason)
    }
}

impl std::error::Error for NameError {}

/// The value of `all` whose name is `name`.
pub(crate) fn by_name<T: Copy>(all: &[T], name_of: fn(T) -> &'static str, name: &str) -> Option<T> {
    all.iter().copied().find(|each| name_of(*each) == name)
}

/// `base`, or `base` with the first free number at its end, such as `base-2`. The result has at
/// most `max` bytes, so a long `base` loses its end. `is_taken` tells whether a name is in use.
#[must_use]
pub fn free_name(base: &str, max: usize, is_taken: impl Fn(&str) -> bool) -> String {
    let cut = |length: usize| match base.get(..base.floor_char_boundary(length)) {
        Some(start) if start.len() < base.len() => start.trim_end_matches('-'),
        _ => base,
    };
    let mut name = cut(max).to_owned();
    let mut number = 1;
    while is_taken(&name) {
        number += 1;
        let suffix = format!("-{number}");
        name = format!("{}{suffix}", cut(max.saturating_sub(suffix.len())));
    }
    name
}

/// `names` as a list in text, such as `a`, `a and b` or `a, b and c`.
#[must_use]
pub fn listed<S: AsRef<str>>(names: &[S]) -> String {
    match names {
        [] => String::new(),
        [one] => one.as_ref().to_owned(),
        [rest @ .., last] => {
            let rest: Vec<&str> = rest.iter().map(AsRef::as_ref).collect();
            format!("{} and {}", rest.join(", "), last.as_ref())
        }
    }
}

/// The kind of a client.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// The terminal client.
    Tui,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Self; 1] = [Self::Tui];

    /// The name of the kind, which is also the name of its layer file.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tui => "tui",
        }
    }

    /// The kind named `name`.
    ///
    /// # Errors
    ///
    /// A [`NameError`] that lists the kinds.
    pub fn parse(name: &str) -> Result<Self, NameError> {
        by_name(&Self::ALL, Self::name, name).ok_or_else(|| NameError {
            what: "kind",
            name: name.to_owned(),
            reason: format!(
                "is no kind: the kinds are {}",
                listed(&Self::ALL.map(Self::name))
            ),
        })
    }
}

/// The OS of a client.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Os {
    /// macOS.
    Macos,
    /// Linux.
    Linux,
}

impl Os {
    /// Every OS.
    pub const ALL: [Self; 2] = [Self::Macos, Self::Linux];

    /// The name of the OS, which is also the name of its layer file.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Macos => "macos",
            Self::Linux => "linux",
        }
    }

    /// The OS named `name`.
    ///
    /// # Errors
    ///
    /// A [`NameError`] that lists the OS names.
    pub fn parse(name: &str) -> Result<Self, NameError> {
        by_name(&Self::ALL, Self::name, name).ok_or_else(|| NameError {
            what: "os",
            name: name.to_owned(),
            reason: format!(
                "is no OS: the OS names are {}",
                listed(&Self::ALL.map(Self::name))
            ),
        })
    }

    /// The OS of this machine.
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Macos
        } else {
            Self::Linux
        }
    }
}

/// The longest device name, in characters.
pub const DEVICE_MAX: usize = 64;

/// The rule of the characters of a device name and of a layout name, as the end of a sentence.
const NAME_RULE: &str = "1 to 64 characters from a to z, 0 to 9, -, _ and .";

/// Whether a device name can hold `byte`.
const fn is_device_byte(byte: u8) -> bool {
    matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.')
}

/// The name of a device: 1 to [`DEVICE_MAX`] characters from `a` to `z`, `0` to `9`, `-`, `_`
/// and `.`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeviceName(String);

impl DeviceName {
    /// Checks `name`.
    ///
    /// # Errors
    ///
    /// A [`NameError`] that names the device name and the rule.
    pub fn new(name: &str) -> Result<Self, NameError> {
        let good = (1..=DEVICE_MAX).contains(&name.len()) && name.bytes().all(is_device_byte);
        if good {
            Ok(Self(name.to_owned()))
        } else {
            Err(NameError {
                what: "device",
                name: name.to_owned(),
                reason: format!("a device name has {NAME_RULE}"),
            })
        }
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DeviceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A pattern of device names. In it, `*` is any text and `?` is one character.
#[derive(Clone, Debug)]
pub struct DevicePattern {
    text: String,
    glob: wildmatch::WildMatch,
}

impl DevicePattern {
    /// Reads a pattern.
    ///
    /// # Errors
    ///
    /// The reason that `text` can match no device name.
    pub fn new(text: &str) -> Result<Self, &'static str> {
        if text.is_empty() {
            return Err("a pattern is not empty");
        }
        if !text
            .bytes()
            .all(|byte| is_device_byte(byte) || b"*?".contains(&byte))
        {
            return Err("a device pattern holds only a-z, 0-9, '-', '_', '.', '*' and '?'");
        }
        Ok(Self {
            glob: wildmatch::WildMatch::new(text),
            text: text.to_owned(),
        })
    }

    /// The pattern as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Whether the pattern matches the whole name `device`.
    #[must_use]
    pub fn matches(&self, device: &str) -> bool {
        self.glob.matches(device)
    }
}

/// The name of a layout file: a name by the rule of a device name that is not the name of a
/// built-in layout, and not `.` or `..`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LayoutName(String);

impl LayoutName {
    /// Checks `name`.
    ///
    /// # Errors
    ///
    /// A [`NameError`] that names the layout name and the rule.
    pub fn new(name: &str) -> Result<Self, NameError> {
        let bad = |reason: String| NameError {
            what: "layout",
            name: name.to_owned(),
            reason,
        };
        DeviceName::new(name).map_err(|_| bad(format!("a layout name has {NAME_RULE}")))?;
        if name == "." || name == ".." {
            return Err(bad("a layout name is not . or ..".to_owned()));
        }
        if crate::layout::BuiltIn::named(name).is_some() {
            return Err(bad("the name of a built-in layout".to_owned()));
        }
        Ok(Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LayoutName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
