use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{
    app::App,
    models::{purchase_order_lines, purchase_orders::Status},
};

use super::ask::{ask_lines, ask_orders};
use crate::grpc::support::{line, purchase_order};

#[tokio::test]
#[serial]
async fn only_the_tenants_own_ids_are_answered() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let order = purchase_order(
        db,
        tenant,
        Uuid::now_v7(),
        vec![line(None, "Kertas", 1, 100)],
        Status::Approved,
    )
    .await;
    let stored = purchase_order_lines::Entity::find()
        .filter(purchase_order_lines::Column::PurchaseOrderId.eq(order.id))
        .one(db)
        .await
        .unwrap()
        .unwrap();
    let (tenant, order_id, line_id) = (
        tenant.to_string(),
        order.id.to_string(),
        stored.id.to_string(),
    );
    let stranger = Uuid::now_v7().to_string();

    // An order id is not a line id and the other way round.
    let lines = [
        line_id.clone(),
        stranger.clone(),
        order_id.clone(),
        format!("pol-{line_id}"),
        String::new(),
    ];
    let response = ask_lines(db, &tenant, &lines).await.unwrap();
    assert_eq!(response.lines.len(), 1);
    assert_eq!(response.lines[0].line_id, line_id);

    let orders = [
        order_id.clone(),
        stranger.clone(),
        line_id.clone(),
        format!("po-{order_id}"),
        String::new(),
    ];
    let response = ask_orders(db, &tenant, &orders).await.unwrap();
    assert_eq!(response.purchase_orders.len(), 1);
    assert_eq!(response.purchase_orders[0].purchase_order_id, order_id);

    // Another tenant, or a prefixed tenant id, sees nothing.
    for tenant in [stranger, format!("ten-{tenant}")] {
        let response = ask_lines(db, &tenant, std::slice::from_ref(&line_id))
            .await
            .unwrap();
        assert!(response.lines.is_empty(), "{tenant}");
        let response = ask_orders(db, &tenant, std::slice::from_ref(&order_id))
            .await
            .unwrap();
        assert!(response.purchase_orders.is_empty(), "{tenant}");
    }

    // No ids at all is a normal, empty answer.
    assert!(ask_lines(db, &tenant, &[]).await.unwrap().lines.is_empty());
    assert!(ask_orders(db, &tenant, &[])
        .await
        .unwrap()
        .purchase_orders
        .is_empty());
}
