//! The retry of the configuration fetch: when to fetch the client configuration, when to try
//! again and which failure to report. It does no IO, so a client makes each fetch and each
//! wait that it asks for.

use std::time::Duration;

use crate::events::LONGEST_WAIT;
use crate::{ClientError, backoff};

/// The store hash of the server: it changes with each change of the configuration store.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StoreHash(String);

impl StoreHash {
    /// The hash as the server gives it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for StoreHash {
    fn from(hash: String) -> Self {
        Self(hash)
    }
}

impl std::fmt::Display for StoreHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The version of a layout file, as the server gives it. A layout with no file has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutVersion(String);

impl LayoutVersion {
    /// The version in a message of the server, or none for an empty text.
    #[must_use]
    pub fn named(text: String) -> Option<Self> {
        (!text.is_empty()).then_some(Self(text))
    }

    /// The version as the server gives it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What a client does after a failed fetch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failure {
    /// Whether to report the failure: it is the first one while the configuration stays stale.
    pub report: bool,
    /// The wait before the next fetch, if no wait runs. After the wait, the client calls
    /// [`ConfigFollow::wait_ended`].
    pub wait: Option<Duration>,
}

/// The state of the fetches of the configuration. The configuration is stale while the newest
/// store hash differs from the hash of the applied configuration.
#[derive(Debug, Default)]
pub struct ConfigFollow {
    newest: Option<StoreHash>,
    applied: Option<StoreHash>,
    /// The count of the failures that asked for a wait since the configuration became stale.
    failures: usize,
    /// Whether a failure was reported since the configuration became stale.
    reported: bool,
    /// Whether a wait runs.
    waiting: bool,
}

impl ConfigFollow {
    /// A state with no hash and no applied configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records the hash of the configuration that the client applied.
    pub fn applied(&mut self, hash: StoreHash) {
        self.applied = Some(hash);
        self.calm();
    }

    /// Forgets the hash of the configuration that the client applied, so each store hash that
    /// comes counts as stale until the client applies a configuration.
    pub fn forget_applied(&mut self) {
        self.applied = None;
    }

    /// Takes the newest store hash. Gives whether to fetch: the configuration is stale.
    pub fn hash(&mut self, hash: StoreHash) -> bool {
        self.newest = Some(hash);
        let stale = self.stale();
        if !stale {
            self.calm();
        }
        stale
    }

    /// Whether a fetch that gave the configuration of `hash` is of the newest hash, so the client
    /// applies it.
    #[must_use]
    pub fn fetched(&self, hash: &StoreHash) -> bool {
        self.newest.as_ref() == Some(hash)
    }

    /// Takes a failed fetch. A failure while the configuration is not stale changes nothing. A
    /// failure while a wait runs asks for no wait and does not make the next wait longer. A client
    /// that is not accepted asks for no wait.
    pub fn failed(&mut self, error: &ClientError) -> Failure {
        if !self.stale() {
            return Failure {
                report: false,
                wait: None,
            };
        }
        let report = !std::mem::replace(&mut self.reported, true);
        if self.waiting || matches!(error, ClientError::NotAccepted(_)) {
            return Failure { report, wait: None };
        }
        let wait = backoff().nth(self.failures).unwrap_or(LONGEST_WAIT);
        self.failures = self.failures.saturating_add(1);
        self.waiting = true;
        Failure {
            report,
            wait: Some(wait),
        }
    }

    /// Takes the end of the wait. Gives whether to fetch: the configuration is still stale.
    pub fn wait_ended(&mut self) -> bool {
        self.waiting = false;
        self.stale()
    }

    /// Whether the newest store hash differs from the hash of the applied configuration.
    #[must_use]
    pub fn stale(&self) -> bool {
        self.newest.is_some() && self.newest != self.applied
    }

    /// The newest store hash, if one came.
    #[must_use]
    pub const fn newest(&self) -> Option<&StoreHash> {
        self.newest.as_ref()
    }

