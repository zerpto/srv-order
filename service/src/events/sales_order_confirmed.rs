use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QueryOrder};
use serde_json::json;
use zerpto_core::{
    events::{envelope::EventEnvelope, outbox},
    helpers::format_amount,
};

use crate::models::{sales_order_lines, sales_orders::Model};

/// Records `sales_order.confirmed` (subject `zerpto.order.sales_order.confirmed`) in the outbox.
///
/// Pass the **same transaction** that moves the order to `confirmed`. Ids are plain UUIDs and
/// amounts decimal strings.
///
/// # Errors
///
/// When a query fails.
pub async fn sales_order_confirmed<C: ConnectionTrait>(db: &C, order: &Model) -> Result<(), DbErr> {
    let lines = sales_order_lines::Entity::find()
        .filter(sales_order_lines::Column::TenantId.eq(order.tenant_id))
        .filter(sales_order_lines::Column::SalesOrderId.eq(order.id))
        .order_by_asc(sales_order_lines::Column::Position)
        .all(db)
        .await?;
    let data = json!({
        "tenant_id": order.tenant_id.hyphenated().to_string(),
        "sales_order_id": order.id.hyphenated().to_string(),
        "number": order.number,
        "customer_id": order.customer_id.hyphenated().to_string(),
        "order_date": order.order_date.to_string(),
        "delivery_date": order.delivery_date.map(|date| date.to_string()),
        "currency": order.currency,
        "subtotal": format_amount(&order.subtotal),
        "tax_total": format_amount(&order.tax_total),
        "total": format_amount(&order.total),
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
        "sales_order.confirmed",
        Some(order.tenant_id.hyphenated().to_string()),
        data,
    );
    outbox::Model::enqueue(db, "zerpto.order.sales_order.confirmed", &envelope).await?;
    Ok(())
}
