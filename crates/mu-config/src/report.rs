//! The one way to write a report on stderr.

use std::fmt;
use std::io::{self, Write};

use crate::filter::{REPORT, filter};

/// Writes `line` and a newline to stderr in one write, so servers that share a log append whole
/// lines. Each control character but a line break and a tab becomes U+FFFD, so a value from a
/// file cannot send an escape sequence to the terminal.
pub fn report(line: &fmt::Arguments<'_>) {
    // A closed stderr leaves nothing to report to.
    let _ = report_to(&mut io::stderr(), line);
}

fn report_to(out: &mut impl Write, line: &fmt::Arguments<'_>) -> io::Result<()> {
    let text = filter(&line.to_string(), &REPORT);
    out.write_all(format!("{text}\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A writer that keeps each buffer that one call of `write` gets.
    #[derive(Default)]
    struct Writes(Vec<Vec<u8>>);

    impl Write for Writes {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.push(buf.to_vec());
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn report_writes_the_line_in_one_write() {
        let mut out = Writes::default();
        let (verb, error) = ("server", "no such file");
        report_to(&mut out, &format_args!("mu {verb}: {error}")).unwrap();
        assert_eq!(out.0, [b"mu server: no such file\n".to_vec()]);
    }

    #[test]
    fn report_replaces_control_characters() {
        let mut out = Writes::default();
        let key = "a\x1b]0;title\x07b\rc\u{9b}d";
        report_to(&mut out, &format_args!("mu client: {key}\n\tnext")).unwrap();
        assert_eq!(
            String::from_utf8(out.0.concat()).unwrap(),
            "mu client: a\u{fffd}]0;title\u{fffd}b\u{fffd}c\u{fffd}d\n\tnext\n"
        );
    }
}
