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
async fn list_filters_sorts_and_pages() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let one = create(&request, &token, order_body(Fixture::ServiceItem, "1")).await;
        let mut later = order_body(Fixture::ServiceItem, "1");
        later["order_date"] = json!("2026-10-20");
        let two = create(&request, &token, later).await;
        assert_eq!(act(&request, &token, &one, "confirm").await.0, 200);

        let list = |query: String| {
            let (request, token) = (&request, &token);
            async move {
                call(
                    request,
                    "GET",
                    &format!("/v1/sales/orders{query}"),
                    token,
                    None,
                    None,
                )
                .await
            }
        };
        let numbers = |resp: &Value| -> Vec<Value> {
            resp["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|o| o["number"].clone())
                .collect()
        };
        let (status, all) = list(String::new()).await;
        assert_eq!(status, 200);
        assert_eq!(numbers(&all), ["SO-2026-00002", "SO-2026-00001"]);
        assert_eq!(all["data"][0]["id"], two["id"]);
        assert_eq!(
            numbers(&list("?status=confirmed".into()).await.1),
            ["SO-2026-00001"]
        );
        assert_eq!(
            numbers(&list("?status=draft".into()).await.1),
            ["SO-2026-00002"]
        );
        assert_eq!(
            numbers(&list("?sort=number".into()).await.1),
            ["SO-2026-00001", "SO-2026-00002"]
        );
        assert_eq!(
            numbers(&list("?sort=-order_date".into()).await.1),
            ["SO-2026-00002", "SO-2026-00001"]
        );
        let by_customer = format!("?customer_id={}", Fixture::Customer.id());
        assert_eq!(
            list(by_customer).await.1["meta"]["pagination"]["total_items"],
            2
        );
        let unknown = "?customer_id=cus-00000000-0000-0000-0000-000000000000";
        assert_eq!(
            list(unknown.into()).await.1["meta"]["pagination"]["total_items"],
            0
        );
        let page = list("?per_page=1&page=2".into()).await.1;
        assert_eq!(numbers(&page), ["SO-2026-00001"]);
        for query in [
            "?status=open",
            "?sort=customer",
            "?created_after=yesterday",
            "?created_before=yesterday",
        ] {
            let (status, _) = list(query.to_string()).await;
            assert_eq!(status, 400, "{query}");
        }
    })
    .await;
}
