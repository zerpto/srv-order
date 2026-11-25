use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, models::sales_orders::Status};

use super::ask::ask;
use crate::grpc::support::{line, sales_order};

#[tokio::test]
#[serial]
async fn an_order_the_tenant_does_not_have_is_absent() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let order = sales_order(
        db,
        tenant,
        vec![line(None, "Jasa", 1, 100)],
        Status::Confirmed,
    )
    .await;
    let (tenant, id) = (tenant.to_string(), order.id.to_string());
    let stranger = Uuid::now_v7().to_string();

    for (tenant, id) in [
        (tenant.clone(), stranger.clone()),
        (stranger, id.clone()),
        (tenant.clone(), format!("so-{id}")),
        (format!("ten-{tenant}"), id),
        (tenant, String::new()),
    ] {
        let response = ask(db, &tenant, &id).await.expect("a normal answer");
        assert!(response.sales_order.is_none(), "{tenant} {id}");
    }
}
