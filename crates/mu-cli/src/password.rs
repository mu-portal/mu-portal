//! The prompt for a password or a secret value: once or twice with no echo on a terminal, else one
//! line of stdin.

use std::io::{self, IsTerminal as _, Write as _};

/// Why the prompt gave no password.
#[derive(Debug, thiserror::Error)]
pub enum PromptError {
    /// Stdin is empty, or its first line is.
    #[error("stdin gave no {0}")]
    Empty(&'static str),
    /// The answer on the terminal is empty.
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
    let first = typed(what, &format!("{what} for {subject}: "))?;
    let again = typed(what, &format!("{what} again: "))?;
    if first != again {
        return Err(PromptError::Differ);
    }
    if first.is_empty() {
        return Err(PromptError::NoAnswer(what));
    }
    Ok(first)
}

/// Asks for `what` for `subject` as [`ask`] does, but one time, for a value that another check
/// proves.
///
/// # Errors
///
/// A [`PromptError`].
pub fn ask_once(what: &'static str, subject: &str) -> Result<String, PromptError> {
    if !io::stdin().is_terminal() {
        return first_line(&mut io::stdin().lock(), what);
    }
    let answer = typed(what, &format!("{what} for {subject}: "))?;
    if answer.is_empty() {
        return Err(PromptError::NoAnswer(what));
    }
    Ok(answer)
}

/// Writes `prompt` to stderr and reads one answer from the terminal with no echo.
fn typed(what: &'static str, prompt: &str) -> Result<String, PromptError> {
    // A closed stderr hides the prompt, and the read still works.
    let _ = write!(io::stderr(), "{prompt}");
    let _ = io::stderr().flush();
    rpassword::read_password().map_err(|error| PromptError::Read { what, error })
}

/// The first line of `input` with its line end taken off.
pub(crate) fn first_line(
    input: &mut impl io::BufRead,
    what: &'static str,
) -> Result<String, PromptError> {
    next_line(input, what)?
        .filter(|line| !line.is_empty())
        .ok_or(PromptError::Empty(what))
}

/// The next line of `input` with its line end taken off, or none at the end of `input`.
pub(crate) fn next_line(
    input: &mut impl io::BufRead,
    what: &'static str,
) -> Result<Option<String>, PromptError> {
    let mut line = String::new();
    let count = input
        .read_line(&mut line)
        .map_err(|error| PromptError::Read { what, error })?;
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
    Ok((count > 0).then_some(line))
}

/// Whether `answer` to a question is a yes.
pub(crate) fn is_yes(answer: &str) -> bool {
    matches!(answer, "y" | "yes")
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
