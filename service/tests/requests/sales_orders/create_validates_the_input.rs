use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn create_validates_the_input() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let with = |key: &str, value: Value| {
            let mut body = order_body(Fixture::ServiceItem, "1");
            body[key] = value;
            body
        };
        let line = |extra: Value| {
            let mut body = order_body(Fixture::ServiceItem, "1");
            for (k, v) in extra.as_object().unwrap() {
                body["lines"][0][k] = v.clone();
            }
            body
        };
        let zero = "00000000-0000-0000-0000-000000000000";
        for (body, words) in [
            (with("order_date", json!("12/10/2026")), "order_date"),
            (with("delivery_date", json!("soon")), "delivery_date"),
            (with("currency", json!("rupiah")), "currency"),
            (with("currency", json!("USD")), "base currency"),
            (
                with("customer_id", json!(format!("cus-{zero}"))),
                "customer does not exist",
            ),
            (
                with("customer_id", json!(Fixture::RevenueAccount.id())),
                "customer does not exist",
            ),
            (
                with("customer_id", json!(Fixture::ArchivedCustomer.id())),
                "archived",
            ),
            (with("lines", json!([])), "at least one line"),
            (line(json!({"description": " "})), "description"),
            (line(json!({"quantity": "0"})), "quantity"),
            (line(json!({"unit_price": "-1"})), "unit_price"),
            (
                line(json!({"tax_rate_id": format!("tax-{zero}")})),
                "tax rate",
            ),
            (
                line(json!({"item_id": format!("itm-{zero}")})),
                "item that does not exist",
            ),
            (
                line(json!({"item_id": Fixture::ArchivedItem.id()})),
                "item that does not exist",
            ),
            (
                line(json!({"account_id": format!("acc-{zero}")})),
                "accepts postings",
            ),
            (
                line(json!({"item_id": Fixture::HeaderAccountItem.id()})),
                "accepts postings",
            ),
            (line(json!({"item_id": null})), "accepts postings"),
        ] {
            let (status, resp) = call(
                &request,
                "POST",
                "/v1/sales/orders",
                &token,
                Some(body),
                None,
            )
            .await;
            assert_eq!(status, 422, "{words}: {resp}");
            assert!(resp["error"].to_string().contains(words), "{words}: {resp}");
        }
        let (_, list) = call(&request, "GET", "/v1/sales/orders", &token, None, None).await;
        assert_eq!(
            list["meta"]["pagination"]["total_items"], 0,
            "nothing was kept"
        );
        assert_eq!(
            request
                .post("/v1/sales/orders")
                .json(&json!({}))
                .await
                .status_code(),
            401
        );
    })
    .await;
}
