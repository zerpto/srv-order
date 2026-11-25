use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_proto::order::v1::{
    purchase_orders_server::PurchaseOrders, BatchGetPurchaseOrderLinesRequest,
    BatchGetPurchaseOrderLinesResponse, BatchGetPurchaseOrdersRequest,
    BatchGetPurchaseOrdersResponse,
};

use super::{describe_line_ref::describe_line_ref, describe_order::describe_order};
use crate::{
    grpc::{parse_id::parse_id, query_failed::query_failed},
    models::purchase_orders,
};

/// The most line ids one `BatchGetPurchaseOrderLines` may ask about.
pub const MAX_LINE_IDS: usize = 500;
/// The most order ids one `BatchGetPurchaseOrders` may ask about.
pub const MAX_ORDER_IDS: usize = 100;

/// Serves `zerpto.order.v1.PurchaseOrders`.
///
/// Reads only, scoped by the
/// request's tenant. An unknown, foreign or malformed id is left out of the
/// answer; too many ids is `INVALID_ARGUMENT`, a failed query `INTERNAL`.
pub struct PurchaseOrdersService {
    db: DatabaseConnection,
}

impl PurchaseOrdersService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl PurchaseOrders for PurchaseOrdersService {
    async fn batch_get_purchase_order_lines(
        &self,
        request: Request<BatchGetPurchaseOrderLinesRequest>,
    ) -> Result<Response<BatchGetPurchaseOrderLinesResponse>, Status> {
        let request = request.into_inner();
        if request.line_ids.len() > MAX_LINE_IDS {
            return Err(Status::invalid_argument(
                "line_ids must hold at most 500 ids",
            ));
        }
        let Some(tenant_id) = parse_id(&request.tenant_id) else {
            return Ok(Response::new(BatchGetPurchaseOrderLinesResponse::default()));
        };
        let ids = request
            .line_ids
            .iter()
            .filter_map(|id| parse_id(id))
            .collect();
        let found = purchase_orders::Model::lines_with_orders(&self.db, tenant_id, ids)
            .await
            .map_err(|err| query_failed("batch_get_purchase_order_lines", &err))?;
        let lines = found
            .into_iter()
            .map(|(line, order)| describe_line_ref(line, &order))
            .collect::<Result<Vec<_>, Status>>()?;
        Ok(Response::new(BatchGetPurchaseOrderLinesResponse { lines }))
    }

    async fn batch_get_purchase_orders(
        &self,
        request: Request<BatchGetPurchaseOrdersRequest>,
    ) -> Result<Response<BatchGetPurchaseOrdersResponse>, Status> {
        let request = request.into_inner();
        if request.purchase_order_ids.len() > MAX_ORDER_IDS {
            return Err(Status::invalid_argument(
                "purchase_order_ids must hold at most 100 ids",
            ));
        }
        let Some(tenant_id) = parse_id(&request.tenant_id) else {
            return Ok(Response::new(BatchGetPurchaseOrdersResponse::default()));
        };
        let ids = request
            .purchase_order_ids
            .iter()
            .filter_map(|id| parse_id(id))
            .collect();
        let orders = purchase_orders::Model::find_many_for_tenant(&self.db, tenant_id, ids)
            .await
            .map_err(|err| query_failed("batch_get_purchase_orders", &err))?;
        let details = purchase_orders::Model::details(&self.db, tenant_id, orders)
            .await
            .map_err(|err| query_failed("batch_get_purchase_orders", &err))?;
        let purchase_orders = details
            .into_iter()
            .map(describe_order)
            .collect::<Result<Vec<_>, Status>>()?;
        Ok(Response::new(BatchGetPurchaseOrdersResponse {
            purchase_orders,
        }))
    }
}
