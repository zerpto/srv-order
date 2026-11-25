use zerpto_core::http::problem::Problem;

use crate::models::order_lines::LineError;

impl From<LineError> for Problem {
    fn from(err: LineError) -> Self {
        match err {
            LineError::UnknownItem => Self::unprocessable(
                "unknown_item",
                "A line uses an item that does not exist or is archived.",
            )
            .field("lines"),
            LineError::UnknownTaxRate => Self::unprocessable(
                "unknown_tax_rate",
                "A line uses a tax rate that does not exist.",
            )
            .field("lines"),
            LineError::UnknownAccount => Self::unprocessable(
                "unknown_account",
                "A line needs an active account that accepts postings, or an item that has one.",
            )
            .field("lines"),
            LineError::CurrencyMismatch => Self::unprocessable(
                "currency_mismatch",
                "Orders must be in the tenant's base currency.",
            )
            .field("currency"),
            LineError::AmountTooLarge => {
                Self::unprocessable("invalid_line", "An amount on the order is too large.")
                    .field("lines")
            }
        }
    }
}
