//! What a client tells the server about its use, and what the server tells about the others.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use futures::{FutureExt as _, Stream, StreamExt as _};
use mu_proto as proto;
use proto::__buffa::oneof::report_presence_request::Current;
use tokio::sync::watch;
use tokio::time::Instant;

use crate::events::{LONGEST_WAIT, Reopen, watch as watch_stream};
use crate::telemetry::opened;
use crate::{ClientError, Code, JournalId, PortalClient, Refusal, SurfaceId, WorldId};

/// The number of the last event that the person read, by the world and the stream.
pub type ReadPositions = BTreeMap<(WorldId, String), u64>;

/// What a client tells the server about its use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PresenceState {
    /// The journal of the positions, or an empty id before the client knows it.
    pub journal_id: JournalId,
    /// The time of the last use, in milliseconds since the Unix epoch.
    pub used_ms: i64,
    /// The current world.
    pub current_world: Option<WorldId>,
    /// Each position that this client has. A clone shares them.
    pub positions: Arc<ReadPositions>,
}

/// The shortest time between two reports.
const REPORT_WAIT: Duration = Duration::from_secs(1);

/// The shortest time between two reports that differ only in the time of the last use.
const USE_WAIT: Duration = Duration::from_secs(10);

/// The longest wait for the last report, after the end of the client.
const END_WAIT: Duration = Duration::from_millis(500);

/// What the reports of a client have in common.
#[derive(Clone, Debug)]
pub(crate) struct Reporter {
    /// The clock of the times of the use.
    pub(crate) clock: fn() -> i64,
    /// The surface that the client runs.
    pub(crate) surface: SurfaceId,
}

