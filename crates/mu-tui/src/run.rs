//! The loop of the terminal client: the events of the terminal, the changes of the core and the
//! timers of the client, and the last save of the drafts.

use std::collections::VecDeque;
use std::io::{self, Write};
use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt as _;
use futures::future::BoxFuture;
use futures::stream::FuturesUnordered;
use jiff::tz::TimeZone;
use mu_model::{Change, Core, Listener, Panic};
use ratatui::Terminal;
use ratatui::layout::Size;
use termina::escape::osc::{Osc, Selection};
use termina::{Event, EventStream};
use tokio::sync::{Notify, mpsc};
use tokio::task::JoinSet;

use crate::links::Links;
use crate::model::Model;
use crate::probe::{self, Outcome};
use crate::screen::{self, Restore, Screen};
use crate::update::{Effect, Msg, Timer, update_at};
use crate::view::view;

/// The most changes of the core that wait for the loop.
const CHANGES_MAX: usize = 1024;

/// The most changes that the loop takes before it draws a frame and reads the terminal.
const CHANGES_IN_A_ROW: usize = 256;

/// The listener of the terminal client: a queue of the changes, which the loop reads.
#[derive(Debug)]
struct Queue {
    changes: mpsc::Sender<Change>,
    /// Wakes the loop after a change that the queue dropped.
    dropped: Arc<Notify>,
}

/// The side of the [`Queue`] that the loop reads.
#[derive(Debug)]
struct Changes {
    changes: mpsc::Receiver<Change>,
    dropped: Arc<Notify>,
}

/// A queue of `places` changes.
fn queue(places: usize) -> (Queue, Changes) {
    let (sender, receiver) = mpsc::channel(places);
    let dropped = Arc::new(Notify::new());
    let queue = Queue {
        changes: sender,
        dropped: Arc::clone(&dropped),
    };
    let changes = Changes {
        changes: receiver,
        dropped,
    };
    (queue, changes)
}

impl Listener for Queue {
    /// Puts `change` into the queue, or drops it if the queue is full. It never waits.
    fn changed(&self, change: Change) {
        if self.changes.try_send(change).is_err() {
            self.dropped.notify_one();
        }
    }
}

impl Changes {
    /// Waits for the next changes and adds their messages to `msgs`. A dropped change gives
    /// [`Msg::Behind`], because no later change can come for a long time, and only a later one
    /// shows the gap.
    async fn next(&mut self, msgs: &mut VecDeque<Msg>) {
        let mut changes = Vec::new();
        tokio::select! {
            biased;
            () = self.dropped.notified() => msgs.push_back(Msg::Behind),
            _ = self.changes.recv_many(&mut changes, CHANGES_IN_A_ROW) => {
                msgs.extend(changes.into_iter().map(Msg::Core));
            }
        }
    }
}

