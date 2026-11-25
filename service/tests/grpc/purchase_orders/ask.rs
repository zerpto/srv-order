use sea_orm::DatabaseConnection;
use tonic::Status;
use zerpto_order::grpc::purchase_orders::PurchaseOrdersService;
use zerpto_proto::order::v1::{
    purchase_orders_server::PurchaseOrders, BatchGetPurchaseOrderLinesRequest,
    BatchGetPurchaseOrderLinesResponse, BatchGetPurchaseOrdersRequest,
    BatchGetPurchaseOrdersResponse,
};

/// `BatchGetPurchaseOrderLines` as a caller sees it, without a network.
pub async fn ask_lines(
    db: &DatabaseConnection,
    tenant: &str,
    line_ids: &[String],
) -> Result<BatchGetPurchaseOrderLinesResponse, Status> {
    PurchaseOrdersService::new(db.clone())
        .batch_get_purchase_order_lines(tonic::Request::new(BatchGetPurchaseOrderLinesRequest {
            tenant_id: tenant.to_string(),
            line_ids: line_ids.to_vec(),
        }))
        .await
        .map(tonic::Response::into_inner)
}

/// `BatchGetPurchaseOrders` as a caller sees it, without a network.
pub async fn ask_orders(
    db: &DatabaseConnection,
    tenant: &str,
    order_ids: &[String],
) -> Result<BatchGetPurchaseOrdersResponse, Status> {
    PurchaseOrdersService::new(db.clone())
        .batch_get_purchase_orders(tonic::Request::new(BatchGetPurchaseOrdersRequest {
            tenant_id: tenant.to_string(),
            purchase_order_ids: order_ids.to_vec(),
        }))
        .await
        .map(tonic::Response::into_inner)
}
