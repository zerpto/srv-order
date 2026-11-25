use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, models::purchase_orders::Status};
use zerpto_proto::order::v1::PurchaseOrderStatus;

use super::ask::ask_orders;
use crate::grpc::support::{line, purchase_order};

#[tokio::test]
#[serial]
async fn every_stored_status_has_its_contract_value() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    for (status, wire) in [
        (Status::Draft, PurchaseOrderStatus::Draft),
        (
            Status::PendingApproval,
            PurchaseOrderStatus::PendingApproval,
        ),
        (Status::Approved, PurchaseOrderStatus::Approved),
        (
            Status::PartiallyReceived,
            PurchaseOrderStatus::PartiallyReceived,
        ),
        (Status::Received, PurchaseOrderStatus::Received),
        (Status::Closed, PurchaseOrderStatus::Closed),
        (Status::Cancelled, PurchaseOrderStatus::Cancelled),
    ] {
        let order = purchase_order(
            db,
            tenant,
            Uuid::now_v7(),
            vec![line(None, "Kertas", 1, 100)],
            status,
        )
        .await;
        let response = ask_orders(db, &tenant.to_string(), &[order.id.to_string()])
            .await
            .unwrap();
        assert_eq!(response.purchase_orders[0].status(), wire, "{status:?}");
    }
}
