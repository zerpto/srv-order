use loco_rs::app::AppContext;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde_json::json;
use uuid::Uuid;
use zerpto_core::events::outbox;

/// The `purchase_order.approved` events recorded for the tenant.
pub async fn approved_events(ctx: &AppContext, tenant: Uuid) -> Vec<outbox::Model> {
    outbox::Entity::find()
        .filter(outbox::Column::Subject.eq("zerpto.order.purchase_order.approved"))
        .all(&ctx.db)
        .await
        .unwrap()
        .into_iter()
        .filter(|row| row.payload["tenant_id"] == json!(tenant.to_string()))
        .collect()
}
