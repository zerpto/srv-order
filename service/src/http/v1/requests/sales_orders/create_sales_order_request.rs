use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{helpers::non_blank, http::problem::Problem};

use crate::{
    http::v1::requests::{parse_date::parse_date, OrderLineRequest},
    models::sales_orders::NewOrder,
};

/// `POST /v1/sales/orders`
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateSalesOrderRequest {
    pub customer_id: String,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub order_date: String,
    #[validate(custom(function = "crate::http::v1::requests::rules::optional_date"))]
    pub delivery_date: Option<String>,
    #[validate(custom(function = "crate::http::v1::requests::rules::currency"))]
    pub currency: String,
    pub notes: Option<String>,
    #[validate(length(min = 1, message = "An order needs at least one line."), nested)]
    pub lines: Vec<OrderLineRequest>,
}

impl CreateSalesOrderRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a value that does not parse.
    pub fn into_domain(self) -> Result<NewOrder, Problem> {
        Ok(NewOrder {
            customer_id: self.customer_id,
            order_date: parse_date(&self.order_date, "order_date")?,
            delivery_date: non_blank(self.delivery_date)
                .map(|date| parse_date(&date, "delivery_date"))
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