/// Runs the terminal client of `core` on the alternate screen until the Quit action or the end of
/// terminal input. `drive` starts the driver of `core` with the listener of the client, and the
/// loop runs it on its own task. The terminal comes back on exit, and on a panic through the panic
/// hook of Termina. A panic of any task of the client then ends the loop.
///
/// Each message takes the time of `clock`, in milliseconds, before its update. The program
/// passes [`mu_model::system_ms`]. The times that the client shows are in `zone`, which is the zone
/// of `core`. Gives the warning of [`save_last`], which no frame can show.
///
/// It also ends when another client runs the surface of `core`. The snapshot of `core` then names
/// that surface.
///
/// # Errors
///
/// An I/O error of the terminal, or the error of a [`Panic`] after a task of the client
/// panicked.
pub async fn run<D>(
    core: Core,
    clock: fn() -> i64,
    zone: TimeZone,
    drive: impl FnOnce(Arc<dyn Listener>) -> D,
) -> io::Result<Option<String>>
where
    D: Future<Output = Result<(), Panic>> + Send + 'static,
{
    let mut model = Model::new(core).with_time_zone(zone);
    // The probe sets mode 2027, so a panic before its replies turns the mode off.
    let restore = Arc::new(Restore::default());
    restore.set_grapheme_mode(true);
    let (mut terminal, reader) = match screen::open(&restore) {
        Ok(opened) => opened,
        Err(error) => {
            after_the_hook(&restore).await;
            return Err(error);
        }
    };
    let probed = restore
        .check()
        .and_then(|()| probe::run(terminal.backend_mut(), probe::WAIT));
    let probed = probed.and_then(|probed| {
        // Only a terminal that answered the query in time gets the flag. A late answer is a
        // terminal event, which the update drops.
        if probed.0.keyboard == probe::KeyboardProtocol::Kitty {
            screen::push_keyboard_flag(terminal.backend_mut(), &restore)?;
        }
        screen::report_focus(terminal.backend_mut(), &restore)?;
        Ok(probed)
    });
    let result = match probed {
        Ok((outcome, input)) => {
            restore.set_grapheme_mode(outcome.resets_grapheme_mode());
            let cell = screen::cell(&mut terminal).ok().flatten();
            // The core adds the image lines, so it learns of the terminal before its driver starts.
            let early = first_msgs(model.core(), cell, outcome, input);
            let (queue, changes) = queue(CHANGES_MAX);
            let mut driver = JoinSet::new();
            driver.spawn(drive(Arc::new(queue)));
            let mut sources = Sources {
                terminal: EventStream::new(reader, |_| true),
                changes,
                driver,
                timers: FuturesUnordered::new(),
            };
            let result = event_loop(
                &mut terminal,
                &mut sources,
                early,
                &mut model,
                clock,
                &restore,
            )
            .await;
            let result = match result {
                Ok(()) => {
                    let warning = save_last(&mut model, async || sources.changed().await).await;
                    // The driver tells the server the last use of the client, and ends.
                    model.core().close();
                    sources.driver.join_next().await;
                    restore.check().map(|()| warning)
                }
                Err(error) => Err(error),
            };
            if model.keeps_grapheme_mode() {
                restore.set_grapheme_mode(false);
            }
            result
        }
        Err(error) => Err(error),
    };
    after_the_hook(&restore).await;
    // Dropping the backend returns the terminal to cooked mode.
    let left = screen::leave(terminal.backend_mut(), &restore);
    screen::finish(result, left)
}

/// The messages of the start, in order: the size of a cell, the probe result, the input that came
/// during the probe, and the bytes of a cut answer. The input came before those bytes. If the
/// terminal draws images, `core` adds a line for each picture from now on, so this comes before the
/// driver of `core`.
#[must_use]
pub fn first_msgs(
    core: &Core,
    cell: Option<Size>,
    mut outcome: Outcome,
    input: Vec<Event>,
) -> VecDeque<Msg> {
    if outcome.graphics {
        core.draw_pictures();
    }
    let open = std::mem::take(&mut outcome.open);
    [Msg::Cell(cell), Msg::Probe(outcome)]
        .into_iter()
        .chain(input.into_iter().map(Msg::Terminal))
        .chain((!open.is_empty()).then_some(Msg::CutReply(open)))
        .collect()
}

/// The longest wait of the client for the end of the panic hook.
const HOOK_WAIT: Duration = Duration::from_secs(1);

/// Waits until the panic hook ended, if it recorded a panic, for at most [`HOOK_WAIT`]. The hook
/// restores the terminal and prints the panic, so the error of the client comes after them.
async fn after_the_hook(restore: &Restore) {
    if restore.panicked().is_some() {
        let _ = tokio::time::timeout(HOOK_WAIT, restore.hook_ended()).await;
    }
}

/// Where the messages of the loop come from.
struct Sources {
    terminal: EventStream,
    changes: Changes,
    driver: JoinSet<Result<(), Panic>>,
    timers: FuturesUnordered<BoxFuture<'static, Msg>>,
}

impl Sources {
    /// Waits for a source and adds its messages to `msgs`. Gives false at the end of the terminal
    /// input, and at the end of the driver.
    ///
    /// # Errors
    ///
    /// An I/O error of the terminal, or the error of the [`Panic`] that ended the driver.
    async fn next(&mut self, msgs: &mut VecDeque<Msg>) -> io::Result<bool> {
        tokio::select! {
            event = self.terminal.next() => {
                let Some(event) = event.transpose()? else {
                    return Ok(false);
                };
                msgs.push_back(Msg::Terminal(event));
            }
            () = self.changes.next(msgs), if !self.changes.changes.is_closed() => {}
            Some(ended) = self.driver.join_next() => {
                ended.unwrap_or(Err(Panic::Task))?;
                return Ok(false);
            }
            Some(msg) = self.timers.next() => msgs.push_back(msg),
        }
        Ok(true)
    }

    /// Waits for the next changes of the core and drops them. Gives false if none can come, because
    /// the driver ended.
    async fn changed(&mut self) -> bool {
        let mut dropped = VecDeque::new();
        tokio::select! {
            () = self.changes.next(&mut dropped), if !self.changes.changes.is_closed() => true,
            _ = self.driver.join_next() => false,
        }
    }
}

