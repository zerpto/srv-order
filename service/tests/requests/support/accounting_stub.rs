use tonic::{Request, Response, Status};
use zerpto_proto::accounting::v1::{
    accounts_server::Accounts, Account, BatchGetAccountsRequest, BatchGetAccountsResponse,
    GetControlAccountsRequest, GetControlAccountsResponse,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl Accounts for Stub {
    async fn batch_get_accounts(
        &self,
        request: Request<BatchGetAccountsRequest>,
    ) -> Result<Response<BatchGetAccountsResponse>, Status> {
        self.peer()?;
        let ids = request.into_inner().account_ids;
        let accounts = [
            (Fixture::ExpenseAccount, true, "5100", "Raw materials"),
            (Fixture::RevenueAccount, true, "4100", "Sales"),
            (Fixture::HeaderAccount, false, "1000", "Assets"),
        ]
        .into_iter()
        .filter(|(account, ..)| ids.contains(&account.uuid().to_string()))
        .map(|(account, accepts_postings, code, name)| Account {
            account_id: account.uuid().to_string(),
            accepts_postings,
            code: code.to_string(),
            name: name.to_string(),
        })
        .collect();
        Ok(Response::new(BatchGetAccountsResponse { accounts }))
    }

    async fn get_control_accounts(
        &self,
        _request: Request<GetControlAccountsRequest>,
    ) -> Result<Response<GetControlAccountsResponse>, Status> {
        Err(Status::unimplemented("get_control_accounts"))
    }
}
