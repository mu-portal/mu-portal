//! Fake games for `mu`. They stand in for a real game in tests and behind the
//! `--fake-world` flag.

#[cfg(any(test, feature = "certificates"))]
pub mod certificates;
#[cfg(any(test, feature = "contract"))]
pub mod contract;
pub mod memory;
pub mod scripted;

pub use memory::{ConnectGate, FakeGame, FakeTransport, WRONG_LOGIN};
pub use scripted::{Handshake, Listening, RefusedPort, Script, ScriptedGame, Step, local_listener};
