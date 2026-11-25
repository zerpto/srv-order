use tonic::{Request, Response, Status};
use zerpto_proto::inventory::v1::{
    items_server::Items, stock_server::Stock, BatchGetItemsRequest, BatchGetItemsResponse,
    BatchGetStockOnHandRequest, BatchGetStockOnHandResponse, Item, ItemStatus, StockOnHand,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl Items for Stub {
    async fn batch_get_items(
        &self,
        request: Request<BatchGetItemsRequest>,
    ) -> Result<Response<BatchGetItemsResponse>, Status> {
        self.peer()?;
        let expense = Some(Fixture::ExpenseAccount);
        let revenue = Some(Fixture::RevenueAccount);
        let header = Some(Fixture::HeaderAccount);
        let known = [
            (Fixture::Item, ItemStatus::Active, expense, revenue, true),
            (
                Fixture::ServiceItem,
                ItemStatus::Active,
                expense,
                revenue,
                false,
            ),
            (
                Fixture::ArchivedItem,
                ItemStatus::Archived,
                expense,
                revenue,
                false,
            ),
            (
                Fixture::HeaderAccountItem,
                ItemStatus::Active,
                header,
                header,
                false,
            ),
            (Fixture::BareItem, ItemStatus::Active, None, None, false),
        ];
        let ids = request.into_inner().item_ids;
        let account = |fixture: Option<Fixture>| fixture.map(|f| f.uuid().to_string());
        let items = known
            .into_iter()
            .filter(|(item, ..)| ids.contains(&item.uuid().to_string()))
            .map(|(item, status, purchase, sales, is_stocked)| Item {
                item_id: item.uuid().to_string(),
                status: status.into(),
                purchase_account_id: account(purchase),
                sales_account_id: account(sales),
                is_stocked,
                ..Default::default()
            })
            .collect();
        Ok(Response::new(BatchGetItemsResponse { items }))
    }
}

#[tonic::async_trait]
impl Stock for Stub {
    async fn batch_get_stock_on_hand(
        &self,
        request: Request<BatchGetStockOnHandRequest>,
    ) -> Result<Response<BatchGetStockOnHandResponse>, Status> {
        self.peer()?;
        let item = Fixture::Item.uuid().to_string();
        let stock = if request.into_inner().item_ids.contains(&item) {
            vec![StockOnHand {
                item_id: item,
                quantity: self.0.lock().unwrap().on_hand.clone(),
            }]
        } else {
            Vec::new()
        };
        Ok(Response::new(BatchGetStockOnHandResponse { stock }))
    }
}
