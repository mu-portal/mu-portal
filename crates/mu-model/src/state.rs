//! The state of the core: one sub-model for each file of the folder `state`. A sub-model keeps its
//! fields private, so only its own methods change it.

pub(crate) mod lines;
