use validator::ValidationError;
use zerpto_core::http::nullable::Nullable;

use super::optional_date;

/// [`optional_date`] for a field that can be left out or cleared with `null`.
///
/// # Errors
///
/// `invalid_date`.
pub fn nullable_date(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(date) => optional_date(date),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}
