//! The text of a paste.

/// The text of a paste as the editor takes it. Each CR LF and each lone CR becomes an LF. Each
/// other control character goes, apart from the LF and the tab. So the text holds no ESC, and the editor
/// cannot write a sequence of the paste to the terminal.
pub(crate) fn clean_paste(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                chars.next_if_eq(&'\n');
                out.push('\n');
            }
            '\n' | '\t' => out.push(c),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}
