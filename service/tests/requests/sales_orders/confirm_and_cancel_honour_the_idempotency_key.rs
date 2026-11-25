use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn confirm_and_cancel_honour_the_idempotency_key() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let so = create(&request, &token, order_body(Fixture::ServiceItem, "1")).await;
        for (action, key) in [("confirm", "k-1"), ("cancel", "k-2")] {
            let path = format!("/v1/sales/orders/{}/{action}", so["id"].as_str().unwrap());
            let (status, first) = call(&request, "POST", &path, &token, None, Some(key)).await;
            assert_eq!(status, 200, "{action}: {first}");
            let (status, again) = call(&request, "POST", &path, &token, None, Some(key)).await;
            assert_eq!(status, 200, "{action}");
            assert_eq!(first["data"], again["data"]);
        }
    })
    .await;
}
