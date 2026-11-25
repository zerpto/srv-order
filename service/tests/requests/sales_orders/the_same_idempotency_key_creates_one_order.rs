use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn the_same_idempotency_key_creates_one_order() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let body = order_body(Fixture::Item, "1");
        let (status, first) = call(
            &request,
            "POST",
            "/v1/sales/orders",
            &token,
            Some(body.clone()),
            Some("k-1"),
        )
        .await;
        assert_eq!(status, 201);
        let (status, again) = call(
            &request,
            "POST",
            "/v1/sales/orders",
            &token,
            Some(body),
            Some("k-1"),
        )
        .await;
        assert_eq!(status, 201);
        assert_eq!(first["data"], again["data"]);
        let (_, list) = call(&request, "GET", "/v1/sales/orders", &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);
    })
    .await;
}
