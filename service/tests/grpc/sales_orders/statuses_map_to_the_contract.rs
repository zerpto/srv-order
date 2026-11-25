use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, models::sales_orders::Status};
use zerpto_proto::order::v1::SalesOrderStatus;

use super::ask::ask;
use crate::grpc::support::{line, sales_order};

#[tokio::test]
#[serial]
async fn every_stored_status_has_its_contract_value() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    for (status, wire) in [
        (Status::Draft, SalesOrderStatus::Draft),
        (Status::Confirmed, SalesOrderStatus::Confirmed),
        (
            Status::PartiallyDelivered,
            SalesOrderStatus::PartiallyDelivered,
        ),
        (Status::Delivered, SalesOrderStatus::Delivered),
        (Status::Invoiced, SalesOrderStatus::Invoiced),
        (Status::Cancelled, SalesOrderStatus::Cancelled),
    ] {
        let order = sales_order(db, tenant, vec![line(None, "Jasa", 1, 100)], status).await;
        let response = ask(db, &tenant.to_string(), &order.id.to_string())
            .await
            .unwrap();
        assert_eq!(
            response.sales_order.expect("the order").status(),
            wire,
            "{status:?}"
        );
    }
}
