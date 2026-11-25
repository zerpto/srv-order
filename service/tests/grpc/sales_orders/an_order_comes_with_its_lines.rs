use loco_rs::testing::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::{
    app::App,
    models::{sales_order_lines, sales_orders::Status},
};
use zerpto_proto::order::v1::SalesOrderStatus;

use super::ask::ask;
use crate::grpc::support::{line, sales_order};

#[tokio::test]
#[serial]
async fn a_confirmed_order_comes_with_its_lines_in_order() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, item) = (Uuid::now_v7(), Uuid::now_v7());
    let order = sales_order(
        db,
        tenant,
        vec![
            line(Some(item), "Kopi", 50, 90),
            line(None, "Pemasangan", 1, 200),
        ],
        Status::Confirmed,
    )
    .await;
    let stored = sales_order_lines::Entity::find()
        .filter(sales_order_lines::Column::SalesOrderId.eq(order.id))
        .order_by_asc(sales_order_lines::Column::Position)
        .all(db)
        .await
        .unwrap();

    let response = ask(db, &tenant.to_string(), &order.id.to_string())
        .await
        .expect("a normal answer");
    let found = response.sales_order.expect("the order");
    assert_eq!(found.sales_order_id, order.id.to_string());
    assert_eq!(found.status(), SalesOrderStatus::Confirmed);
    let [first, second] = found.lines.as_slice() else {
        panic!("two lines: {found:?}");
    };
    assert_eq!(first.line_id, stored[0].id.to_string());
    assert_eq!(first.item_id, Some(item.to_string()));
    assert_eq!(first.quantity, "50.00");
    assert_eq!(second.line_id, stored[1].id.to_string());
    assert_eq!(second.item_id, None);
    assert_eq!(second.quantity, "1.00");
}
