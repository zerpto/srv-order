use std::collections::BTreeMap;

use sea_orm::prelude::Decimal;
use uuid::Uuid;

use super::FulfilledLine;

/// The quantities summed per order line, grouped by order. Sorted, so two
/// events naming the same orders take their row locks in the same order.
#[must_use]
pub fn by_order(lines: &[FulfilledLine]) -> BTreeMap<Uuid, BTreeMap<Uuid, Decimal>> {
    let mut orders: BTreeMap<Uuid, BTreeMap<Uuid, Decimal>> = BTreeMap::new();
    for line in lines {
        *orders
            .entry(line.order_id)
            .or_default()
            .entry(line.order_line_id)
            .or_default() += line.quantity;
    }
    orders
}
