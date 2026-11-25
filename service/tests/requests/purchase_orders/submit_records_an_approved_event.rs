use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_core::events::outbox;
use zerpto_order::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn submit_records_an_approved_event() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let po = create(&request, &token, order_body("2026-10-10")).await;
        let path = format!("/v1/purchasing/orders/{}", po["id"].as_str().unwrap());

        let subject = "zerpto.order.purchase_order.approved";
        let events = || async {
            outbox::Entity::find()
                .filter(outbox::Column::Subject.eq(subject))
                .all(&ctx.db)
                .await
                .unwrap()
                .into_iter()
                .filter(|row| row.payload["tenant_id"] == json!(tenant.to_string()))
                .collect::<Vec<_>>()
        };
        assert!(events().await.is_empty(), "a draft has no event");

        let (status, _) = call(
            &request,
            "POST",
            &format!("{path}/submit"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 200);
        let rows = events().await;
        assert_eq!(rows.len(), 1);
        let data = &rows[0].payload["data"];
        assert_eq!(
            data["vendor_id"].as_str().unwrap().len(),
            36,
            "a plain uuid"
        );
        assert!(data["total"].is_string());
        assert_eq!(
            data["approval_id"],
            serde_json::Value::Null,
            "approved at once"
        );
        assert!(data["lines"]
            .as_array()
            .is_some_and(|lines| !lines.is_empty()));

        // A refused submit publishes nothing more.
        let (status, _) = call(
            &request,
            "POST",
            &format!("{path}/submit"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 409);
        assert_eq!(events().await.len(), 1);
    })
    .await;
}
