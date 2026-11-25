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
async fn create_and_get_a_draft_order() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let (status, resp) = call(
            &request,
            "POST",
            "/v1/sales/orders",
            &token,
            Some(json!({
                "customer_id": Fixture::Customer.id(),
                "order_date": "2026-10-12",
                "delivery_date": "2026-10-26",
                "currency": "IDR",
                "notes": "  Kirim ke Surabaya  ",
                "lines": [
                    {"item_id": Fixture::Item.id(), "description": "Kertas A4", "quantity": "50.00", "unit_price": "65000.00"},
                    {"description": "Ongkir", "quantity": "2.5", "unit_price": "10.10", "account_id": Fixture::RevenueAccount.id()},
                ],
            })),
            None,
        )
        .await;
        assert_eq!(status, 201, "{resp}");
        assert_eq!(resp["meta"], json!({}));
        let so = &resp["data"];
        assert!(so["id"].as_str().unwrap().starts_with("so-"));
        assert_eq!(so["number"], "SO-2026-00001");
        assert_eq!(so["customer_id"], Fixture::Customer.id());
        assert_eq!(so["status"], "draft");
        assert_eq!(so["order_date"], "2026-10-12");
        assert_eq!(so["delivery_date"], "2026-10-26");
        assert_eq!(so["currency"], "IDR");
        assert_eq!(so["notes"], "Kirim ke Surabaya");
        assert_eq!(so["quotation_id"], Value::Null);
        assert_eq!(so["subtotal"], "3250025.25");
        assert_eq!(so["tax_total"], "0.00");
        assert_eq!(so["total"], "3250025.25");
        assert!(so["created_at"].is_string());
        let line = &so["lines"][0];
        assert!(line["id"].as_str().unwrap().starts_with("sol-"));
        assert_eq!(line["item_id"], Fixture::Item.id());
        // The account falls back to the item's sales account.
        assert_eq!(line["account_id"], Fixture::RevenueAccount.id());
        assert_eq!(line["line_subtotal"], "3250000.00");
        assert_eq!(line["delivered_quantity"], "0.00");
        assert_eq!(line["invoiced_quantity"], "0.00");
        assert_eq!(so["lines"][1]["line_subtotal"], "25.25");

        let path = format!("/v1/sales/orders/{}", so["id"].as_str().unwrap());
        let (status, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(got["data"], *so);
        for bad in ["so-00000000-0000-0000-0000-000000000000", "nonsense"] {
            let (status, _) = call(&request, "GET", &format!("/v1/sales/orders/{bad}"), &token, None, None).await;
            assert_eq!(status, 404, "{bad}");
        }

        // A draft reserves nothing, and the next one gets the next number.
        let second = create(&request, &token, order_body(Fixture::Item, "1")).await;
        assert_eq!(second["number"], "SO-2026-00002");
    })
    .await;
}
