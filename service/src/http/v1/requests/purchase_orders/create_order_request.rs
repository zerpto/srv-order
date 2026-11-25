use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{helpers::non_blank, http::problem::Problem};

use crate::{
    http::v1::requests::{parse_date::parse_date, OrderLineRequest},
    models::purchase_orders::NewOrder,
};

/// `POST /v1/purchasing/orders`
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateOrderRequest {
    pub vendor_id: String,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub order_date: String,
    #[validate(custom(function = "crate::http::v1::requests::rules::optional_date"))]
    pub expected_date: Option<String>,
    #[validate(custom(function = "crate::http::v1::requests::rules::currency"))]
    pub currency: String,
    pub notes: Option<String>,
    #[validate(length(min = 1, message = "An order needs at least one line."), nested)]
    pub lines: Vec<OrderLineRequest>,
}

impl CreateOrderRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a value that does not parse.
    pub fn into_domain(self) -> Result<NewOrder, Problem> {
        Ok(NewOrder {
            vendor_id: self.vendor_id,
            order_date: parse_date(&self.order_date, "order_date")?,
            expected_date: non_blank(self.expected_date)
                .map(|date| parse_date(&date, "expected_date"))
                .transpose()?,
            currency: self.currency.trim().to_uppercase(),
            notes: non_blank(self.notes),
            lines: self
                .lines
                .into_iter()
                .map(OrderLineRequest::into_domain)
                .collect::<Result<_, _>>()?,
        })
    }
}
