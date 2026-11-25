use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_order::app::App;

use super::ask::{ask_lines, ask_orders};

#[tokio::test]
#[serial]
async fn more_than_500_lines_or_100_orders_are_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7().to_string();
    let ids: Vec<String> = (0..501).map(|_| Uuid::now_v7().to_string()).collect();

    let status = ask_lines(db, &tenant, &ids)
        .await
        .expect_err("too many lines");
    assert_eq!(status.code(), Code::InvalidArgument);
    assert!(ask_lines(db, &tenant, &ids[..500]).await.is_ok());

    let status = ask_orders(db, &tenant, &ids[..101])
        .await
        .expect_err("too many orders");
    assert_eq!(status.code(), Code::InvalidArgument);
    assert!(ask_orders(db, &tenant, &ids[..100]).await.is_ok());
}
