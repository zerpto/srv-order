use chrono::NaiveDate;
use uuid::Uuid;

use crate::models::order_lines::PricedLines;

/// A change the peers have accepted, ready to store.
#[derive(Debug)]
pub struct CheckedChanges {
    pub customer_id: Option<Uuid>,
    pub order_date: Option<NaiveDate>,
    pub delivery_date: Option<Option<NaiveDate>>,
    pub currency: Option<String>,
    pub notes: Option<Option<String>>,
    pub priced: Option<PricedLines>,
}
