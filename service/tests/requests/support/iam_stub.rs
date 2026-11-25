use tonic::{Request, Response, Status};
use zerpto_proto::iam::v1::{
    approvals_server::Approvals, authorization_server::Authorization, tenants_server::Tenants,
    AuthorizeRequest, AuthorizeResponse, BatchGetApprovalsByDocumentRequest,
    BatchGetApprovalsByDocumentResponse, Decision, GetTenantRequest, GetTenantResponse, Outcome,
    RequestApprovalRequest, RequestApprovalResponse,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl Authorization for Stub {
    async fn authorize(
        &self,
        request: Request<AuthorizeRequest>,
    ) -> Result<Response<AuthorizeResponse>, Status> {
        let request = request.into_inner();
        let allowed = if request.user_id == Fixture::Outsider.id() {
            false
        } else if request.user_id == Fixture::Reader.id() {
            request.permission_keys.iter().any(|k| k.ends_with(".read"))
        } else {
            true
        };
        let decision = if allowed {
            Decision::Allowed
        } else {
            Decision::Denied
        };
        Ok(Response::new(AuthorizeResponse {
            decision: decision.into(),
            feature_key: String::new(),
            feature_name: String::new(),
        }))
    }
}

#[tonic::async_trait]
impl Tenants for Stub {
    async fn get_tenant(
        &self,
        _request: Request<GetTenantRequest>,
    ) -> Result<Response<GetTenantResponse>, Status> {
        Ok(Response::new(GetTenantResponse {
            found: true,
            base_currency: "IDR".to_string(),
            timezone: "Asia/Jakarta".to_string(),
        }))
    }
}

#[tonic::async_trait]
impl Approvals for Stub {
    async fn request_approval(
        &self,
        request: Request<RequestApprovalRequest>,
    ) -> Result<Response<RequestApprovalResponse>, Status> {
        let mut state = self.0.lock().unwrap();
        if state.approvals_down {
            return Err(Status::unavailable("approvals are down"));
        }
        state.approval_requests.push(request.into_inner());
        let (outcome, approval_id) = match &state.pending_approval {
            Some(id) => (Outcome::Pending, Some(id.clone())),
            None => (Outcome::NotRequired, None),
        };
        Ok(Response::new(RequestApprovalResponse {
            outcome: outcome.into(),
            approval_id,
        }))
    }

    async fn batch_get_approvals_by_document(
        &self,
        _request: Request<BatchGetApprovalsByDocumentRequest>,
    ) -> Result<Response<BatchGetApprovalsByDocumentResponse>, Status> {
        Err(Status::unimplemented("batch_get_approvals_by_document"))
    }
}
