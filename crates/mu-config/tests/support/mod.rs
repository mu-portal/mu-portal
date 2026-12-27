//! Helpers that the tests of `layout` and `stream` share.

#![allow(dead_code, reason = "each test binary uses a part of this module")]

use mu_config::layout::BlockName;
use proptest::prelude::*;

/// The block name `text`.
pub fn name_of(text: &str) -> BlockName {
    BlockName::new(text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// The text of a pattern: a glob of `a` to `c`, `*` and `?`, then also `0` to `9` and `-`.
pub fn glob() -> impl Strategy<Value = String> {
    "[a-c*?][a-c0-9*?-]{0,3}"
}
