//! The half of the core that the program which makes it holds.

/// The time of the system clock, in milliseconds since the Unix epoch.
#[must_use]
pub fn system_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_millis()).ok())
        .unwrap_or(0)
}
