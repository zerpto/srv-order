use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::LineError;
use crate::grpc::peers;

/// Orders are in the tenant's base currency, which IAM holds.
///
/// # Errors
///
/// `422 currency_mismatch`, or `503 iam_unavailable`.
pub async fn check_currency(
    ctx: &AppContext,
    tenant_id: Uuid,
    currency: &str,
) -> Result<(), Problem> {
    if currency != peers::base_currency(ctx, tenant_id).await? {
        return Err(LineError::CurrencyMismatch.into());
    }
    Ok(())
}
