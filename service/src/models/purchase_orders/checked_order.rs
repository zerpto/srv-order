use chrono::NaiveDate;
use uuid::Uuid;

use crate::models::order_lines::PricedLines;

/// A new order the peers have accepted, ready to store.
#[derive(Debug)]
pub struct CheckedOrder {
    pub vendor_id: Uuid,
    pub order_date: NaiveDate,
    pub expected_date: Option<NaiveDate>,
    pub currency: String,
    pub notes: Option<String>,
    pub priced: PricedLines,
}
