use chrono::NaiveDate;
use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{check_vendor::check_vendor, CheckedChanges};
use crate::models::order_lines::{check_currency, check_lines, LineKind, NewLine};

/// A change to a draft. Every field is optional; a present `None` clears the
/// value, and `lines` replaces the whole list.
#[derive(Debug, Default)]
pub struct OrderChanges {
    /// API id.
    pub vendor_id: Option<String>,
    pub order_date: Option<NaiveDate>,
    pub expected_date: Option<Option<NaiveDate>>,
    pub currency: Option<String>,
    pub notes: Option<Option<String>>,
    pub lines: Option<Vec<NewLine>>,
}

impl OrderChanges {
    /// Checks what changes with the services that own it. A change to none of
    /// the currency, vendor and lines asks nobody. Calls peers, so never run
    /// it inside a database transaction.
    ///
    /// # Errors
    ///
    /// `422` for a refused change, `503` when a peer cannot answer.
    pub async fn check(self, ctx: &AppContext, tenant_id: Uuid) -> Result<CheckedChanges, Problem> {
        if let Some(currency) = &self.currency {
            check_currency(ctx, tenant_id, currency).await?;
        }
        let vendor_id = match &self.vendor_id {
            Some(id) => Some(check_vendor(ctx, tenant_id, id).await?),
            None => None,
        };
        let priced = match self.lines {
            Some(lines) => Some(check_lines(ctx, tenant_id, LineKind::Purchase, lines).await?),
            None => None,
        };
        Ok(CheckedChanges {
            vendor_id,
            order_date: self.order_date,
            expected_date: self.expected_date,
            currency: self.currency,
            notes: self.notes,
            priced,
        })
    }
}
