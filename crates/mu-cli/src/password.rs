//! The prompt for a password or a secret value: twice with no echo on a terminal, else one line
//! of stdin.

use std::io::{self, IsTerminal as _, Write as _};

/// Why the prompt gave no password.
#[derive(Debug, thiserror::Error)]
pub enum PromptError {
    /// Stdin is empty, or its first line is.
    #[error("stdin gave no {0}")]
    Empty(&'static str),
    /// The two answers on the terminal are empty.
    #[error("no {0} was typed")]
    NoAnswer(&'static str),
    /// The two answers on the terminal differ.
    #[error("the two answers differ")]
    Differ,
    /// The terminal or stdin cannot be read.
    #[error("cannot read the {what}: {error}")]
    Read {
        /// What the prompt asked for.
        what: &'static str,
        /// The error of the read.
        error: io::Error,
    },
}

/// Asks for `what` for `subject`, such as `password` for `alpha/aria`. On a terminal, it asks twice on stderr
/// and reads the answers from the terminal with no echo. Otherwise it reads one line of stdin
/// and takes off its line end.
///
/// # Errors
///
/// A [`PromptError`].
pub fn ask(what: &'static str, subject: &str) -> Result<String, PromptError> {
    if !io::stdin().is_terminal() {
        return first_line(&mut io::stdin().lock(), what);
    }
    let read = |prompt: &str| {
        // A closed stderr hides the prompt, and the read still works.
        let _ = write!(io::stderr(), "{prompt}");
        let _ = io::stderr().flush();
        rpassword::read_password().map_err(|error| PromptError::Read { what, error })
    };
    let first = read(&format!("{what} for {subject}: "))?;
    let again = read(&format!("{what} again: "))?;
    if first != again {
        return Err(PromptError::Differ);
    }
    if first.is_empty() {
        return Err(PromptError::NoAnswer(what));
    }
    Ok(first)
}

/// The first line of `input` with its line end taken off.
pub(crate) fn first_line(
    input: &mut impl io::BufRead,
    what: &'static str,
) -> Result<String, PromptError> {
    let mut line = String::new();
    input
        .read_line(&mut line)
        .map_err(|error| PromptError::Read { what, error })?;
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
    if line.is_empty() {
        return Err(PromptError::Empty(what));
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(input: &str) -> Result<String, PromptError> {
        first_line(&mut input.as_bytes(), "password")
    }

    #[test]
    fn the_first_line_loses_its_line_end() {
        assert_eq!(line("s3cret-pw\n").unwrap(), "s3cret-pw");
        assert_eq!(line("s3cret-pw\r\nmore\n").unwrap(), "s3cret-pw");
        assert_eq!(line("s3cret-pw").unwrap(), "s3cret-pw");
    }

    #[test]
    fn an_empty_first_line_is_no_password() {
        for input in ["", "\n", "\r\n"] {
            assert!(
                matches!(line(input), Err(PromptError::Empty(_))),
                "{input:?}"
            );
        }
    }

    #[test]
    fn a_cr_inside_the_line_stays_for_the_server_to_refuse() {
        assert_eq!(line("a\rb\n").unwrap(), "a\rb");
    }
}
