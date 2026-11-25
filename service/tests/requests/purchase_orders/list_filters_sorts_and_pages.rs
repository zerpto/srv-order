use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{app::App, models::purchase_orders::Status};

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;
use super::order_body::order_body;
use super::set_status::set_status;

#[tokio::test]
#[serial]
async fn list_filters_sorts_and_pages() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let first = create(&request, &token, order_body("2026-10-01")).await;
        let mut other = order_body("2026-10-03");
        other["vendor_id"] = json!(Fixture::OtherVendor.id());
        let second = create(&request, &token, other).await;
        let third = create(&request, &token, order_body("2026-10-02")).await;
        set_status(&ctx, &second, Status::Approved).await;

        let ids = |list: &Value| -> Vec<Value> {
            list["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|o| o["id"].clone())
                .collect()
        };
        let id = |order: &Value| order["id"].clone();
        let get = |query: String| {
            let (request, token) = (&request, &token);
            async move {
                call(
                    request,
                    "GET",
                    &format!("/v1/purchasing/orders{query}"),
                    token,
                    None,
                    None,
                )
                .await
            }
        };
        // Newest first, with lines.
        let (status, list) = get(String::new()).await;
        assert_eq!(status, 200);
        assert_eq!(ids(&list), [id(&third), id(&second), id(&first)]);
        assert_eq!(list["data"][0]["lines"].as_array().unwrap().len(), 1);
        assert_eq!(list["meta"]["pagination"]["total_items"], 3);

        let (_, list) = get("?status=approved".into()).await;
        assert_eq!(ids(&list), [id(&second)]);
        let (_, list) = get("?status=draft".into()).await;
        assert_eq!(ids(&list), [id(&third), id(&first)]);
        let (_, list) = get(format!("?vendor_id={}", Fixture::OtherVendor.id())).await;
        assert_eq!(ids(&list), [id(&second)]);
        let (_, list) = get("?vendor_id=vnd-00000000-0000-0000-0000-000000000000".into()).await;
        assert!(ids(&list).is_empty());
        let (_, list) = get("?sort=order_date".into()).await;
        assert_eq!(ids(&list), [id(&first), id(&third), id(&second)]);
        let (_, list) = get("?sort=number&per_page=2&page=2".into()).await;
        assert_eq!(ids(&list), [id(&third)]);
        let (_, list) = get("?created_after=2999-01-01T00:00:00Z".into()).await;
        assert!(ids(&list).is_empty());

        for query in [
            "?status=gone",
            "?sort=bogus",
            "?created_after=yesterday",
            "?created_before=yesterday",
            "?per_page=500",
        ] {
            let (status, _) = get(query.to_string()).await;
            assert_eq!(status, 400, "{query}");
        }
    })
    .await;
}
