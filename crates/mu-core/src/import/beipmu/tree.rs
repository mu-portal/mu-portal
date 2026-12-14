//! The lines of a `BeipMU` configuration as a tree of scopes and values.
//!
//! The form follows `src/ConfigParser.cpp` of the public `BeipMU` source: `Key=Value` to the end
//! of the line, `A.B=Value`, a name before `{`, an unnamed `{`, and a comment that starts with
//! `;`.

use std::iter::Peekable;
use std::str::Chars;

/// The most scopes inside each other.
const DEPTH_MAX: usize = 64;

/// One scope: its values and its scopes, in the order of the file. It has no `Debug`, because a
/// value can be a password.
#[derive(Default)]
pub(super) struct Scope {
    values: Vec<(String, String)>,
    scopes: Vec<(String, Scope)>,
}

impl Scope {
    /// The raw text of the last value of `key`.
    pub(super) fn raw(&self, key: &str) -> Option<&str> {
        self.values
            .iter()
            .rev()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    /// The scope with the name `name`.
    pub(super) fn scope(&self, name: &str) -> Option<&Scope> {
        self.scopes
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, scope)| scope)
    }

    /// Each scope with its name. An unnamed scope has an empty name.
    pub(super) fn scopes(&self) -> impl Iterator<Item = (&str, &Scope)> {
        self.scopes
            .iter()
            .map(|(name, scope)| (name.as_str(), scope))
    }

    /// The scope `name`, made if there is none. Each unnamed scope is a new one.
    fn open(&mut self, name: String) -> &mut Scope {
        let known = (!name.is_empty())
            .then(|| self.scopes.iter().position(|(known, _)| *known == name))
            .flatten();
        let index = known.unwrap_or_else(|| {
            self.scopes.push((name, Scope::default()));
            self.scopes.len() - 1
        });
        &mut self.scopes[index].1
    }
}

/// The text of the string value `raw`. A value with no quote is its own text. None when a quoted
/// value has no end, has text after its end, or has an escape that this reader does not know: a
/// guess could change a password.
pub(super) fn text(raw: &str) -> Option<String> {
    let Some(quoted) = raw.strip_prefix('"') else {
        return Some(raw.to_owned());
    };
    let mut chars = quoted.chars().peekable();
    let text = quoted_rest(&mut chars)?;
    chars.next().is_none().then_some(text)
}

/// The text of a quoted string, after its first quote, up to the quote that closes it.
fn quoted_rest(chars: &mut Peekable<Chars<'_>>) -> Option<String> {
    let mut text = String::new();
    loop {
        match chars.next()? {
            '"' => return Some(text),
            '\\' => text.push(match chars.next()? {
                '"' => '"',
                '\\' => '\\',
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                _ => return None,
            }),
            '\r' | '\n' => return None,
            other => text.push(other),
        }
    }
}

/// The tree of `source`, or the number of the first line that is no line of the form.
pub(super) fn parse(source: &str) -> Result<Scope, usize> {
    let mut reader = Reader {
        chars: source.chars().peekable(),
        line: 1,
    };
    let mut root = Scope::default();
    reader.scope(&mut root, 0)?;
    Ok(root)
}

struct Reader<'a> {
    chars: Peekable<Chars<'a>>,
    line: usize,
}

impl Reader<'_> {
    fn next(&mut self) -> Option<char> {
        let next = self.chars.next();
        if next == Some('\n') {
            self.line += 1;
        }
        next
    }

    fn skip_space(&mut self) {
        while let Some(&next) = self.chars.peek() {
            if next == ';' {
                while self.next().is_some_and(|c| c != '\n') {}
            } else if next.is_whitespace() {
                self.next();
            } else {
                return;
            }
        }
    }

    /// Reads the entries of `scope` up to its `}`, or up to the end at depth 0.
    fn scope(&mut self, scope: &mut Scope, depth: usize) -> Result<(), usize> {
        loop {
            self.skip_space();
            match self.chars.peek() {
                None if depth == 0 => return Ok(()),
                None => return Err(self.line),
                Some('}') => {
                    self.next();
                    return if depth == 0 { Err(self.line) } else { Ok(()) };
                }
                Some('{') => {
                    self.next();
                    self.inner(scope, String::new(), depth)?;
                }
                Some(_) => self.entry(scope, depth)?,
            }
        }
    }

    fn inner(&mut self, parent: &mut Scope, name: String, depth: usize) -> Result<(), usize> {
        if depth == DEPTH_MAX {
            return Err(self.line);
        }
        self.scope(parent.open(name), depth + 1)
    }

    /// Reads one entry that starts with a name.
    fn entry(&mut self, scope: &mut Scope, depth: usize) -> Result<(), usize> {
        let line = self.line;
        let name = self.name().ok_or(line)?;
        if self.chars.peek() == Some(&'.') {
            self.next();
            if depth == DEPTH_MAX {
                return Err(line);
            }
            return self.entry(scope.open(name), depth + 1);
        }
        self.skip_space();
        match self.next() {
            Some('{') => self.inner(scope, name, depth),
            Some('=') => {
                let mut value = String::new();
                while let Some(&next) = self.chars.peek() {
                    if next == '\n' {
                        break;
                    }
                    value.push(next);
                    self.next();
                }
                scope.values.push((name, value.trim().to_owned()));
                Ok(())
            }
            _ => Err(line),
        }
    }

    /// A quoted name, or a run of ASCII letters, digits and `_`.
    fn name(&mut self) -> Option<String> {
        if self.chars.peek() == Some(&'"') {
            self.next();
            return quoted_rest(&mut self.chars);
        }
        let mut name = String::new();
        while let Some(&next) = self.chars.peek() {
            if !next.is_ascii_alphanumeric() && next != '_' {
                break;
            }
            name.push(next);
            self.next();
        }
        (!name.is_empty()).then_some(name)
    }
}
