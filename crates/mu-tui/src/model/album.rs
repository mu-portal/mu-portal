//! The pictures of the client: the ones that the terminal holds, the ones that the last frame
//! showed, and the URLs that the client still has to ask for.

use std::collections::VecDeque;
use std::sync::Arc;

use mu_model::{Core, Picture, PictureAnswer, PictureFailure, PictureResult};
use ratatui::layout::Size;

use crate::pane::Image;
use crate::pictures::{CELL, Pictures, size_in_cells};
use crate::update::Effect;

/// The most pictures that the terminal holds.
const HELD_MAX: usize = 64;

/// The most URLs that the client keeps for one picture of the terminal. More stay while all of
/// them are on the screen.
const URLS_MAX: usize = 64;

/// The most refused pictures that the client remembers.
const REFUSED_MAX: usize = 512;

/// The most deleted pictures whose error the client still takes.
const DELETED_MAX: usize = 64;

/// The wait in milliseconds before a request that can work later.
const RETRY_MS: i64 = 60_000;

/// The id of the first picture, above the id of the probe.
const FIRST_ID: u32 = 256;

/// The most characters of an error of the terminal.
const MESSAGE_MAX: usize = 64;

/// A picture that the terminal holds.
#[derive(Debug)]
struct Held {
    /// The content id of the server.
    content: String,
    image: Image,
    /// The number of the last frame that showed a line of the picture. A picture that came while
    /// no line of it was on the screen counts as seen one frame earlier.
    seen: u64,
    /// The URLs whose lines show the picture, oldest first.
    urls: VecDeque<String>,
}

/// The line of a picture on the screen: the event that names the picture, and its URL.
pub(crate) type OnScreen = (u64, String);

/// The pictures of the client.
#[derive(Debug)]
pub(crate) struct Album {
    /// What the line of each URL shows.
    pictures: Arc<Pictures>,
    /// The size of a cell of the terminal in pixels.
    cell: Size,
    next_id: u32,
    held: Vec<Held>,
    /// The content id of each picture that the terminal refused, with the reason, oldest first.
    refused: VecDeque<(String, String)>,
    /// The id and the content id of each picture that the client deleted, oldest first. The error
    /// of the terminal for it can still come.
    deleted: VecDeque<(u32, String)>,
    /// The number of the last frame.
    frame: u64,
    /// The image lines of the last frame.
    on_screen: Vec<OnScreen>,
    /// Whether the core refused a request, so the client waits for an answer.
    waits: bool,
}

impl Default for Album {
    fn default() -> Self {
        Self {
            pictures: Arc::default(),
            cell: CELL,
            next_id: FIRST_ID,
            held: Vec::new(),
            refused: VecDeque::new(),
            deleted: VecDeque::new(),
            frame: 0,
            on_screen: Vec::new(),
            waits: false,
        }
    }
}

impl Album {
    /// What the line of each URL shows.
    pub(crate) const fn pictures(&self) -> &Arc<Pictures> {
        &self.pictures
    }

    /// Takes the size of a cell in pixels, or the default size for a terminal that gives none.
    pub(crate) fn set_cell(&mut self, cell: Option<Size>) {
        self.cell = cell.unwrap_or(CELL);
    }

    /// Starts a new frame, which shows no image line yet.
    pub(crate) fn start_frame(&mut self) {
        self.frame += 1;
        self.on_screen.clear();
    }

    /// Notes that the frame shows `lines`.
    pub(crate) fn saw(&mut self, lines: Vec<OnScreen>) {
        for (_, url) in &lines {
            if let Some(image) = self.pictures.image(url)
                && let Some(held) = self.held.iter_mut().find(|held| held.image == image)
            {
                held.seen = self.frame;
            }
        }
        self.on_screen.extend(lines);
    }

    /// Whether the last frame showed a line of `url`.
    fn shows(&self, url: &str) -> bool {
        self.on_screen.iter().any(|(_, shown)| shown == url)
    }

    /// Whether the last frame shows as many pictures as the terminal holds at most.
    fn full(&self) -> bool {
        let shown = self.held.iter().filter(|held| held.seen == self.frame);
        shown.count() >= HELD_MAX
    }

    /// Whether a line of the last frame needs a request at the time `now_ms`.
    pub(crate) fn wants(&self, now_ms: i64) -> bool {
        !self.waits
            && !self.full()
            && self
                .on_screen
                .iter()
                .any(|(_, url)| self.pictures.needs(url, now_ms))
    }

    /// Asks `core` for the picture of each line of the last frame that needs a request. After the
    /// first request that `core` refuses, it asks for nothing more until [`Self::take`].
    pub(crate) fn ask(&mut self, core: &Core, now_ms: i64) {
        if !self.wants(now_ms) {
            return;
        }
        let pictures = Arc::make_mut(&mut self.pictures);
        for (event, url) in &self.on_screen {
            if !pictures.needs(url, now_ms) {
                continue;
            }
            if !core.ask_picture(*event, url.clone()) {
                self.waits = true;
                return;
            }
            pictures.ask(url);
        }
    }

