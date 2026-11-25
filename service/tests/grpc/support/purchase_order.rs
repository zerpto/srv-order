use chrono::NaiveDate;
use sea_orm::{ActiveModelTrait, ActiveValue, DatabaseConnection, IntoActiveModel};
use uuid::Uuid;
use zerpto_order::models::{
    order_lines::{PricedLine, PricedLines},
    purchase_orders::{self, CheckedOrder, Status},
};

/// Stores an order of `vendor_id` with `lines`, then puts it in `status` (as
/// approval or receiving would).
pub async fn purchase_order(
    db: &DatabaseConnection,
    tenant_id: Uuid,
    vendor_id: Uuid,
    lines: Vec<PricedLine>,
    status: Status,
) -> purchase_orders::Model {
    let order = CheckedOrder {
        vendor_id,
        order_date: NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
        expected_date: NaiveDate::from_ymd_opt(2026, 3, 15),
        currency: "IDR".to_string(),
        notes: Some("Kirim pagi".to_string()),
        priced: PricedLines::of(lines).unwrap(),
    };
    let created = purchase_orders::Model::create(db, tenant_id, &order)
        .await
        .unwrap();
    let mut active = created.into_active_model();
    active.status = ActiveValue::set(status.as_str().to_string());
    active.update(db).await.unwrap()
}
