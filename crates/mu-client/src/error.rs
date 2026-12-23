//! The error of a call, with its kind.

use std::fmt;
use std::time::Duration;

use base64::engine::DecodePaddingMode;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig};
use base64::{Engine as _, alphabet};
use buffa::{Message as _, MessageName as _};
use connectrpc::{ConnectError, ErrorDetail};
use mu_proto::LayoutConflict;
use thiserror::Error;

use crate::config::LayoutVersion;
use crate::transport::NotAccepted;

/// A failed call. Its kind is a refusal of what the user asked, a failed call, no answer in
/// time, or a client that the server does not accept.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum ClientError {
    /// The server refused what the user asked.
    #[error("{refusal}: {message}")]
    Refused {
        /// The code of the refusal.
        refusal: Refusal,
        /// The message of the server.
        message: String,
    },
    /// The call failed for another cause, such as a server that is not there.
    #[error("{code}: {message}")]
    Failed {
        /// The code of the failure.
        code: Code,
        /// The message of the server or of the transport.
        message: String,
    },
    /// The server gave no answer within the limit.
    #[error("the server gave no answer in {}", LimitText(*limit))]
    NoAnswer {
        /// The time limit of the call.
        limit: Duration,
    },
    /// The server does not accept this client, so the client connects no more.
    #[error(transparent)]
    NotAccepted(NotAccepted),
}

impl ClientError {
    /// The text that a person reads: the message of the server alone for a refusal with a
    /// message, and else the whole text of the error.
    #[must_use]
    pub fn reason(&self) -> String {
        match self {
            Self::Refused { message, .. } if !message.is_empty() => message.clone(),
            _ => self.to_string(),
        }
    }

    /// The message of the server or of the transport, or no text for a call with no answer.
    #[must_use]
    pub fn message(&self) -> &str {
        match self {
            Self::Refused { message, .. } | Self::Failed { message, .. } => message,
            Self::NoAnswer { .. } => "",
            Self::NotAccepted(NotAccepted(text)) => text,
        }
    }

    /// The name of the code of the protocol: `deadline_exceeded` for a call with no answer, and
    /// `unauthenticated` for a client that the server does not accept.
    #[must_use]
    pub const fn code_name(&self) -> &'static str {
        match self {
            Self::Refused { refusal, .. } => refusal.as_str(),
            Self::Failed { code, .. } => code.as_str(),
            Self::NoAnswer { .. } => Code::DeadlineExceeded.as_str(),
            Self::NotAccepted(_) => Code::Unauthenticated.as_str(),
        }
    }
}

impl From<ConnectError> for ClientError {
    fn from(error: ConnectError) -> Self {
        let source = error.source_arc();
        if let Some(refused) = source.and_then(|source| source.downcast_ref().cloned()) {
            return Self::NotAccepted(refused);
        }
        let name = error.code.as_str();
        let message = error.message.unwrap_or_default();
        match Refusal::from_name(name) {
            Some(refusal) => Self::Refused { refusal, message },
            None => Self::Failed {
                code: Code::from_name(name).unwrap_or(Code::Unknown),
                message,
            },
        }
    }
}

/// Why a save of a layout did not happen.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum SaveError {
    /// The server holds another version of the layout file than the one that the save started
    /// from, so it wrote nothing.
    #[error("{message}")]
    Conflict {
        /// The version of the file that exists, or none if no file exists.
        existing: Option<LayoutVersion>,
        /// The message of the server, which names the layout.
        message: String,
    },
    /// The call failed for another cause.
    #[error(transparent)]
    Call(#[from] ClientError),
}

impl SaveError {
    /// The conflict that a detail of `error` holds, if one does.
    pub(crate) fn conflict(error: &ConnectError) -> Option<Self> {
        let conflict = error.details.iter().find_map(conflict_of)?;
        Some(Self::Conflict {
            existing: LayoutVersion::named(conflict.version),
            message: error.message.clone().unwrap_or_default(),
        })
    }
}

