//! The names of the streams of the lines that the client got, which a client offers while the
//! player writes what an output shows.

use std::collections::VecDeque;

use mu_config::stream::StreamName;

/// The most names that the core keeps.
const SEEN_MAX: usize = 64;

/// The names of the streams seen last, with no internal stream.
#[derive(Debug, Default)]
pub(crate) struct SeenStreams {
    /// Each name one time, the one seen last at the back.
    names: VecDeque<String>,
}

impl SeenStreams {
    /// Takes the streams of a line.
    pub(crate) fn see(&mut self, streams: &[StreamName]) {
        for name in streams.iter().filter(|name| !name.is_internal()) {
            let name = name.as_str();
            if self.names.back().is_some_and(|last| last == name) {
                continue;
            }
            if let Some(at) = self.names.iter().position(|held| held == name) {
                self.names.remove(at);
            } else if self.names.len() == SEEN_MAX {
                self.names.pop_front();
            }
            self.names.push_back(name.to_owned());
        }
    }

    /// The names in their order as text.
    pub(crate) fn sorted(&self) -> Vec<String> {
        let mut names: Vec<String> = self.names.iter().cloned().collect();
        names.sort();
        names
    }
}