    /// Clears the count of the failures and the report: the configuration is not stale.
    fn calm(&mut self) {
        self.failures = 0;
        self.reported = false;
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::{Code, NotAccepted};

    /// The error of a fetch from a server that is not there.
    fn down() -> ClientError {
        ClientError::Failed {
            code: Code::Unavailable,
            message: "down".to_owned(),
        }
    }

    #[test]
    fn a_refusal_asks_for_no_fetch() {
        let mut follow = at_h1();
        follow.hash(hash("h2"));
        let refused = ClientError::NotAccepted(NotAccepted("run mu pair".to_owned()));
        assert_eq!(millis(follow.failed(&refused)), (true, None));
    }

    fn hash(name: &str) -> StoreHash {
        StoreHash(name.to_owned())
    }

    /// A state that applied the configuration of `h1`.
    fn at_h1() -> ConfigFollow {
        let mut follow = ConfigFollow::new();
        follow.hash(hash("h1"));
        follow.applied(hash("h1"));
        follow
    }

    /// A failure as its report and its wait in whole milliseconds. The waits of [`backoff`] are
    /// floats, so a wait can be a few nanoseconds over its milliseconds.
    fn millis(failure: Failure) -> (bool, Option<u128>) {
        (failure.report, failure.wait.map(|wait| wait.as_millis()))
    }

    /// Fails a fetch, then ends its wait, `count` times. Gives the failures.
    fn fail_and_wait(follow: &mut ConfigFollow, count: usize) -> Vec<Failure> {
        (0..count)
            .map(|_| {
                let failure = follow.failed(&down());
                follow.wait_ended();
                failure
            })
            .collect()
    }

    #[test]
    fn a_new_hash_asks_for_a_fetch() {
        let mut follow = at_h1();
        assert_eq!(
            (follow.hash(hash("h2")), follow.hash(hash("h1"))),
            (true, false)
        );
    }

    #[test]
    fn each_failure_waits_longer() {
        let mut follow = at_h1();
        follow.hash(hash("h2"));
        let failures: Vec<(bool, Option<u128>)> = fail_and_wait(&mut follow, 8)
            .into_iter()
            .map(millis)
            .collect();
        let mut want = vec![(true, Some(100))];
        want.extend([200, 400, 800, 1600, 3200, 5000, 5000].map(|wait| (false, Some(wait))));
        assert_eq!(failures, want);
    }

    #[test]
    fn an_apply_starts_the_waits_again() {
        let mut follow = at_h1();
        follow.hash(hash("h2"));
        fail_and_wait(&mut follow, 3);
        assert!(follow.fetched(&hash("h2")));
        follow.applied(hash("h2"));
        follow.hash(hash("h3"));
        assert_eq!(millis(follow.failed(&down())), (true, Some(100)));
    }

    #[test]
    fn a_failure_of_an_applied_hash_changes_nothing() {
        let mut follow = at_h1();
        assert_eq!(
            follow.failed(&down()),
            Failure {
                report: false,
                wait: None
            }
        );
    }

    #[test]
    fn a_hash_back_to_the_applied_one_stops_the_fetch() {
        let mut follow = at_h1();
        follow.hash(hash("h2"));
        follow.failed(&down());
        follow.hash(hash("h1"));
        assert!(!follow.wait_ended());
        follow.hash(hash("h3"));
        assert_eq!(millis(follow.failed(&down())), (true, Some(100)));
    }

    #[test]
    fn a_reply_of_an_older_hash_is_not_applied() {
        let mut follow = at_h1();
        follow.hash(hash("h2"));
        follow.hash(hash("h3"));
        assert_eq!((follow.fetched(&hash("h2")), follow.stale()), (false, true));
    }

    #[test]
    fn one_wait_at_a_time() {
        let mut follow = at_h1();
        follow.hash(hash("h2"));
        follow.failed(&down());
        assert_eq!(follow.failed(&down()).wait, None);
    }

    #[test]
    fn a_failure_during_a_wait_does_not_count() {
        let mut follow = at_h1();
        follow.hash(hash("h2"));
        follow.failed(&down());
        follow.failed(&down());
        assert!(follow.wait_ended());
        assert_eq!(millis(follow.failed(&down())), (false, Some(200)));
    }

    #[test]
    fn a_failure_during_a_wait_after_an_apply_is_reported_once() {
        let mut follow = at_h1();
        follow.hash(hash("h2"));
        follow.failed(&down());
        follow.hash(hash("h3"));
        follow.applied(hash("h3"));
        follow.hash(hash("h4"));
        let during = follow.failed(&down());
        follow.wait_ended();
        let after = follow.failed(&down());
        assert_eq!((during.report, after.report), (true, false));
    }

    /// One call of a client on the state.
    #[derive(Clone, Debug)]
    enum Step {
        /// The store hash of index `0` to `2` comes.
        Hash(usize),
        /// A fetch gives the configuration of the hash of index `0` to `2`. The client applies it
        /// if it is of the newest hash.
        Fetched(usize),
        /// A fetch fails.
        Failed,
        /// The wait ends.
        WaitEnded,
    }

    fn step() -> impl Strategy<Value = Step> {
        prop_oneof![
            (0..3usize).prop_map(Step::Hash),
            (0..3usize).prop_map(Step::Fetched),
            Just(Step::Failed),
            Just(Step::WaitEnded),
        ]
    }

    proptest! {
        /// At most one wait runs, no wait is over 5 seconds, and while the
        /// configuration stays stale at most one failure is reported.
        #[test]
        fn at_most_one_wait_runs(steps in prop::collection::vec(step(), 0..80)) {
            let names = ["h1", "h2", "h3"];
            let mut follow = at_h1();
            let mut waiting = false;
            let mut reports = 0;
            for step in steps {
                match step {
                    Step::Hash(index) => {
                        follow.hash(hash(names[index]));
                    }
                    Step::Fetched(index) => {
                        let fetched = hash(names[index]);
                        if follow.fetched(&fetched) {
                            follow.applied(fetched);
                        }
                    }
                    Step::Failed => {
                        let failure = follow.failed(&down());
                        reports += usize::from(failure.report);
                        if let Some(wait) = failure.wait {
                            prop_assert!(!waiting, "a second wait runs");
                            prop_assert!(wait <= Duration::from_secs(5), "{:?}", wait);
                            waiting = true;
                        }
                    }
                    Step::WaitEnded => {
                        if waiting {
                            waiting = false;
                            follow.wait_ended();
                        }
                    }
                }
                if !follow.stale() {
                    reports = 0;
                }
                prop_assert!(reports <= 1, "{} reports while stale", reports);
            }
        }
    }
}
