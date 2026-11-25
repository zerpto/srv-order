use chrono::NaiveDate;
use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{check_customer::check_customer, CheckedOrder};
use crate::models::order_lines::{check_currency, check_lines, LineKind, NewLine};

/// An order as the client sends it, already checked for shape.
#[derive(Debug)]
pub struct NewOrder {
    /// API id.
    pub customer_id: String,
    pub order_date: NaiveDate,
    pub delivery_date: Option<NaiveDate>,
    pub currency: String,
    pub notes: Option<String>,
    pub lines: Vec<NewLine>,
}

impl NewOrder {
    /// Checks the currency, customer and lines with the services that own them.
    /// Calls peers, so never run it inside a database transaction.
    ///
    /// # Errors
    ///
    /// `422` for a refused order, `503` when a peer cannot answer.
    pub async fn check(self, ctx: &AppContext, tenant_id: Uuid) -> Result<CheckedOrder, Problem> {
        check_currency(ctx, tenant_id, &self.currency).await?;
        let customer_id = check_customer(ctx, tenant_id, &self.customer_id).await?;
        let priced = check_lines(ctx, tenant_id, LineKind::Sales, self.lines).await?;
        Ok(CheckedOrder {
            customer_id,
            order_date: self.order_date,
            delivery_date: self.delivery_date,
            currency: self.currency,
            notes: self.notes,
            priced,
        })
    }
}
