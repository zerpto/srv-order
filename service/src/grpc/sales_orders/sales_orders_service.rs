use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_proto::order::v1::{
    sales_orders_server::SalesOrders, GetSalesOrderRequest, GetSalesOrderResponse,
};

use super::describe_order::describe_order;
use crate::{
    grpc::{parse_id::parse_id, query_failed::query_failed},
    models::sales_orders,
};

/// Serves `zerpto.order.v1.SalesOrders`.
///
/// Reads only, scoped by the request's
/// tenant. An unknown, foreign or malformed id is a normal answer without a
/// `sales_order`; only a failed query is a gRPC error (`INTERNAL`).
pub struct SalesOrdersService {
    db: DatabaseConnection,
}

impl SalesOrdersService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl SalesOrders for SalesOrdersService {
    async fn get_sales_order(
        &self,
        request: Request<GetSalesOrderRequest>,
    ) -> Result<Response<GetSalesOrderResponse>, Status> {
        let request = request.into_inner();
        let (Some(tenant_id), Some(id)) = (
            parse_id(&request.tenant_id),
            parse_id(&request.sales_order_id),
        ) else {
            return Ok(Response::new(GetSalesOrderResponse::default()));
        };
        let Some(order) = sales_orders::Model::find_for_tenant(&self.db, tenant_id, id)
            .await
            .map_err(|err| query_failed("get_sales_order", &err))?
        else {
            return Ok(Response::new(GetSalesOrderResponse::default()));
        };
        let detail = sales_orders::Model::detail(&self.db, order)
            .await
            .map_err(|err| query_failed("get_sales_order", &err))?;
        Ok(Response::new(GetSalesOrderResponse {
            sales_order: Some(describe_order(detail)?),
        }))
    }
}