impl Reporter {
    /// The report of `state` after the report of `last`, or the first report of a call.
    fn report(
        &self,
        state: &PresenceState,
        last: Option<&PresenceState>,
    ) -> proto::ReportPresenceRequest {
        let last = last.filter(|last| last.journal_id == state.journal_id);
        let is_new = |key, seq| last.and_then(|last| last.positions.get(key)) != Some(seq);
        proto::ReportPresenceRequest {
            surface_id: self.surface.to_string(),
            journal_id: state.journal_id.to_string(),
            used_ago_ms: u64::try_from((self.clock)() - state.used_ms).unwrap_or(0),
            current: Some(match state.current_world {
                Some(world) => Current::CurrentWorldId(world.to_string()),
                None => proto::NoCurrentWorld::default().into(),
            }),
            positions: state
                .positions
                .iter()
                .filter(|(key, seq)| is_new(*key, *seq))
                .map(|((world, stream), seq)| proto::ReadPosition {
                    world_id: world.to_string(),
                    stream: stream.clone(),
                    seq: *seq,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    /// The reports of one call: one now, then one after each change of `states`, with the waits
    /// between two reports. It reads the newest state at each report, so a slow connection builds
    /// no queue. When the sender of `states` is gone, the newest state goes out at once if no report
    /// held it, and the reports end.
    fn reports(
        self,
        states: watch::Receiver<PresenceState>,
    ) -> impl Stream<Item = proto::ReportPresenceRequest> + Send + 'static {
        let start = (self, states, None::<(PresenceState, Instant)>);
        futures::stream::unfold(start, |(reporter, mut states, last)| async move {
            if let Some((last, sent)) = &last {
                let is_gone = is_due(&mut states, last, *sent).await.is_none();
                if is_gone && *states.borrow() == *last {
                    return None;
                }
            }
            let state = states.borrow_and_update().clone();
            let report = reporter.report(&state, last.as_ref().map(|(last, _)| last));
            Some((report, (reporter, states, Some((state, Instant::now())))))
        })
    }

    /// Keeps a call with the reports of `states` open through `call`. After each end it waits by
    /// [`backoff`](crate::backoff) and calls again. The end of the sender of `states` ends a wait, and
    /// the backoff starts again. The future ends after the sender is gone: with the answer to the last
    /// report, or after [`END_WAIT`]. A server that refuses the scope of
    /// the client, or does not accept the client, gets no more calls.
    async fn run<F>(
        self,
        states: watch::Receiver<PresenceState>,
        call: impl FnMut(futures::stream::BoxStream<'static, proto::ReportPresenceRequest>) -> F,
    ) where
        F: Future<Output = Result<(), ClientError>>,
    {
        let late = async {
            gone(states.clone()).await;
            tokio::time::sleep(END_WAIT).await;
        };
        let calls = async {
            self.calls(states.clone(), call).await;
            gone(states.clone()).await;
        };
        tokio::select! {
            () = calls => {}
            () = late => {}
        }
    }

    /// The calls of [`Self::run`], until the sender of `states` is gone and a call ended well, or
    /// until no later call can work.
    async fn calls<F>(
        self,
        states: watch::Receiver<PresenceState>,
        mut call: impl FnMut(futures::stream::BoxStream<'static, proto::ReportPresenceRequest>) -> F,
    ) where
        F: Future<Output = Result<(), ClientError>>,
    {
        let mut reopen = Reopen::new();
        let mut is_ending = false;
        loop {
            tokio::select! {
                biased;
                () = reopen.pause() => {}
                () = gone(states.clone()), if !is_ending => {
                    is_ending = true;
                    reopen = Reopen::new();
                }
            }
            let start = Instant::now();
            let end = call(self.clone().reports(states.clone()).boxed()).await;
            match end {
                Err(
                    ClientError::NotAccepted(_)
                    | ClientError::Refused {
                        refusal: Refusal::PermissionDenied,
                        ..
                    },
                ) => return,
                Ok(()) if gone(states.clone()).now_or_never().is_some() => return,
                Ok(()) | Err(_) => {}
            }
            // The server answers a call only at its end, so the time says whether it was open.
            if start.elapsed() > LONGEST_WAIT {
                reopen.reached();
            }
            reopen.failed();
        }
    }
}

/// Waits until the sender of `states` is gone.
pub(crate) async fn gone(mut states: watch::Receiver<PresenceState>) {
    while states.changed().await.is_ok() {}
}

/// Waits until a report after the one of `last` at `sent` is due. None after the end of the sender.
async fn is_due(
    states: &mut watch::Receiver<PresenceState>,
    last: &PresenceState,
    sent: Instant,
) -> Option<()> {
    loop {
        let due = {
            let state = states.borrow_and_update();
            let is_only_use = PresenceState {
                used_ms: last.used_ms,
                ..state.clone()
            } == *last;
            match (*state == *last, is_only_use) {
                (true, _) => None,
                (false, true) => Some(sent + USE_WAIT),
                (false, false) => Some(sent + REPORT_WAIT),
            }
        };
        let Some(due) = due else {
            states.changed().await.ok()?;
            continue;
        };
        tokio::select! {
            () = tokio::time::sleep_until(due) => return Some(()),
            changed = states.changed() => changed.ok()?,
        }
    }
}

impl PortalClient {
    /// Reports each change of `states` to the server with `reporter`, as [`Reporter::run`] says. The
    /// device of this client is attached while this future runs.
    pub(crate) async fn report_presence(
        &self,
        reporter: Reporter,
        states: watch::Receiver<PresenceState>,
    ) {
        reporter
            .run(states, |reports| async {
                let end = self.services.play.report_presence(reports).await;
                end.map(drop).map_err(ClientError::from)
            })
            .await;
    }

    /// What the server has now about the devices, their surfaces and what the person saw.
    ///
    /// # Errors
    ///
    /// A [`ClientError`] if the call fails.
    pub async fn presence_now(&self) -> Result<proto::WatchPresenceResponse, ClientError> {
        let request = proto::WatchPresenceRequest::default();
        let open = self.services.view.watch_presence(request);
        let mut messages = opened(proto::VIEW_SERVICE_WATCH_PRESENCE_SPEC, open).await?;
        let first = messages.stream.message().await;
        let first = messages.read(first)?.ok_or_else(|| ClientError::Failed {
            code: Code::Internal,
            message: "the server gave no presence".to_owned(),
        })?;
        Ok(first.to_owned_message())
    }

    /// Each message about the devices and what the person saw. The stream ends only when the server
    /// does not accept this client. After an error or a clean end, it waits by
    /// [`backoff`](crate::backoff) and opens again, and the first message holds everything.
    pub fn presence(&self) -> impl Stream<Item = proto::WatchPresenceResponse> + Send + 'static {
        let services = Arc::clone(&self.services);
        watch_stream(move || {
            let services = Arc::clone(&services);
            async move {
                let open = services
                    .view
                    .watch_presence(proto::WatchPresenceRequest::default());
                let messages = opened(proto::VIEW_SERVICE_WATCH_PRESENCE_SPEC, open).await?;
                Ok(futures::stream::unfold(messages, |mut messages| async {
                    let message = messages.stream.message().await;
                    let message = messages.read(message).transpose()?;
                    Some((message.map(|message| message.to_owned_message()), messages))
                })
                .boxed())
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    fn reporter() -> Reporter {
        Reporter {
            clock: || 5_000,
            surface: SurfaceId::from_number(3),
        }
    }

    /// A state with the position `seq` of the main stream of `alpha/aria`.
    fn at(seq: u64) -> PresenceState {
        let aria = WorldId::from_number(1);
        PresenceState {
            journal_id: "journal".to_owned().into(),
            used_ms: 1_000,
            current_world: Some(aria),
            positions: Arc::new(BTreeMap::from([((aria, "main".to_owned()), seq)])),
        }
    }

    fn seqs(report: &proto::ReportPresenceRequest) -> Vec<u64> {
        report.positions.iter().map(|each| each.seq).collect()
    }

    /// The state channel of a client, and its reports after the first one.
    async fn reporting() -> (
        watch::Sender<PresenceState>,
        impl Stream<Item = proto::ReportPresenceRequest> + Unpin,
    ) {
        let (states, receiver) = watch::channel(at(1));
        let mut reports = reporter().reports(receiver).boxed();
        let first = reports.next().await.expect("the first report");
        assert_eq!((seqs(&first), first.used_ago_ms), (vec![1], 4_000));
        (states, reports)
    }

    /// The next report, and the whole seconds until it came.
    async fn next(
        reports: &mut (impl Stream<Item = proto::ReportPresenceRequest> + Unpin),
    ) -> (proto::ReportPresenceRequest, u64) {
        let start = Instant::now();
        let report = reports.next().await.expect("a report");
        (report, start.elapsed().as_secs())
    }

    #[tokio::test(start_paused = true)]
    async fn many_lines_make_one_report() {
        let (states, mut reports) = reporting().await;
        for seq in 2..=100 {
            states.send_replace(at(seq));
        }
        let (report, seconds) = next(&mut reports).await;
        assert_eq!((seqs(&report), seconds), (vec![100], 1));
        assert!(reports.next().now_or_never().is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn only_keys_wait_ten_seconds() {
        let (states, mut reports) = reporting().await;
        for second in 1..=9 {
            tokio::time::advance(Duration::from_secs(1)).await;
            states.send_modify(|state| state.used_ms = 1_000 + second);
            assert!(reports.next().now_or_never().is_none(), "{second}");
        }
        // The report comes 10 seconds after the one before, and 1 second after the last key.
        let (report, seconds) = next(&mut reports).await;
        assert_eq!(
            (seqs(&report), report.used_ago_ms, seconds),
            (vec![], 3_991, 1)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn nothing_goes_out_while_nothing_changes() {
        let (states, mut reports) = reporting().await;
        let hour = Duration::from_secs(3_600);
        let wait = tokio::time::timeout(hour, reports.next()).await;
        assert!(wait.is_err());
        // The same state again is no change.
        states.send_replace(at(1));
        let wait = tokio::time::timeout(hour, reports.next()).await;
        assert!(wait.is_err());
    }

    #[tokio::test(start_paused = true)]
    async fn a_new_world_goes_out_at_once() {
        let (states, mut reports) = reporting().await;
        tokio::time::advance(REPORT_WAIT).await;
        let bryn = WorldId::from_number(2);
        states.send_modify(|state| state.current_world = Some(bryn));
        let report = reports.next().now_or_never().flatten();
        let current = report.and_then(|report| report.current);
        assert_eq!(current, Some(Current::CurrentWorldId(bryn.to_string())));
    }

    #[tokio::test(start_paused = true)]
    async fn the_first_report_of_a_call_holds_each_position() {
        let (_states, receiver) = watch::channel(at(7));
        let calls = Mutex::new(Vec::new());
        let run = reporter().run(receiver, |mut reports| {
            let calls = &calls;
            async move {
                let first = reports.next().await.expect("the first report");
                calls.lock().unwrap().push(seqs(&first));
                Ok(())
            }
        });
        let end = tokio::time::timeout(Duration::from_millis(350), run).await;
        assert!(end.is_err());
        // The waits before the second and the third call are 100 and 200 milliseconds.
        assert_eq!(*calls.lock().unwrap(), [[7], [7], [7]]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_refusal_for_the_scope_ends_the_reports() {
        let (_states, receiver) = watch::channel(at(1));
        let mut ends = vec![
            ClientError::Refused {
                refusal: Refusal::PermissionDenied,
                message: String::new(),
            },
            ClientError::Failed {
                code: crate::Code::Unavailable,
                message: String::new(),
            },
        ];
        let run = reporter().run(receiver, |_| {
            let end = ends.pop().expect("no call after the refusal");
            async { Err(end) }
        });
        // The client still runs, so the future does too.
        let end = tokio::time::timeout(Duration::from_secs(60), run).await;
        assert!(end.is_err());
        assert_eq!(ends, []);
    }

    #[tokio::test(start_paused = true)]
    async fn the_last_report_goes_out_at_the_end() {
        let (states, mut reports) = reporting().await;
        let bryn = WorldId::from_number(2);
        states.send_modify(|state| state.current_world = Some(bryn));
        drop(states);
        let (last, seconds) = next(&mut reports).await;
        let current = Some(Current::CurrentWorldId(bryn.to_string()));
        assert_eq!((last.current, seconds), (current, 0));
        assert!(reports.next().await.is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn an_end_during_a_long_wait_sends_the_last_report_at_once() {
        let (states, receiver) = watch::channel(at(1));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&calls);
        let run = tokio::spawn(reporter().run(receiver, move |mut reports| {
            let calls = Arc::clone(&kept);
            async move {
                let first = reports.next().await.expect("the first report");
                calls.lock().unwrap().push((first.current, Instant::now()));
                Err(ClientError::Failed {
                    code: crate::Code::Unavailable,
                    message: String::new(),
                })
            }
        }));
        // The fifth call is due 1500 milliseconds after the first one.
        tokio::time::sleep(Duration::from_millis(750)).await;
        assert_eq!(calls.lock().unwrap().len(), 4);
        let bryn = WorldId::from_number(2);
        states.send_modify(|state| state.current_world = Some(bryn));
        let end = Instant::now();
        drop(states);
        run.await.expect("the end of the reports");
        assert_eq!(end.elapsed(), END_WAIT);
        let current = Some(Current::CurrentWorldId(bryn.to_string()));
        assert_eq!(calls.lock().unwrap().get(4), Some(&(current, end)));
    }

    #[tokio::test(start_paused = true)]
    async fn an_end_with_no_change_sends_no_report() {
        let (states, mut reports) = reporting().await;
        drop(states);
        assert!(reports.next().await.is_none());
    }

    /// The time from the end of the client to the end of its reports, with a server that answers
    /// `after` the last report.
    async fn end_of(after: Duration) -> Duration {
        let (states, receiver) = watch::channel(at(1));
        let run = tokio::spawn(reporter().run(receiver, move |mut reports| async move {
            while reports.next().await.is_some() {}
            tokio::time::sleep(after).await;
            Ok(())
        }));
        tokio::time::sleep(REPORT_WAIT).await;
        let end = Instant::now();
        drop(states);
        run.await.expect("the end of the reports");
        end.elapsed()
    }

    #[tokio::test(start_paused = true)]
    async fn the_end_waits_for_the_answer_to_the_last_report() {
        let answer = Duration::from_millis(200);
        assert_eq!(end_of(answer).await, answer);
    }

    #[tokio::test(start_paused = true)]
    async fn a_server_that_does_not_answer_holds_the_end_for_half_a_second() {
        assert_eq!(end_of(Duration::from_secs(60)).await, END_WAIT);
    }
}