    /// Takes `answer` at the time `now_ms`. Gives the effects that bring the terminal to the new
    /// state.
    pub(crate) fn take(&mut self, answer: PictureAnswer, now_ms: i64) -> Vec<Effect> {
        self.waits = false;
        let PictureAnswer { url, result } = answer;
        match result {
            PictureResult::Picture(picture) => self.take_picture(&url, picture),
            PictureResult::Failure(PictureFailure { reason, can_retry }) => {
                let retry_at = can_retry.then(|| now_ms.saturating_add(RETRY_MS));
                Arc::make_mut(&mut self.pictures).fail_until(&url, &reason, retry_at);
                Vec::new()
            }
        }
    }

    fn take_picture(&mut self, url: &str, picture: Picture) -> Vec<Effect> {
        let mut refused = self.refused.iter();
        if let Some((_, reason)) = refused.find(|(content, _)| *content == picture.content_id) {
            Arc::make_mut(&mut self.pictures).fail_until(url, reason, None);
            return Vec::new();
        }
        // The next frame can come after more answers, so a line of the last frame counts as seen.
        let seen = self.frame - u64::from(!self.shows(url) && self.frame > 0);
        let known = self
            .held
            .iter()
            .position(|held| held.content == picture.content_id);
        if let Some(at) = known {
            self.add_url(at, url, seen);
            return Vec::new();
        }
        if self.full() {
            Arc::make_mut(&mut self.pictures).forget(url);
            return Vec::new();
        }
        let size = size_in_cells(picture.width, picture.height, self.cell);
        let Some(image) = Image::new(self.next_id, size.height, size.width) else {
            let reason = "this client has no id left for a picture";
            Arc::make_mut(&mut self.pictures).fail_until(url, reason, None);
            return Vec::new();
        };
        self.next_id += 1;
        let mut effects = Vec::new();
        if self.held.len() >= HELD_MAX {
            effects.extend(self.drop_oldest());
        }
        self.held.push(Held {
            content: picture.content_id,
            image,
            seen,
            urls: VecDeque::new(),
        });
        self.add_url(self.held.len() - 1, url, seen);
        effects.push(Effect::TransmitImage {
            image,
            png: picture.png,
        });
        effects
    }

    /// Shows the picture at `at` in the lines of `url`, and counts it as seen in the frame `seen`.
    /// Over the most URLs of one picture, the oldest one that is not on the screen goes.
    fn add_url(&mut self, at: usize, url: &str, seen: u64) {
        let Some(held) = self.held.get_mut(at) else {
            return;
        };
        let pictures = Arc::make_mut(&mut self.pictures);
        held.seen = held.seen.max(seen);
        held.urls.push_back(url.to_owned());
        pictures.show(url, held.image);
        if held.urls.len() > URLS_MAX
            && let Some(at) = held
                .urls
                .iter()
                .position(|url| self.on_screen.iter().all(|(_, shown)| shown != url))
            && let Some(old) = held.urls.remove(at)
        {
            pictures.forget(&old);
        }
    }

    /// Drops the picture whose lines were on the screen the longest time ago, and never one of
    /// the last frame.
    fn drop_oldest(&mut self) -> Option<Effect> {
        let held = self.held.iter().enumerate();
        let (at, _) = held
            .filter(|(_, held)| held.seen < self.frame)
            .min_by_key(|(_, held)| (held.seen, held.image.id()))?;
        let Held {
            content,
            image,
            urls,
            ..
        } = self.held.remove(at);
        self.deleted.push_back((image.id(), content));
        if self.deleted.len() > DELETED_MAX {
            self.deleted.pop_front();
        }
        let pictures = Arc::make_mut(&mut self.pictures);
        for url in &urls {
            pictures.forget(url);
        }
        Some(Effect::DeleteImage { id: image.id() })
    }

    /// Takes the error `message` of the terminal for the picture `id`. Its lines show the error,
    /// and the client does not send the picture again, also if it deleted the picture before the
    /// error came. An unknown id changes nothing.
    pub(crate) fn refuse(&mut self, id: u32, message: &str) {
        let held = self.held.iter().position(|held| held.image.id() == id);
        let deleted = self.deleted.iter().position(|(deleted, _)| *deleted == id);
        let (content, urls) = if let Some(at) = held {
            let Held { content, urls, .. } = self.held.remove(at);
            (content, urls)
        } else if let Some((_, content)) = deleted.and_then(|at| self.deleted.remove(at)) {
            (content, VecDeque::new())
        } else {
            return;
        };
        let message: String = message
            .chars()
            .filter(|c| !c.is_control())
            .take(MESSAGE_MAX)
            .collect();
        let reason = format!("the terminal refused it ({message})");
        let pictures = Arc::make_mut(&mut self.pictures);
        for url in &urls {
            pictures.fail_until(url, &reason, None);
        }
        self.refused.push_back((content, reason));
        if self.refused.len() > REFUSED_MAX {
            self.refused.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(url: &str, content: &str) -> PictureAnswer {
        PictureAnswer {
            url: url.to_owned(),
            result: PictureResult::Picture(Picture {
                content_id: content.to_owned(),
                width: 10,
                height: 20,
                png: vec![1],
            }),
        }
    }

    #[test]
    fn one_picture_keeps_64_urls() {
        let mut album = Album::default();
        album.start_frame();
        let effects: usize = (0..1000)
            .map(|n| album.take(answer(&n.to_string(), "same"), 0).len())
            .sum();
        let shown = (0..1000).filter(|n| album.pictures.image(&n.to_string()).is_some());
        assert_eq!(
            (effects, shown.collect::<Vec<_>>()),
            (1, (936..1000).collect())
        );
    }
}
