use serde_json::{json, Value};

use crate::requests::support::Fixture;

/// A small order of the usual vendor, dated `date`.
pub fn order_body(date: &str) -> Value {
    json!({
        "vendor_id": Fixture::Vendor.id(),
        "order_date": date,
        "currency": "IDR",
        "lines": [{
            "description": "Kertas",
            "quantity": "1",
            "unit_price": "100",
            "account_id": Fixture::ExpenseAccount.id(),
        }],
    })
}
