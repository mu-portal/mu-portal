//! What a client tells the server about its use, and what the server tells about the others.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use futures::{Stream, StreamExt as _};
use mu_proto as proto;
use tokio::sync::watch;
use tokio::time::Instant;

use crate::events::{LONGEST_WAIT, Reopen, watch as watch_stream};
use crate::telemetry::opened;
use crate::{ClientError, JournalId, NamedWorld, PortalClient, Refusal, WorldId};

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
    pub current_world: Option<NamedWorld>,
    /// Each position that this client has. A clone shares them.
    pub positions: Arc<ReadPositions>,
    /// The name of each world of `positions`, which a report holds. A position of a world with
    /// no name here goes in no report.
    pub names: Arc<BTreeMap<WorldId, String>>,
}

/// The shortest time between two reports.
const REPORT_WAIT: Duration = Duration::from_secs(1);

/// The shortest time between two reports that differ only in the time of the last use.
const USE_WAIT: Duration = Duration::from_secs(10);

/// Who reports, and the clock of the times of the use.
#[derive(Clone, Debug)]
struct Reporter {
    device: String,
    clock: fn() -> i64,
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
            device: self.device.clone(),
            journal_id: state.journal_id.to_string(),
            used_ago_ms: u64::try_from((self.clock)() - state.used_ms).unwrap_or(0),
            current_world: state
                .current_world
                .as_ref()
                .map(|world| world.name().to_owned()),
            positions: state
                .positions
                .iter()
                .filter(|(key, seq)| is_new(*key, *seq))
                .filter_map(|((world, stream), seq)| {
                    Some(proto::ReadPosition {
                        world: state.names.get(world)?.clone(),
                        stream: stream.clone(),
                        seq: *seq,
                        ..Default::default()
                    })
                })
                .collect(),
            ..Default::default()
        }
    }

    /// The reports of one call: one now, then one after each change of `states`, with the waits
    /// between two reports. It reads the newest state at each report, so a slow connection builds
    /// no queue. It ends when the sender of `states` is gone.
    fn reports(
        self,
        states: watch::Receiver<PresenceState>,
    ) -> impl Stream<Item = proto::ReportPresenceRequest> + Send + 'static {
        let start = (self, states, None::<(PresenceState, Instant)>);
        futures::stream::unfold(start, |(reporter, mut states, last)| async move {
            if let Some((last, sent)) = &last {
                is_due(&mut states, last, *sent).await?;
            }
            let state = states.borrow_and_update().clone();
            let report = reporter.report(&state, last.as_ref().map(|(last, _)| last));
            Some((report, (reporter, states, Some((state, Instant::now())))))
        })
    }

    /// Keeps a call with the reports of `states` open through `call`. After each end it waits by
    /// [`backoff`](crate::backoff) and calls again, until the server refuses the scope of the
    /// client or does not accept the client.
    async fn run<F>(
        self,
        states: watch::Receiver<PresenceState>,
        mut call: impl FnMut(futures::stream::BoxStream<'static, proto::ReportPresenceRequest>) -> F,
    ) where
        F: Future<Output = Result<(), ClientError>>,
    {
        let mut reopen = Reopen::new();
        loop {
            reopen.pause().await;
            let start = Instant::now();
            let end = call(self.clone().reports(states.clone()).boxed()).await;
            if let Err(
                ClientError::NotAccepted(_)
                | ClientError::Refused {
                    refusal: Refusal::PermissionDenied,
                    ..
                },
            ) = end
            {
                return;
            }
            // The server answers a call only at its end, so the time says whether it was open.
            if start.elapsed() > LONGEST_WAIT {
                reopen.reached();
            }
            reopen.failed();
        }
    }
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
    /// Reports each change of `states` to the server, as the client on `device` with the clock
    /// `clock`. The device is attached while this future runs. It ends when the server refuses the
    /// scope of the client or does not accept the client, and opens the call again after each
    /// other end.
    pub async fn report_presence(
        &self,
        device: String,
        clock: fn() -> i64,
        states: watch::Receiver<PresenceState>,
    ) {
        let reporter = Reporter { device, clock };
        reporter
            .run(states, |reports| async {
                let end = self.services.play.report_presence(reports).await;
                end.map(drop).map_err(ClientError::from)
            })
            .await;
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

    use futures::FutureExt as _;

    use super::*;

    fn reporter() -> Reporter {
        Reporter {
            device: "laptop".to_owned(),
            clock: || 5_000,
        }
    }

    /// A state with the position `seq` of the main stream of `alpha/aria`.
    fn at(seq: u64) -> PresenceState {
        let aria = WorldId::from_number(1);
        PresenceState {
            journal_id: "journal".to_owned().into(),
            used_ms: 1_000,
            current_world: Some(NamedWorld::new(aria, "alpha/aria")),
            positions: Arc::new(BTreeMap::from([((aria, "main".to_owned()), seq)])),
            names: Arc::new(BTreeMap::from([(aria, "alpha/aria".to_owned())])),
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
        let bryn = NamedWorld::new(WorldId::from_number(2), "beta/bryn");
        states.send_modify(|state| state.current_world = Some(bryn));
        let report = reports.next().now_or_never().flatten();
        let world = report.and_then(|report| report.current_world);
        assert_eq!(world.as_deref(), Some("beta/bryn"));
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
        tokio::time::timeout(Duration::from_secs(60), run)
            .await
            .expect("the end of the reports");
        assert_eq!(ends, []);
    }
}
