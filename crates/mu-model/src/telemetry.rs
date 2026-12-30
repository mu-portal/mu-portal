//! The counts of the changes that the listener gets, and of the steps of the file of the drafts. No
//! field holds a text of a line, a command or the name of a world.

use std::time::Duration;

use mu_client::METRICS_TARGET;

use crate::edge::Changed;

/// Counts one change of the kind `what`, which the listener took in `took`.
pub(crate) fn heard(what: &'static str, took: Duration) {
    tracing::event!(
        target: METRICS_TARGET,
        tracing::Level::INFO,
        "monotonic_counter.mu.client.changes" = 1_u64,
        mu.change = what,
    );
    tracing::event!(
        target: METRICS_TARGET,
        tracing::Level::INFO,
        "histogram.mu.client.listener.duration" = took.as_secs_f64() * 1000.0,
    );
}

/// Counts one step of the file of the drafts, which worked if `ok` is true.
pub(crate) fn drafted(ok: bool) {
    tracing::event!(
        target: METRICS_TARGET,
        tracing::Level::INFO,
        "monotonic_counter.mu.client.drafts" = 1_u64,
        mu.draft.outcome = if ok { "ok" } else { "error" },
    );
}

/// The kind of `changed` in a count.
pub(crate) const fn kind_of(changed: &Changed) -> &'static str {
    match changed {
        Changed::Lines(_) => "lines",
        Changed::Parts(_) => "parts",
    }
}
