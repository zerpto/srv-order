use std::{collections::HashMap, hash::BuildHasher};

use sea_orm::prelude::Decimal;
use uuid::Uuid;

use super::{
    line_account::line_account, line_item::line_item, LineError, LineKind, NewLine, PricedLine,
    PricedLines,
};
use crate::grpc::peers::PeerItem;

/// Checks each line against what the peers said about the tenant's items and
/// accounts, and works out the amounts. There are no tax rates yet, so no line
/// carries tax.
///
/// # Errors
///
/// The first refused line's [`LineError`].
pub fn price_lines<S: BuildHasher, T: BuildHasher>(
    lines: Vec<NewLine>,
    kind: LineKind,
    items: &HashMap<Uuid, PeerItem, S>,
    accounts: &HashMap<Uuid, bool, T>,
) -> Result<PricedLines, LineError> {
    let mut priced = Vec::with_capacity(lines.len());
    for line in lines {
        if line.tax_rate_id.is_some() {
            return Err(LineError::UnknownTaxRate);
        }
        let item = line_item(&line, items)?;
        let account_id = line_account(&line, item.map(|(_, item)| item), kind)
            .filter(|id| accounts.get(id).copied().unwrap_or(false))
            .ok_or(LineError::UnknownAccount)?;
        let subtotal = line
            .quantity
            .checked_mul(line.unit_price)
            .ok_or(LineError::AmountTooLarge)?
            .round_dp(2);
        priced.push(PricedLine {
            item_id: item.map(|(id, _)| id),
            account_id,
            description: line.description,
            quantity: line.quantity,
            unit_price: line.unit_price,
            subtotal,
            tax: Decimal::ZERO,
        });
    }
    PricedLines::of(priced)
}
