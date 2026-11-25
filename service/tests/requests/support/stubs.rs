use tonic::transport::Server;
use zerpto_proto::{
    accounting::v1::accounts_server::AccountsServer,
    iam::v1::{
        approvals_server::ApprovalsServer, authorization_server::AuthorizationServer,
        tenants_server::TenantsServer, RequestApprovalRequest,
    },
    inventory::v1::{items_server::ItemsServer, stock_server::StockServer},
    partner::v1::{customers_server::CustomersServer, vendors_server::VendorsServer},
};

use uuid::Uuid;

use super::stub::Stub;

/// IAM and every peer, running until dropped.
pub struct Stubs {
    stub: Stub,
    server: tokio::task::JoinHandle<()>,
}

impl Stubs {
    pub async fn start() -> Self {
        let stub = Stub::default();
        let addr = "127.0.0.1:18790".parse().unwrap();
        let router = Server::builder()
            .add_service(AuthorizationServer::new(stub.clone()))
            .add_service(TenantsServer::new(stub.clone()))
            .add_service(ApprovalsServer::new(stub.clone()))
            .add_service(VendorsServer::new(stub.clone()))
            .add_service(CustomersServer::new(stub.clone()))
            .add_service(ItemsServer::new(stub.clone()))
            .add_service(StockServer::new(stub.clone()))
            .add_service(AccountsServer::new(stub.clone()));
        let server = tokio::spawn(async move {
            router.serve(addr).await.unwrap();
        });
        // Lets the server bind before the first call.
        tokio::task::yield_now().await;
        Self { stub, server }
    }

    /// Sets the quantity on hand of `Fixture::Item`.
    pub fn set_on_hand(&self, quantity: &str) {
        self.stub.0.lock().unwrap().on_hand = quantity.to_string();
    }

    /// Takes partner, inventory and accounting down; IAM keeps answering.
    pub fn take_peers_down(&self) {
        self.stub.0.lock().unwrap().peers_down = true;
    }

    /// Makes IAM's rules cover every order: a request is answered `PENDING`
    /// with this approval id.
    pub fn require_approval(&self, approval_id: Uuid) {
        self.stub.0.lock().unwrap().pending_approval = Some(approval_id.to_string());
    }

    /// Makes the approvals service of IAM unreachable; the rest of IAM keeps answering.
    pub fn take_approvals_down(&self) {
        self.stub.0.lock().unwrap().approvals_down = true;
    }

    /// The approval requests IAM received so far.
    pub fn approval_requests(&self) -> Vec<RequestApprovalRequest> {
        self.stub.0.lock().unwrap().approval_requests.clone()
    }
}

impl Drop for Stubs {
    fn drop(&mut self) {
        self.server.abort();
    }
}
