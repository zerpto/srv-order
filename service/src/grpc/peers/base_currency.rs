use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::iam::v1::{tenants_client::TenantsClient, GetTenantRequest};

use super::{Peer, PeerClients};

/// The tenant's base currency, from IAM.
///
/// # Errors
///
/// `503 iam_unavailable` when IAM cannot answer, does not know the tenant or
/// names no currency.
pub async fn base_currency(ctx: &AppContext, tenant_id: Uuid) -> Result<String, Problem> {
    let mut client = TenantsClient::new(PeerClients::require(ctx, Peer::Iam)?.iam);
    let reply = client
        .get_tenant(GetTenantRequest {
            tenant_id: tenant_id.to_string(),
        })
        .await
        .map_err(|status| Peer::Iam.failed(&status))?
        .into_inner();
    if !reply.found || reply.base_currency.is_empty() {
        tracing::error!(%tenant_id, found = reply.found, "iam gave no base currency");
        return Err(Peer::Iam.unavailable());
    }
    Ok(reply.base_currency)
}
