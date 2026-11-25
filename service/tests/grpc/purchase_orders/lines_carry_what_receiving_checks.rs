use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{
    app::App,
    models::{purchase_order_lines, purchase_orders::Status},
};
use zerpto_proto::order::v1::PurchaseOrderStatus;

use super::ask::ask_lines;
use crate::grpc::support::{line, purchase_order};

#[tokio::test]
#[serial]
async fn lines_of_several_orders_carry_their_order_facts() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, vendor, other_vendor, item) = (
        Uuid::now_v7(),
        Uuid::now_v7(),
        Uuid::now_v7(),
        Uuid::now_v7(),
    );
    let first = purchase_order(
        db,
        tenant,
        vendor,
        vec![
            line(Some(item), "Kopi", 100, 25),
            line(None, "Ongkos kirim", 1, 50),
        ],
        Status::Approved,
    )
    .await;
    let second = purchase_order(
        db,
        tenant,
        other_vendor,
        vec![line(Some(item), "Kopi", 3, 7)],
        Status::PartiallyReceived,
    )
    .await;
    let stored = purchase_order_lines::Entity::find()
        .filter(purchase_order_lines::Column::TenantId.eq(tenant))
        .order_by_asc(purchase_order_lines::Column::PurchaseOrderId)
        .order_by_asc(purchase_order_lines::Column::Position)
        .all(db)
        .await
        .unwrap();
    let ids: Vec<String> = stored.iter().map(|l| l.id.to_string()).collect();

    let response = ask_lines(db, &tenant.to_string(), &ids)
        .await
        .expect("a normal answer");
    assert_eq!(response.lines.len(), 3, "{response:?}");
    let find = |id: Uuid| {
        response
            .lines
            .iter()
            .find(|l| l.line_id == id.to_string())
            .unwrap_or_else(|| panic!("line {id} in {response:?}"))
    };

    let coffee = find(stored[0].id);
    assert_eq!(coffee.purchase_order_id, first.id.to_string());
    assert_eq!(coffee.status(), PurchaseOrderStatus::Approved);
    assert_eq!(coffee.vendor_id, vendor.to_string());
    assert_eq!(coffee.item_id, Some(item.to_string()));
    assert_eq!(coffee.quantity, "100.00");
    assert_eq!(coffee.unit_price, "25.00");
    assert_eq!(coffee.line_subtotal, "2500.00");
    assert_eq!(coffee.currency, "IDR");
    assert_eq!(coffee.account_id, stored[0].account_id.to_string());
    assert_eq!(coffee.description, "Kopi");

    let freight = find(stored[1].id);
    assert_eq!(freight.item_id, None);
    assert_eq!(freight.line_subtotal, "50.00");

    let later = find(stored[2].id);
    assert_eq!(later.purchase_order_id, second.id.to_string());
    assert_eq!(later.status(), PurchaseOrderStatus::PartiallyReceived);
    assert_eq!(later.vendor_id, other_vendor.to_string());
}