/// The longest wait of the client for the last saves of the drafts.
const LAST_SAVE_WAIT: Duration = Duration::from_secs(2);

/// Saves the draft of each editor of a world at the end of the client, and waits for the end of the
/// saves, for at most 2 seconds. The driver of the core has to run. `changed` waits for the next
/// change of the core, and gives false if none can come. Gives a warning if a save failed or did
/// not end, or if a text is too large for a draft, also if an earlier warning said so.
pub async fn save_last(
    model: &mut Model,
    mut changed: impl AsyncFnMut() -> bool,
) -> Option<String> {
    let core = model.core().clone();
    model.save_last_drafts();
    let ended = async { while core.snapshot().drafts_waiting > 0 && changed().await {} };
    // After the limit, the client ends with the saves that worked.
    let _ = tokio::time::timeout(LAST_SAVE_WAIT, ended).await;
    core.unsaved_draft()
        .map(|reason| format!("the drafts are not saved: {reason}"))
        .or_else(|| model.too_large_draft())
}

async fn event_loop(
    terminal: &mut Screen,
    sources: &mut Sources,
    mut early: VecDeque<Msg>,
    model: &mut Model,
    clock: fn() -> i64,
    restore: &Restore,
) -> io::Result<()> {
    // The model takes the time of the clock before the first frame.
    early.push_back(Msg::Clock(clock()));
    let mut pending = Pending {
        msgs: early,
        frame: true,
    };
    loop {
        let Some(waits) = pending.settle(terminal, model, &clock, restore)? else {
            return Ok(());
        };
        for (after, then) in waits {
            sources.timers.push(Box::pin(async move {
                tokio::time::sleep(after).await;
                ended(then, clock)
            }));
        }
        // The panic hook wakes the loop, so a panic ends a loop that waits for a key.
        let goes_on = tokio::select! {
            biased;
            error = restore.woken() => return Err(error),
            goes_on = sources.next(&mut pending.msgs) => goes_on?,
        };
        if !goes_on {
            return Ok(());
        }
        let resized = |msg: &Msg| matches!(msg, Msg::Terminal(Event::WindowResized(_)));
        if pending.msgs.iter().any(resized) {
            let cell = screen::cell(terminal).ok().flatten();
            pending.msgs.push_front(Msg::Cell(cell));
        }
    }
}

/// What the loop still has to do before it waits for its sources.
#[derive(Debug, Default)]
pub struct Pending {
    /// The messages that the model did not take yet.
    pub msgs: VecDeque<Msg>,
    /// Whether a message since the last frame needs a frame.
    pub frame: bool,
}

impl Pending {
    /// Gives each message to `model` at the time of `clock`, and writes each effect for `terminal`
    /// before the next frame. Then it draws the frame, so no frame is drawn while a message waits,
    /// and tells the core which panes show their newest row.
    /// Gives the waits to start, in order, or `None` if the client quits.
    ///
    /// # Errors
    ///
    /// The errors of [`take`] and [`draw_frame`], or an I/O error of the terminal.
    pub fn settle<B>(
        &mut self,
        terminal: &mut Terminal<Links<B>>,
        model: &mut Model,
        clock: &impl Fn() -> i64,
        restore: &Restore,
    ) -> io::Result<Option<Vec<(Duration, Timer)>>>
    where
        B: ratatui::backend::Backend<Error = io::Error> + Write,
    {
        let mut waits = Vec::new();
        loop {
            let Some(msg) = self.msgs.pop_front() else {
                if !std::mem::take(&mut self.frame) {
                    return Ok(Some(waits));
                }
                draw_frame(terminal, model, restore)?;
                model.tell_shown();
                if model.wants_pictures() {
                    self.msgs.push_back(Msg::Drawn);
                }
                continue;
            };
            let loading = matches!(msg, Msg::Loading);
            // A request can change the row of a failed picture back to its URL. That waits for the
            // next frame, so a frame alone never causes another one.
            let drawn = matches!(msg, Msg::Drawn);
            let effects = take(model, clock, msg, restore)?;
            self.frame |= !drawn && needs_frame(model, loading);
            let out = terminal.backend_mut();
            for effect in effects {
                match effect {
                    Effect::Quit => return Ok(None),
                    Effect::Wait { after, then } => waits.push((after, then)),
                    Effect::TransmitImage { image, png } => {
                        screen::send_image(out, restore, image, &png)?;
                    }
                    Effect::DeleteImage { id } => screen::delete_image(out, restore, id)?,
                    Effect::ClipboardWrite(text) => {
                        write!(out, "{}", Osc::SetSelection(Selection::CLIPBOARD, &text))?;
                        io::Write::flush(out)?;
                    }
                    Effect::Notify(bytes) => {
                        out.write_all(&bytes)?;
                        io::Write::flush(out)?;
                    }
                }
            }
        }
    }
}

