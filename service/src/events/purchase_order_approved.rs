use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QueryOrder};
use serde_json::json;
use zerpto_core::{
    events::{envelope::EventEnvelope, outbox},
    helpers::format_amount,
};

use crate::models::{purchase_order_lines, purchase_orders::Model};

/// Records `purchase_order.approved` (subject `zerpto.order.purchase_order.approved`) in the
/// outbox.
///
/// Pass the **same transaction** that moves the order to `approved`, so both commit or
/// neither does. Ids are plain UUIDs and amounts decimal strings.
///
/// # Errors
///
/// When a query fails.
pub async fn purchase_order_approved<C: ConnectionTrait>(
    db: &C,
    order: &Model,
) -> Result<(), DbErr> {
    let lines = purchase_order_lines::Entity::find()
        .filter(purchase_order_lines::Column::TenantId.eq(order.tenant_id))
        .filter(purchase_order_lines::Column::PurchaseOrderId.eq(order.id))
        .order_by_asc(purchase_order_lines::Column::Position)
        .all(db)
        .await?;
    let data = json!({
        "tenant_id": order.tenant_id.hyphenated().to_string(),
        "purchase_order_id": order.id.hyphenated().to_string(),
        "number": order.number,
        "vendor_id": order.vendor_id.hyphenated().to_string(),
        "order_date": order.order_date.to_string(),
        "expected_date": order.expected_date.map(|date| date.to_string()),
        "currency": order.currency,
        "subtotal": format_amount(&order.subtotal),
        "tax_total": format_amount(&order.tax_total),
        "total": format_amount(&order.total),
        // The approval that covered the order; null when no rule did and it was approved at once.
        "approval_id": order.approval_id.map(|id| id.hyphenated().to_string()),
        "lines": lines.iter().map(|line| json!({
            "line_id": line.id.hyphenated().to_string(),
            "item_id": line.item_id.map(|id| id.hyphenated().to_string()),
            "description": line.description,
            "quantity": format_amount(&line.quantity),
            "unit_price": format_amount(&line.unit_price),
            "line_total": format_amount(&line.line_total),
        })).collect::<Vec<_>>(),
    });
    let envelope = EventEnvelope::new(
        "purchase_order.approved",
        Some(order.tenant_id.hyphenated().to_string()),
        data,
    );
    outbox::Model::enqueue(db, "zerpto.order.purchase_order.approved", &envelope).await?;
    Ok(())
}
