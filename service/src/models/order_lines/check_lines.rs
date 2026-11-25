use std::collections::BTreeSet;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{
    line_account::line_account, line_item::line_item, price_lines, LineKind, NewLine, PricedLines,
};
use crate::{grpc::peers, http::IdKind};

/// Asks inventory about the items and accounting about the accounts the lines
/// use, then prices the lines. Calls peers, so never run it inside a database
/// transaction.
///
/// # Errors
///
/// `422` for a refused line, `503` when a peer cannot answer.
pub async fn check_lines(
    ctx: &AppContext,
    tenant_id: Uuid,
    kind: LineKind,
    lines: Vec<NewLine>,
) -> Result<PricedLines, Problem> {
    let item_ids: BTreeSet<Uuid> = lines
        .iter()
        .filter_map(|line| line.item_id.as_deref())
        .filter_map(|id| IdKind::Item.ids().parse(id))
        .collect();
    let item_ids: Vec<Uuid> = item_ids.into_iter().collect();
    let items = peers::items(ctx, tenant_id, &item_ids).await?;

    // A line whose item is refused is reported by `price_lines`.
    let account_ids: BTreeSet<Uuid> = lines
        .iter()
        .filter_map(|line| {
            let item = line_item(line, &items).ok().flatten();
            line_account(line, item.map(|(_, item)| item), kind)
        })
        .collect();
    let account_ids: Vec<Uuid> = account_ids.into_iter().collect();
    let accounts = peers::postable_accounts(ctx, tenant_id, &account_ids).await?;

    Ok(price_lines(lines, kind, &items, &accounts)?)
}
