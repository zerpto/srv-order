use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::partner::v1::VendorStatus;

use super::OrderError;
use crate::{
    grpc::peers::{self, Peer},
    http::IdKind,
};

/// A vendor the order can be made out to: partner must know it in the tenant
/// and it must not be archived.
///
/// # Errors
///
/// `422 unknown_vendor` or `vendor_archived`, `503 partner_unavailable`.
pub(super) async fn check_vendor(
    ctx: &AppContext,
    tenant_id: Uuid,
    api_id: &str,
) -> Result<Uuid, Problem> {
    let id = IdKind::Vendor
        .ids()
        .parse(api_id)
        .ok_or(OrderError::UnknownVendor)?;
    match peers::vendor_status(ctx, tenant_id, id).await? {
        VendorStatus::Active => Ok(id),
        VendorStatus::Archived => Err(OrderError::VendorArchived.into()),
        VendorStatus::NotFound => Err(OrderError::UnknownVendor.into()),
        VendorStatus::Unspecified => Err(Peer::Partner.unavailable()),
    }
}
