use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, models::sales_orders::Status};

use crate::requests::support::{token_for, Fixture, Stubs};

use super::act::act;
use super::create::create;
use super::order_body::order_body;
use super::set_status::set_status;

#[tokio::test]
#[serial]
async fn cancel_stops_an_order_before_delivery() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let draft = create(&request, &token, order_body(Fixture::ServiceItem, "1")).await;
        let (status, resp) = act(&request, &token, &draft, "cancel").await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "cancelled");
        assert_eq!(act(&request, &token, &draft, "cancel").await.0, 409);
        assert_eq!(act(&request, &token, &draft, "confirm").await.0, 409);

        let confirmed = create(&request, &token, order_body(Fixture::ServiceItem, "1")).await;
        assert_eq!(act(&request, &token, &confirmed, "confirm").await.0, 200);
        assert_eq!(act(&request, &token, &confirmed, "cancel").await.0, 200);

        // Once goods have left, the order cannot be cancelled.
        for from in [
            Status::PartiallyDelivered,
            Status::Delivered,
            Status::Invoiced,
        ] {
            let so = create(&request, &token, order_body(Fixture::ServiceItem, "1")).await;
            set_status(&ctx, &so, from).await;
            let (status, resp) = act(&request, &token, &so, "cancel").await;
            assert_eq!(status, 409, "{from:?}");
            assert!(resp["error"].to_string().contains("delivered"), "{resp}");
        }
        let missing = json!({"id": "so-00000000-0000-0000-0000-000000000000"});
        assert_eq!(act(&request, &token, &missing, "cancel").await.0, 404);
    })
    .await;
}
