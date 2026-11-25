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
            "/v1/purchasing/orders",
            &token,
            Some(json!({
                "vendor_id": Fixture::Vendor.id(),
                "order_date": "2026-10-10",
                "expected_date": "2026-10-25",
                "currency": "IDR",
                "notes": "  Kirim sebelum jam 15.00  ",
                "lines": [
                    {"item_id": Fixture::Item.id(), "description": "Kertas A4 80 gsm", "quantity": "100.00", "unit_price": "52000.00"},
                    {"description": "Ongkos kirim", "quantity": "2.5", "unit_price": "10.10", "account_id": Fixture::ExpenseAccount.id()},
                ],
            })),
            None,
        )
        .await;
        assert_eq!(status, 201, "{resp}");
        assert_eq!(resp["meta"], json!({}));
        let po = &resp["data"];
        assert!(po["id"].as_str().unwrap().starts_with("po-"));
        assert_eq!(po["number"], "PO-2026-00001");
        assert_eq!(po["vendor_id"], Fixture::Vendor.id());
        assert_eq!(po["status"], "draft");
        assert_eq!(po["order_date"], "2026-10-10");
        assert_eq!(po["expected_date"], "2026-10-25");
        assert_eq!(po["currency"], "IDR");
        assert_eq!(po["notes"], "Kirim sebelum jam 15.00");
        assert_eq!(po["subtotal"], "5200025.25");
        assert_eq!(po["tax_total"], "0.00");
        assert_eq!(po["total"], "5200025.25");
        assert_eq!(po["down_payment_paid"], "0.00");
        assert_eq!(po["down_payment_balance"], "0.00");
        assert_eq!(po["approval_id"], Value::Null);
        assert_eq!(po["rfq_id"], Value::Null);
        assert!(po["created_at"].is_string() && po["updated_at"].is_string());

        let lines = po["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 2);
        assert!(lines[0]["id"].as_str().unwrap().starts_with("pol-"));
        assert_eq!(lines[0]["item_id"], Fixture::Item.id());
        // The account comes from the item when the line names none.
        assert_eq!(lines[0]["account_id"], Fixture::ExpenseAccount.id());
        assert_eq!(lines[0]["quantity"], "100.00");
        assert_eq!(lines[0]["unit_price"], "52000.00");
        assert_eq!(lines[0]["line_subtotal"], "5200000.00");
        assert_eq!(lines[0]["line_tax"], "0.00");
        assert_eq!(lines[0]["line_total"], "5200000.00");
        assert_eq!(lines[0]["tax_rate_id"], Value::Null);
        assert_eq!(lines[0]["receipt_line_id"], Value::Null);
        assert_eq!(lines[0]["received_quantity"], "0.00");
        assert_eq!(lines[0]["billed_quantity"], "0.00");
        assert_eq!(lines[1]["item_id"], Value::Null);
        assert_eq!(lines[1]["quantity"], "2.50");
        assert_eq!(lines[1]["line_subtotal"], "25.25");

        let id = po["id"].as_str().unwrap();
        let (status, got) = call(&request, "GET", &format!("/v1/purchasing/orders/{id}"), &token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(got["data"], *po);
        for bad in ["po-00000000-0000-0000-0000-000000000000", "nonsense"] {
            let (status, _) = call(&request, "GET", &format!("/v1/purchasing/orders/{bad}"), &token, None, None).await;
            assert_eq!(status, 404, "{bad}");
        }

        // Numbers run in sequence per year of the order date.
        let second = create(&request, &token, order_body("2026-11-01")).await;
        assert_eq!(second["number"], "PO-2026-00002");
        let next_year = create(&request, &token, order_body("2027-01-05")).await;
        assert_eq!(next_year["number"], "PO-2027-00001");
        assert_eq!(second["expected_date"], Value::Null);
        assert_eq!(second["notes"], Value::Null);
    })
    .await;
}
