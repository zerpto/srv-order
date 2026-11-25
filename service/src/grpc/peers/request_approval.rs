use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_core::{helpers::format_amount, http::problem::Problem};
use zerpto_proto::iam::v1::{
    approvals_client::ApprovalsClient, DocumentType, Outcome, RequestApprovalRequest,
};

use super::{Peer, PeerClients};
use crate::models::purchase_orders::ApprovalOutcome;

/// Asks IAM whether a purchase order needs approval and, if it does, opens
/// the request. IAM answers the same for the same order while a request is
/// open, so a retry is safe.
///
/// # Errors
///
/// `503 iam_unavailable` when IAM cannot answer or gives an answer this
/// service cannot use.
pub async fn request_approval(
    ctx: &AppContext,
    tenant_id: Uuid,
    order_id: Uuid,
    number: &str,
    total: &Decimal,
    currency: &str,
    requested_by: Uuid,
) -> Result<ApprovalOutcome, Problem> {
    let mut client = ApprovalsClient::new(PeerClients::require(ctx, Peer::Iam)?.iam);
    let reply = client
        .request_approval(RequestApprovalRequest {
            tenant_id: tenant_id.to_string(),
            document_type: DocumentType::PurchaseOrder.into(),
            document_id: order_id.to_string(),
            document_number: number.to_string(),
            amount: format_amount(total),
            currency: currency.to_string(),
            requested_by: requested_by.to_string(),
        })
        .await
        .map_err(|status| Peer::Iam.failed(&status))?
        .into_inner();
    match reply.outcome() {
        Outcome::NotRequired => Ok(ApprovalOutcome::NotRequired),
        Outcome::Pending => reply
            .approval_id
            .as_deref()
            .and_then(|id| Uuid::parse_str(id).ok())
            .map(ApprovalOutcome::Pending)
            .ok_or_else(|| {
                tracing::error!(%order_id, "iam answered pending without an approval id");
                Peer::Iam.unavailable()
            }),
        Outcome::Unspecified => {
            tracing::error!(%order_id, "iam gave no approval outcome");
            Err(Peer::Iam.unavailable())
        }
    }
}
