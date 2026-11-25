use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::partner::v1::CustomerStatus;

use super::OrderError;
use crate::{
    grpc::peers::{self, Peer},
    http::IdKind,
};

/// A customer the order can be made out to: partner must know it in the tenant
/// and it must not be archived.
///
/// # Errors
///
/// `422 unknown_customer` or `customer_archived`, `503 partner_unavailable`.
pub(super) async fn check_customer(
    ctx: &AppContext,
    tenant_id: Uuid,
    api_id: &str,
) -> Result<Uuid, Problem> {
    let id = IdKind::Customer
        .ids()
        .parse(api_id)
        .ok_or(OrderError::UnknownCustomer)?;
    match peers::customer_status(ctx, tenant_id, id).await? {
        CustomerStatus::Active => Ok(id),
        CustomerStatus::Archived => Err(OrderError::CustomerArchived.into()),
        CustomerStatus::NotFound => Err(OrderError::UnknownCustomer.into()),
        CustomerStatus::Unspecified => Err(Peer::Partner.unavailable()),
    }
}
