use serde_json::{json, Value};

use crate::requests::support::Fixture;

/// A one-line order of the usual customer: `quantity` of `item`.
pub fn order_body(item: Fixture, quantity: &str) -> Value {
    json!({
        "customer_id": Fixture::Customer.id(),
        "order_date": "2026-10-12",
        "currency": "IDR",
        "lines": [{
            "item_id": item.id(),
            "description": "Barang",
            "quantity": quantity,
            "unit_price": "65000",
        }],
    })
}
