use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn a_draft_can_be_edited() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let mut body = order_body("2026-10-10");
        body["expected_date"] = json!("2026-10-25");
        body["notes"] = json!("Catatan");
        let po = create(&request, &token, body).await;
        let path = format!("/v1/purchasing/orders/{}", po["id"].as_str().unwrap());
        let patch = |body: Value| {
            let (request, token, path) = (&request, &token, path.clone());
            async move { call(request, "PATCH", &path, token, Some(body), None).await }
        };

        // Fields left out stay; `null` clears expected date and notes.
        let (status, resp) = patch(json!({"vendor_id": Fixture::OtherVendor.id(), "order_date": "2026-10-12"})).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["vendor_id"], Fixture::OtherVendor.id());
        assert_eq!(resp["data"]["order_date"], "2026-10-12");
        assert_eq!(resp["data"]["expected_date"], "2026-10-25");
        assert_eq!(resp["data"]["notes"], "Catatan");
        assert_eq!(resp["data"]["number"], po["number"]);
        assert_eq!(resp["data"]["lines"], po["lines"]);
        let (_, resp) = patch(json!({"expected_date": null, "notes": null})).await;
        assert_eq!(resp["data"]["expected_date"], Value::Null);
        assert_eq!(resp["data"]["notes"], Value::Null);

        // `lines` replaces the whole list, and the totals follow.
        let (_, resp) = patch(json!({"lines": [
            {"item_id": Fixture::Item.id(), "description": "Kertas", "quantity": "10", "unit_price": "1500.50"},
            {"description": "Jasa", "quantity": "1", "unit_price": "250", "account_id": Fixture::ExpenseAccount.id()},
        ]}))
        .await;
        assert_eq!(resp["data"]["lines"].as_array().unwrap().len(), 2);
        assert_eq!(resp["data"]["subtotal"], "15255.00");
        assert_eq!(resp["data"]["total"], "15255.00");
        assert_ne!(resp["data"]["lines"][0]["id"], po["lines"][0]["id"]);
        let (_, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(got["data"], resp["data"]);

        for body in [
            json!({"vendor_id": "vnd-00000000-0000-0000-0000-000000000000"}),
            json!({"currency": "USD"}),
            json!({"order_date": "soon"}),
            json!({"lines": [{"description": "x", "quantity": "0", "unit_price": "1", "account_id": Fixture::ExpenseAccount.id()}]}),
            json!({"lines": [{"description": "x", "quantity": "1", "unit_price": "1", "item_id": "itm-00000000-0000-0000-0000-000000000000"}]}),
        ] {
            let (status, resp) = patch(body).await;
            assert_eq!(status, 422, "{resp}");
        }
        // A refused edit changed nothing.
        let (_, after) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(after["data"]["lines"], got["data"]["lines"]);

        // Once submitted, it cannot be edited.
        call(&request, "POST", &format!("{path}/submit"), &token, None, None).await;
        let (status, _) = patch(json!({"notes": "Terlambat"})).await;
        assert_eq!(status, 409);

        let missing = "/v1/purchasing/orders/po-00000000-0000-0000-0000-000000000000";
        let (status, _) = call(&request, "PATCH", missing, &token, Some(json!({"notes": "x"})), None).await;
        assert_eq!(status, 404);
    })
    .await;
}
