use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::act::act;
use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn update_changes_a_draft_only() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let mut body = order_body(Fixture::ServiceItem, "2");
        body["delivery_date"] = json!("2026-10-26");
        body["notes"] = json!("catatan");
        let so = create(&request, &token, body).await;
        let path = format!("/v1/sales/orders/{}", so["id"].as_str().unwrap());
        let patch = |body: Value| {
            let (request, token, path) = (&request, &token, path.clone());
            async move { call(request, "PATCH", &path, token, Some(body), None).await }
        };

        let (status, resp) = patch(json!({"delivery_date": null, "notes": "  ", "order_date": "2026-10-13"})).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["delivery_date"], Value::Null);
        assert_eq!(resp["data"]["notes"], Value::Null);
        assert_eq!(resp["data"]["order_date"], "2026-10-13");
        assert_eq!(resp["data"]["lines"], so["lines"]);

        let (status, resp) = patch(json!({"lines": [
            {"description": "Baru", "quantity": "3", "unit_price": "1000", "account_id": Fixture::RevenueAccount.id()},
        ]}))
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["lines"].as_array().unwrap().len(), 1);
        assert_eq!(resp["data"]["total"], "3000.00");

        // A refused edit changes nothing.
        let (status, _) = patch(json!({"notes": "x", "lines": [{"description": "x", "quantity": "1", "unit_price": "1"}]})).await;
        assert_eq!(status, 422);
        let (_, now) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(now["data"]["total"], "3000.00");
        assert_eq!(now["data"]["notes"], Value::Null);

        assert_eq!(act(&request, &token, &so, "confirm").await.0, 200);
        let (status, _) = patch(json!({"notes": "late"})).await;
        assert_eq!(status, 409);
        let missing = "/v1/sales/orders/so-00000000-0000-0000-0000-000000000000";
        let (status, _) = call(&request, "PATCH", missing, &token, Some(json!({})), None).await;
        assert_eq!(status, 404);
    })
    .await;
}
