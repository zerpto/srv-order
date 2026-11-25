use uuid::Uuid;

use super::{LineDetail, Model};

/// An order with what an API response needs.
#[derive(Debug)]
pub struct Detail {
    pub order: Model,
    /// The quotation the order was made from. Quotation data: none until it
    /// can convert a quotation into an order here.
    pub quotation_id: Option<Uuid>,
    pub lines: Vec<LineDetail>,
}
