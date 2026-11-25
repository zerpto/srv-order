use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, models::purchase_orders::Status};
use zerpto_proto::order::v1::PurchaseOrderStatus;

use super::ask::ask_orders;
use crate::grpc::support::{line, purchase_order};

#[tokio::test]
#[serial]
async fn an_order_comes_with_its_lines_and_totals() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, vendor, item) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    let order = purchase_order(
        db,
        tenant,
        vendor,
        vec![
            line(Some(item), "Kopi", 4, 25),
            line(None, "Ongkos kirim", 1, 50),
        ],
        Status::Approved,
    )
    .await;

    let response = ask_orders(db, &tenant.to_string(), &[order.id.to_string()])
        .await
        .expect("a normal answer");
    let [found] = response.purchase_orders.as_slice() else {
        panic!("one order: {response:?}");
    };
    assert_eq!(found.purchase_order_id, order.id.to_string());
    assert_eq!(found.number, order.number);
    assert_eq!(found.vendor_id, vendor.to_string());
    assert_eq!(found.status(), PurchaseOrderStatus::Approved);
    assert_eq!(found.order_date, "2026-03-01");
    assert_eq!(found.expected_date.as_deref(), Some("2026-03-15"));
    assert_eq!(found.currency, "IDR");
    assert_eq!(found.notes.as_deref(), Some("Kirim pagi"));
    assert_eq!(found.subtotal, "150.00");
    assert_eq!(found.tax_total, "0.00");
    assert_eq!(found.total, "150.00");
    assert_eq!(found.down_payment_paid, "0.00");
    assert_eq!(found.down_payment_balance, "0.00");
    assert_eq!(found.approval_id, None);
    assert_eq!(found.rfq_id, None);
    assert!(found.created_at.is_some() && found.updated_at.is_some());

    // In the order they are shown.
    let [first, second] = found.lines.as_slice() else {
        panic!("two lines: {found:?}");
    };
    assert_eq!(first.item_id, Some(item.to_string()));
    assert_eq!(first.description, "Kopi");
    assert_eq!(first.quantity, "4.00");
    assert_eq!(first.unit_price, "25.00");
    assert_eq!(first.line_subtotal, "100.00");
    assert_eq!(first.line_tax, "0.00");
    assert_eq!(first.line_total, "100.00");
    assert_eq!(first.tax_rate_id, None);
    assert_eq!(first.received_quantity, "0.00");
    assert_eq!(first.billed_quantity, "0.00");
    assert!(Uuid::try_parse(&first.line_id).is_ok());
    assert!(Uuid::try_parse(&first.account_id).is_ok());
    assert_eq!(second.item_id, None);
    assert_eq!(second.line_total, "50.00");
}
