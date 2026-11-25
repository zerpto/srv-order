use loco_rs::TestServer;
use serde_json::Value;

use crate::requests::support::call;

/// Posts the action `name` on an order.
pub async fn act(request: &TestServer, token: &str, order: &Value, name: &str) -> (u16, Value) {
    let path = format!("/v1/sales/orders/{}/{name}", order["id"].as_str().unwrap());
    call(request, "POST", &path, token, None, None).await
}
