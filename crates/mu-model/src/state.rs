//! The state of the core: one sub-model for each file of the folder `state`. A sub-model keeps its
//! fields private, so only its own methods change it.

#[expect(
    clippy::must_use_candidate,
    clippy::new_without_default,
    reason = "the terminal client reads the sub-model until the core holds it"
)]
pub(crate) mod layout_set;
pub(crate) mod lines;
#[expect(
    clippy::must_use_candidate,
    reason = "the terminal client reads the sub-model until the core holds it"
)]
pub(crate) mod notices;
#[expect(
    clippy::must_use_candidate,
    reason = "the terminal client reads the sub-model until the core holds it"
)]
pub(crate) mod session;
