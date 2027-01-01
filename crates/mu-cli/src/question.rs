//! The answer to a question with a yes or a no, from stdin.

use std::io::{self, IsTerminal as _, Write as _};

use rustix::termios::{QueueSelector, tcflush};
use tokio::sync::oneshot;

use crate::password::{first_line, is_yes};

/// Asks whether to do `action` to `name`, and says that its settings go if it `has_settings`. Only
/// `y` and `yes` count as a yes.
pub(crate) async fn is_wanted(
    verb: &'static str,
    action: &str,
    name: &str,
    has_settings: bool,
) -> bool {
    let settings = if has_settings {
        " and delete its settings"
    } else {
        ""
    };
    // A closed stderr hides the question, and the read still works.
    let _ = write!(io::stderr(), "{action} {name}{settings}? [y/N] ");
    yes_from_stdin(verb).await
}

/// Whether the next line of stdin is a yes. What the user typed before the question does not
/// count on a terminal. If stdin gives no answer, the verb `verb` says so.
pub(crate) async fn yes_from_stdin(verb: &'static str) -> bool {
    let (send, answer) = oneshot::channel();
    if io::stdin().is_terminal() {
        // Without the flush, an early yes would answer a question that nobody read.
        if let Err(error) = tcflush(io::stdin(), QueueSelector::IFlush) {
            return no(verb, &error);
        }
    }
    // A thread of its own, because the end of a runtime waits for its blocking tasks, and a
    // verb can end with no answer.
    std::thread::spawn(move || {
        let line = first_line(&mut io::stdin().lock(), "answer");
        let _ = send.send(line.map_or_else(|error| no(verb, &error), |line| is_yes(&line)));
    });
    answer.await.unwrap_or(false)
}

/// The no of a stdin that gives no answer, with its reason on stderr.
fn no(verb: &str, error: &dyn std::fmt::Display) -> bool {
    crate::report(&format_args!(
        "mu {verb}: no answer came from stdin, which counts as a no: {error}"
    ));
    false
}
