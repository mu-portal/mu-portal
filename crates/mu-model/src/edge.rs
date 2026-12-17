//! The types that the interface of the core carries. Each one holds only owned values, and no
//! type of the API or of the API client.

use mu_config::theme::Color;

/// The level of a notice of the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// A fact that the user can read or skip.
    Info,
    /// The client or the server refused what the user asked, or a result does not show.
    Warning,
    /// A call to the server failed, the server sent bad data, or the event stream ended.
    Error,
}

/// Who sent the line that an echo shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sender {
    /// The player.
    Player,
    /// The server, with an anti-idle line.
    System,
}

/// What a line is. A view adds the leader and the style of its theme for the kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// A line of a game.
    Game,
    /// A line that went to a game.
    Echo(Sender),
    /// An event of the system or a credential.
    System,
    /// A notice of the client.
    Notice(Level),
}

/// The style that a text has of its own: two colors and the attributes.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each attribute is on or off, and no two exclude each other"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextStyle {
    /// The foreground color.
    pub fg: Color,
    /// The background color.
    pub bg: Color,
    /// Bold text.
    pub bold: bool,
    /// Dim text.
    pub dim: bool,
    /// Italic text.
    pub italic: bool,
    /// Underlined text.
    pub underline: bool,
    /// The two colors change places.
    pub reverse: bool,
    /// Text that blinks slowly.
    pub slow_blink: bool,
    /// Text that blinks fast.
    pub rapid_blink: bool,
    /// Text that does not show.
    pub hidden: bool,
    /// Text with a line through it.
    pub crossed_out: bool,
}

/// A part of a text with one style. The text between two runs has the default style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyleRun {
    /// The byte of the text where the run starts.
    pub start: u32,
    /// The byte of the text after the run.
    pub end: u32,
    /// The style.
    pub style: TextStyle,
}

/// One line of a pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The number of the line in its pane.
    pub number: u64,
    /// The world of the line, in a pane of all worlds.
    pub owner: Option<String>,
    /// What the line is.
    pub kind: LineKind,
    /// The text, with no control character.
    pub text: String,
    /// The runs of the text with a style, in order.
    pub runs: Vec<StyleRun>,
}
