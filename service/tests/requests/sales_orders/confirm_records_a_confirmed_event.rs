use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_core::events::outbox;
use zerpto_order::app::App;

use crate::requests::support::{token_for, Fixture, Stubs};

use super::act::act;
use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn confirm_records_a_confirmed_event() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        // A service item is never stock-checked.
        let so = create(&request, &token, order_body(Fixture::ServiceItem, "3")).await;

        let events = || async {
            outbox::Entity::find()
                .filter(outbox::Column::Subject.eq("zerpto.order.sales_order.confirmed"))
                .all(&ctx.db)
                .await
                .unwrap()
                .into_iter()
                .filter(|row| row.payload["tenant_id"] == json!(tenant.to_string()))
                .collect::<Vec<_>>()
        };
        assert!(events().await.is_empty());
        assert_eq!(act(&request, &token, &so, "confirm").await.0, 200);
        let rows = events().await;
        assert_eq!(rows.len(), 1);
        let data = &rows[0].payload["data"];
        assert_eq!(
            data["customer_id"].as_str().unwrap().len(),
            36,
            "a plain uuid"
        );
        assert!(data["lines"]
            .as_array()
            .is_some_and(|lines| !lines.is_empty()));

        // A second confirm is refused and publishes nothing.
        assert_eq!(act(&request, &token, &so, "confirm").await.0, 409);
        assert_eq!(events().await.len(), 1);
    })
    .await;
}
