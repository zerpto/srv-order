use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn create_validates_input() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let with = |key: &str, value: Value| {
            let mut body = order_body("2026-10-10");
            body[key] = value;
            body
        };
        let lines = |extra: Value| {
            let mut body = order_body("2026-10-10");
            for (k, v) in extra.as_object().unwrap() {
                body["lines"][0][k] = v.clone();
            }
            body
        };
        let zero = "00000000-0000-0000-0000-000000000000";
        // Each refusal, and the field or the words that tell it apart.
        let cases = [
            (
                with("vendor_id", json!(format!("vnd-{zero}"))),
                "vendor does not exist",
            ),
            (
                with("vendor_id", json!(Fixture::ArchivedVendor.id())),
                "archived",
            ),
            (
                lines(json!({"item_id": format!("itm-{zero}")})),
                "item that does not exist",
            ),
            (
                lines(json!({"item_id": Fixture::ArchivedItem.id()})),
                "item that does not exist",
            ),
            (
                lines(json!({"tax_rate_id": format!("tax-{zero}")})),
                "tax rate",
            ),
            (
                lines(json!({"account_id": format!("acc-{zero}")})),
                "accepts postings",
            ),
            (
                lines(json!({"account_id": Fixture::HeaderAccount.id()})),
                "accepts postings",
            ),
            (lines(json!({"account_id": null})), "accepts postings"),
            // The item's own account must accept postings too.
            (
                lines(json!({"account_id": null, "item_id": Fixture::HeaderAccountItem.id()})),
                "accepts postings",
            ),
            (
                lines(json!({"account_id": null, "item_id": Fixture::BareItem.id()})),
                "accepts postings",
            ),
            (with("currency", json!("USD")), "base currency"),
            (
                lines(json!({"quantity": "99999999999999999", "unit_price": "100"})),
                "too large",
            ),
            (with("currency", json!("rupiah")), "currency"),
            (with("order_date", json!("10/10/2026")), "order_date"),
            (with("expected_date", json!("soon")), "expected_date"),
            (with("lines", json!([])), "at least one line"),
            (lines(json!({"description": " "})), "description"),
            (lines(json!({"quantity": "0"})), "quantity"),
            (lines(json!({"quantity": "-1"})), "quantity"),
            (lines(json!({"quantity": "1.005"})), "quantity"),
            (lines(json!({"unit_price": "-5"})), "unit_price"),
            (lines(json!({"unit_price": "free"})), "unit_price"),
        ];
        for (body, words) in cases {
            let (status, resp) = call(
                &request,
                "POST",
                "/v1/purchasing/orders",
                &token,
                Some(body),
                None,
            )
            .await;
            assert_eq!(status, 422, "{words}: {resp}");
            assert!(resp["error"].to_string().contains(words), "{words}: {resp}");
        }
        let (_, list) = call(&request, "GET", "/v1/purchasing/orders", &token, None, None).await;
        assert_eq!(
            list["meta"]["pagination"]["total_items"], 0,
            "nothing was kept"
        );
    })
    .await;
}
