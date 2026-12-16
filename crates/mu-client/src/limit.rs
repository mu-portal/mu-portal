//! The time limit of a call.

use std::time::Duration;

use crate::ClientError;

/// The default time limit of a call that gives one answer. It must stay above the longest send
/// of the server, two writes to the game at the write timeout of `mu-core`, so that the answer of
/// the server comes first when the game is slow.
pub const CALL_LIMIT: Duration = Duration::from_secs(30);

/// The output of `future`, or [`ClientError::NoAnswer`] if `limit` ends first. A caller puts
/// several calls under one limit with one future that makes them all.
///
/// # Errors
///
/// [`ClientError::NoAnswer`] with `limit`, if the limit ends first.
pub async fn within<F: Future>(limit: Duration, future: F) -> Result<F::Output, ClientError> {
    tokio::time::timeout(limit, future)
        .await
        .map_err(|_| ClientError::NoAnswer { limit })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A call that answers `answer` after `after`.
    async fn answer_after(after: Duration, answer: u32) -> u32 {
        tokio::time::sleep(after).await;
        answer
    }

    #[tokio::test(start_paused = true)]
    async fn a_call_that_never_ends_gets_no_answer() {
        let result = within(CALL_LIMIT, std::future::pending::<()>()).await;
        assert_eq!(
            result.map_err(|error| error.to_string()),
            Err("the server gave no answer in 30 s".to_owned())
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_answer_near_the_limit() {
        let step = Duration::from_millis(1);
        let before = within(CALL_LIMIT, answer_after(CALL_LIMIT.saturating_sub(step), 1)).await;
        let after = within(CALL_LIMIT, answer_after(CALL_LIMIT + step, 1)).await;
        assert_eq!(
            (before, after),
            (Ok(1), Err(ClientError::NoAnswer { limit: CALL_LIMIT }))
        );
    }

    #[tokio::test(start_paused = true)]
    async fn several_calls_under_one_limit() {
        let limit = Duration::from_secs(1);
        let start = tokio::time::Instant::now();
        let both = within(limit, async {
            answer_after(Duration::from_millis(600), 1).await;
            std::future::pending::<u32>().await
        })
        .await;
        assert_eq!(
            (both, start.elapsed() >= limit, start.elapsed() < limit * 2),
            (Err(ClientError::NoAnswer { limit }), true, true)
        );
    }
}
