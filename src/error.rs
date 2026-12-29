//! Error types for `nsh-hwinfo` with stable NSH error codes.

#![forbid(unsafe_code)]

use std::fmt;

#[cfg(feature = "nsh")]
use nsh_core::element::{JsError, codes};

/// Error returned by `nsh-hwinfo` operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HwInfoError {
    /// App capabilities do not grant `capabilities.application`.
    AccessDenied {
        /// Human-readable reason.
        message: String,
        /// Operation name that was denied.
        operation: String,
    },
    /// Requested hardware subsystem or probe is unavailable on this platform.
    Unavailable(String),
    /// Failed to parse hardware table or OS telemetry payload.
    Parse(String),
}

impl HwInfoError {
    /// Returns the stable error code associated with this error.
    pub fn code(&self) -> &'static str {
        match self {
            Self::AccessDenied { .. } => "ERR_ACCESS_DENIED",
            Self::Unavailable(_) => "ERR_UNAVAILABLE",
            Self::Parse(_) => "EINVAL",
        }
    }
}

impl fmt::Display for HwInfoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AccessDenied { message, .. } | Self::Unavailable(message) | Self::Parse(message) => {
                f.write_str(message)
            },
        }
    }
}

impl std::error::Error for HwInfoError {}

#[cfg(feature = "nsh")]
impl From<HwInfoError> for JsError {
    fn from(error: HwInfoError) -> Self {
        match error {
            HwInfoError::AccessDenied { message, operation } => {
                JsError::access_denied(message, "application", operation)
            },
            HwInfoError::Unavailable(message) => JsError::Error(message).with_code(codes::UNAVAILABLE),
            HwInfoError::Parse(message) => JsError::Type(message).with_code("EINVAL"),
        }
    }
}
