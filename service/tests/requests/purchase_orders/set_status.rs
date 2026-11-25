use loco_rs::app::AppContext;
use sea_orm::{sea_query::Expr, ColumnTrait, EntityTrait, QueryFilter};
use serde_json::Value;
use zerpto_order::{
    http::IdKind,
    models::purchase_orders::{Column, Entity, Status},
};

/// Puts an order in a status that only another service would move it to.
pub async fn set_status(ctx: &AppContext, order: &Value, status: Status) {
    let kind = IdKind::PurchaseOrder;
    let id = kind.ids().parse(order["id"].as_str().unwrap()).unwrap();
    Entity::update_many()
        .col_expr(Column::Status, Expr::value(status.as_str()))
        .filter(Column::Id.eq(id))
        .exec(&ctx.db)
        .await
        .unwrap();
}