/// Whether the loop draws a frame after a message, which `model` already took. While the journal
/// loads, only a [`Msg::Loading`] needs one, which `loading` says.
#[must_use]
pub const fn needs_frame(model: &Model, loading: bool) -> bool {
    loading || model.seen.load.is_none()
}

/// The message of the end of the wait of `timer`. A tick takes its time from `clock` at that
/// moment.
#[must_use]
pub fn ended(timer: Timer, clock: impl Fn() -> i64) -> Msg {
    match timer {
        Timer::Tick => Msg::Tick(clock()),
        Timer::Ghost(generation) => Msg::Ghost(generation),
        Timer::Loading => Msg::Loading,
        Timer::Drafts => Msg::Drafts,
    }
}

/// Updates `model` with `msg` at the time that `clock` gives now.
pub fn step(model: &mut Model, clock: &impl Fn() -> i64, msg: Msg) -> Vec<Effect> {
    update_at(model, clock(), msg)
}

/// The effects of `msg`, as [`step`] gives them, unless the panic hook ran. The hook already
/// restored the terminal, so no key and no change acts after it.
///
/// # Errors
///
/// The error of the panic after the hook ran, and `model` does not change.
pub fn take(
    model: &mut Model,
    clock: &impl Fn() -> i64,
    msg: Msg,
    restore: &Restore,
) -> io::Result<Vec<Effect>> {
    restore.check()?;
    Ok(step(model, clock, msg))
}

/// Draws `model` on `terminal` as one synchronized update, unless the panic hook ran. The hook
/// already restored the terminal, so no new frame begins after it. A frame that began before the
/// hook can still finish on the main screen.
///
/// The begin is flushed before the frame. The panic hook writes its restore through its own
/// handle, and the buffer of `terminal` reaches the terminal later. So if the begin waited in that
/// buffer and `view` panicked, the begin would come after the restore and keep the update. The
/// update ends after the draw, which places or hides the cursor last. It also ends when the begin
/// or the draw fails.
///
/// # Errors
///
/// The error of the [`Panic`] after the hook ran, and writes nothing. Else an I/O error of the
/// terminal. If the frame and the end of the update both fail, the error of the frame, with the
/// error of the end in its message.
pub fn draw_frame<B>(
    terminal: &mut Terminal<Links<B>>,
    model: &mut Model,
    restore: &Restore,
) -> io::Result<()>
where
    B: ratatui::backend::Backend<Error = io::Error> + Write,
{
    restore.check()?;
    let table = terminal.backend().table();
    let drawn = screen::synchronize(terminal.backend_mut(), true).and_then(|()| {
        // The backend draws the cells after the closure, so it needs the links before that.
        let shown = terminal.draw(|frame| {
            view(model, frame);
            table.set(std::mem::take(&mut model.links));
        });
        shown.map(drop)
    });
    let ended = screen::synchronize(terminal.backend_mut(), false);
    screen::finish(drawn, ended)
}

#[cfg(test)]
mod tests {
    use mu_model::{Changed, StatePart};

    use super::*;

    /// The revisions of the next changes of `changes`, or `None` for [`Msg::Behind`].
    async fn next(changes: &mut Changes) -> Vec<Option<u64>> {
        let mut msgs = VecDeque::new();
        changes.next(&mut msgs).await;
        let revision = |msg| match msg {
            Msg::Core(change) => Some(change.revision),
            msg => {
                assert!(matches!(msg, Msg::Behind), "{msg:?}");
                None
            }
        };
        msgs.into_iter().map(revision).collect()
    }

    #[tokio::test]
    async fn a_full_queue_drops_a_change() {
        let (queue, mut changes) = queue(2);
        for revision in 1..=3 {
            queue.changed(Change {
                revision,
                what: Changed::Parts(vec![StatePart::Worlds]),
            });
        }
        assert_eq!(next(&mut changes).await, [None]);
        assert_eq!(next(&mut changes).await, [Some(1), Some(2)]);
    }
}
