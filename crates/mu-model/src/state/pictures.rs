//! The pictures that the client asked for: the calls that run, and the answers that wait for it.

use crate::edge::PictureAnswer;

/// The most calls and waiting answers.
const PLACES: usize = 4;

/// The calls for pictures and their answers.
#[derive(Debug, Default)]
pub(crate) struct Pictures {
    /// Whether the client draws pictures.
    draws: bool,
    /// The URL of each call that runs.
    asked: Vec<String>,
    /// The answers that the client did not take yet, oldest first.
    answers: Vec<PictureAnswer>,
}

/// What a request for a picture does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Request {
    /// The URL took a place, and needs a call.
    New,
    /// A call for the URL runs, or its answer waits.
    Known,
    /// No place is free.
    Refused,
}

impl Pictures {
    /// Notes that the client draws pictures.
    pub(crate) const fn draw(&mut self) {
        self.draws = true;
    }

    /// Whether the client draws pictures.
    pub(crate) const fn draws(&self) -> bool {
        self.draws
    }

    /// Gives a place to `url`, if it needs one.
    pub(crate) fn ask(&mut self, url: &str) -> Request {
        let mut held = self
            .asked
            .iter()
            .chain(self.answers.iter().map(|it| &it.url));
        if held.any(|held| held == url) {
            Request::Known
        } else if self.asked.len() + self.answers.len() >= PLACES {
            Request::Refused
        } else {
            self.asked.push(url.to_owned());
            Request::New
        }
    }

    /// Keeps `answer` in the place of its call.
    pub(crate) fn answered(&mut self, answer: PictureAnswer) {
        self.asked.retain(|url| *url != answer.url);
        self.answers.push(answer);
    }

    /// The count of the answers that wait.
    pub(crate) const fn waiting(&self) -> usize {
        self.answers.len()
    }

    /// Takes out the answers, oldest first.
    pub(crate) fn take(&mut self) -> Vec<PictureAnswer> {
        std::mem::take(&mut self.answers)
    }
}