/// The base64 form of a detail: the Connect protocol sends no padding, and reads a detail with or
/// without it.
const DETAIL: GeneralPurpose = GeneralPurpose::new(
    &alphabet::STANDARD,
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// The [`LayoutConflict`] that `detail` holds. None for another message and for bytes that are
/// no such message.
fn conflict_of(detail: &ErrorDetail) -> Option<LayoutConflict> {
    if detail.type_url != LayoutConflict::FULL_NAME {
        return None;
    }
    let bytes = DETAIL.decode(detail.value.as_deref()?).ok()?;
    LayoutConflict::decode_from_slice(&bytes).ok()
}

/// The text of a limit: whole seconds, or milliseconds for a limit that is not whole seconds.
struct LimitText(Duration);

impl fmt::Display for LimitText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.subsec_nanos() == 0 {
            write!(f, "{} s", self.0.as_secs())
        } else {
            write!(f, "{} ms", self.0.as_millis())
        }
    }
}

/// Defines a code enum with the name of each code in the protocol.
macro_rules! codes {
    ($(#[$meta:meta])* $name:ident { $($(#[$doc:meta])* $variant:ident => $text:literal,)+ }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$doc])* $variant,)+
        }

        impl $name {
            /// Each code.
            pub const ALL: &[Self] = &[$(Self::$variant,)+];

            /// The name of the code in the protocol, such as `not_found`.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)+
                }
            }

            /// The code with the name `name`.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $($text => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

codes! {
    /// A code of a call that the server refused for what the user asked.
    Refusal {
        /// The thing that the user named does not exist.
        NotFound => "not_found",
        /// The state of the server does not allow what the user asked.
        FailedPrecondition => "failed_precondition",
        /// The user gave a bad value.
        InvalidArgument => "invalid_argument",
        /// The user gave a value out of its range.
        OutOfRange => "out_of_range",
        /// The thing that the user wants to add exists.
        AlreadyExists => "already_exists",
        /// The scope of the client does not allow the call.
        PermissionDenied => "permission_denied",
    }
}

codes! {
    /// A code of a call that failed for a cause other than what the user asked.
    Code {
        /// The call was cancelled.
        Canceled => "canceled",
        /// An error with no other code.
        Unknown => "unknown",
        /// The call did not end in time.
        DeadlineExceeded => "deadline_exceeded",
        /// A resource ran out.
        ResourceExhausted => "resource_exhausted",
        /// The call was aborted.
        Aborted => "aborted",
        /// The server does not have the call.
        Unimplemented => "unimplemented",
        /// An error inside the server.
        Internal => "internal",
        /// The server cannot be reached.
        Unavailable => "unavailable",
        /// Data was lost.
        DataLoss => "data_loss",
        /// The caller is not known.
        Unauthenticated => "unauthenticated",
    }
}

#[cfg(test)]
mod tests {
    use connectrpc::ErrorCode;

    use super::*;

    /// Every code of the protocol.
    const ALL_CODES: [ErrorCode; 16] = [
        ErrorCode::Canceled,
        ErrorCode::Unknown,
        ErrorCode::InvalidArgument,
        ErrorCode::DeadlineExceeded,
        ErrorCode::NotFound,
        ErrorCode::AlreadyExists,
        ErrorCode::PermissionDenied,
        ErrorCode::ResourceExhausted,
        ErrorCode::FailedPrecondition,
        ErrorCode::Aborted,
        ErrorCode::OutOfRange,
        ErrorCode::Unimplemented,
        ErrorCode::Internal,
        ErrorCode::Unavailable,
        ErrorCode::DataLoss,
        ErrorCode::Unauthenticated,
    ];

    const REFUSAL_NAMES: [&str; 6] = [
        "not_found",
        "failed_precondition",
        "invalid_argument",
        "out_of_range",
        "already_exists",
        "permission_denied",
    ];

    fn error_of(code: ErrorCode, message: &str) -> ClientError {
        ConnectError::new(code, message).into()
    }

    #[test]
    fn each_refusal_code_is_a_refusal() {
        let mut refusals: Vec<&str> = ALL_CODES
            .into_iter()
            .filter_map(|code| match error_of(code, "m") {
                ClientError::Refused { refusal, .. } => Some(refusal.as_str()),
                _ => None,
            })
            .collect();
        refusals.sort_unstable();
        let mut expected = REFUSAL_NAMES;
        expected.sort_unstable();
        assert_eq!(refusals, expected);
    }

    #[test]
    fn each_other_code_is_a_failed_call() {
        for code in ALL_CODES
            .into_iter()
            .filter(|code| !REFUSAL_NAMES.contains(&code.as_str()))
        {
            assert!(
                matches!(error_of(code, "m"), ClientError::Failed { code: failed, .. } if failed.as_str() == code.as_str()),
                "{}",
                code.as_str()
            );
        }
    }

    #[test]
    fn the_text_of_an_error_is_code_and_message() {
        let error = error_of(ErrorCode::NotFound, "no world alpha/zed");
        assert_eq!(error.to_string(), "not_found: no world alpha/zed");
    }

    #[test]
    fn a_refusal_with_a_message_shows_the_message() {
        let error = error_of(ErrorCode::FailedPrecondition, "alpha/aria is not connected");
        assert_eq!(error.reason(), "alpha/aria is not connected");
    }

    #[test]
    fn a_refusal_with_no_message_shows_the_whole_text() {
        let mut error = ConnectError::not_found("");
        error.message = None;
        let error = ClientError::from(error);
        assert_eq!(error.reason(), "not_found: ");
    }

    #[test]
    fn a_failed_call_shows_the_whole_text() {
        let error = error_of(ErrorCode::Unavailable, "connection refused");
        assert_eq!(error.reason(), "unavailable: connection refused");
    }

    /// The error of a save that the server refused, with a detail of the type `type_url`.
    fn refused_save(type_url: &str, value: Option<String>) -> ConnectError {
        let detail = ErrorDetail {
            type_url: type_url.to_owned(),
            value,
            debug: None,
        };
        ConnectError::new(ErrorCode::AlreadyExists, "a layout named mine exists")
            .with_detail(detail)
    }

    /// The error of a save whose detail says that the file `mine` has the version `version`.
    fn conflict_with(version: &str) -> ConnectError {
        let conflict = LayoutConflict {
            name: "mine".to_owned(),
            version: version.to_owned(),
            ..Default::default()
        };
        let detail = ErrorDetail::from_message(LayoutConflict::FULL_NAME, &conflict);
        refused_save(LayoutConflict::FULL_NAME, detail.value)
    }

    #[test]
    fn a_detail_gives_the_existing_version() {
        assert_eq!(
            SaveError::conflict(&conflict_with("0123456789abcdef")),
            Some(SaveError::Conflict {
                existing: LayoutVersion::named("0123456789abcdef".to_owned()),
                message: "a layout named mine exists".to_owned(),
            })
        );
    }

    #[test]
    fn a_detail_with_no_version_says_that_no_file_exists() {
        assert!(matches!(
            SaveError::conflict(&conflict_with("")),
            Some(SaveError::Conflict { existing: None, .. })
        ));
    }

    #[test]
    fn a_bad_detail_gives_the_error_of_the_call() {
        let good = conflict_with("v").details.remove(0).value;
        let errors = [
            refused_save("mu.v1.Plan", good),
            refused_save(LayoutConflict::FULL_NAME, None),
            refused_save(LayoutConflict::FULL_NAME, Some("no base64!".to_owned())),
            // A field with a length of 5 bytes and no byte after it.
            refused_save(LayoutConflict::FULL_NAME, Some("CgU".to_owned())),
            ConnectError::new(ErrorCode::AlreadyExists, "no detail"),
        ];
        for error in errors {
            assert_eq!(SaveError::conflict(&error), None, "{error:?}");
        }
    }

    #[test]
    fn the_text_of_no_answer_names_the_limit() {
        let texts: Vec<String> = [30_000, 1000, 1500, 999, 200]
            .into_iter()
            .map(|millis| {
                ClientError::NoAnswer {
                    limit: Duration::from_millis(millis),
                }
                .to_string()
            })
            .collect();
        assert_eq!(
            texts,
            [
                "the server gave no answer in 30 s",
                "the server gave no answer in 1 s",
                "the server gave no answer in 1500 ms",
                "the server gave no answer in 999 ms",
                "the server gave no answer in 200 ms",
            ]
        );
    }
}
