use sea_orm::DatabaseConnection;
use tonic::Status;
use zerpto_order::grpc::sales_orders::SalesOrdersService;
use zerpto_proto::order::v1::{
    sales_orders_server::SalesOrders, GetSalesOrderRequest, GetSalesOrderResponse,
};

/// `GetSalesOrder` as a caller sees it, without a network.
pub async fn ask(
    db: &DatabaseConnection,
    tenant: &str,
    sales_order_id: &str,
) -> Result<GetSalesOrderResponse, Status> {
    SalesOrdersService::new(db.clone())
        .get_sales_order(tonic::Request::new(GetSalesOrderRequest {
            tenant_id: tenant.to_string(),
            sales_order_id: sales_order_id.to_string(),
        }))
        .await
        .map(tonic::Response::into_inner)
}
