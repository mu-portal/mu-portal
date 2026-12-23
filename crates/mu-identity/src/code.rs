//! The code of a pairing: six digits that a person compares on both sides.

use std::fmt;

use rustls::{ConnectionCommon, Error};

/// The label of the bytes behind the code.
const LABEL: &[u8] = b"EXPORTER-mu-pairing-code";

/// The code of one connection. Both sides compute it, and no message carries it. Its `Debug`
/// does not show it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Code([u8; 8]);

impl Code {
    /// The code of `connection`, after its handshake.
    ///
    /// # Errors
    ///
    /// An [`Error`] before the end of the handshake.
    pub fn of<Data>(connection: &ConnectionCommon<Data>) -> Result<Self, Error> {
        connection
            .export_keying_material([0; 8], LABEL, None)
            .map(Self)
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:06}", u64::from_be_bytes(self.0) % 1_000_000)
    }
}

impl fmt::Debug for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Code")
    }
}
