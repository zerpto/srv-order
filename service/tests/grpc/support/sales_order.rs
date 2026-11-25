use chrono::NaiveDate;
use sea_orm::{ActiveModelTrait, ActiveValue, DatabaseConnection, IntoActiveModel};
use uuid::Uuid;
use zerpto_order::models::{
    order_lines::{PricedLine, PricedLines},
    sales_orders::{self, CheckedOrder, Status},
};

/// Stores an order with `lines`, then puts it in `status` (as confirming or
/// delivering would).
pub async fn sales_order(
    db: &DatabaseConnection,
    tenant_id: Uuid,
    lines: Vec<PricedLine>,
    status: Status,
) -> sales_orders::Model {
    let order = CheckedOrder {
        customer_id: Uuid::now_v7(),
        order_date: NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
        delivery_date: None,
        currency: "IDR".to_string(),
        notes: None,
        priced: PricedLines::of(lines).unwrap(),
    };
    let created = sales_orders::Model::create(db, tenant_id, &order)
        .await
        .unwrap();
    let mut active = created.into_active_model();
    active.status = ActiveValue::set(status.as_str().to_string());
    active.update(db).await.unwrap()
}
