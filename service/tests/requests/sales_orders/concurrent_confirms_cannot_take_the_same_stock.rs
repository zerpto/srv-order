use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_order::app::App;

use crate::requests::support::{token_for, Fixture, Stubs};

use super::act::act;
use super::create::create;
use super::order_body::order_body;

#[tokio::test]
#[serial]
async fn concurrent_confirms_cannot_take_the_same_stock() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        stubs.set_on_hand("10.00");
        let one = create(&request, &token, order_body(Fixture::Item, "8")).await;
        let two = create(&request, &token, order_body(Fixture::Item, "8")).await;
        let (first, second) = tokio::join!(
            act(&request, &token, &one, "confirm"),
            act(&request, &token, &two, "confirm"),
        );
        let mut statuses = [first.0, second.0];
        statuses.sort_unstable();
        assert_eq!(statuses, [200, 422], "{first:?} {second:?}");
    })
    .await;
}
