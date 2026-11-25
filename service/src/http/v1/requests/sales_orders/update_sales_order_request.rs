use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{
    helpers::non_blank,
    http::{nullable::Nullable, problem::Problem},
};

use crate::{
    http::v1::requests::{parse_date::parse_date, OrderLineRequest},
    models::sales_orders::OrderChanges,
};

/// `PATCH /v1/sales/orders/{id}`: only the fields sent change, and only on a draft.
/// `lines` replaces the whole list; `delivery_date` and `notes` are cleared by
/// sending `null`.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateSalesOrderRequest {
    pub customer_id: Option<String>,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub order_date: Option<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    #[validate(custom(function = "crate::http::v1::requests::rules::nullable_date"))]
    pub delivery_date: Nullable<String>,
    #[validate(custom(function = "crate::http::v1::requests::rules::currency"))]
    pub currency: Option<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub notes: Nullable<String>,
    #[validate(nested)]
    pub lines: Option<Vec<OrderLineRequest>>,
}

impl UpdateSalesOrderRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a value that does not parse.
    pub fn into_domain(self) -> Result<OrderChanges, Problem> {
        Ok(OrderChanges {
            customer_id: self.customer_id,
            order_date: self
                .order_date
                .map(|date| parse_date(&date, "order_date"))
                .transpose()?,
            delivery_date: self
                .delivery_date
                .into_change()
                .map(|date| {
                    non_blank(date)
                        .map(|date| parse_date(&date, "delivery_date"))
                        .transpose()
                })
                .transpose()?,
            currency: self.currency.map(|c| c.trim().to_uppercase()),
            notes: self.notes.into_change().map(non_blank),
            lines: self
                .lines
                .map(|lines| {
                    lines
                        .into_iter()
                        .map(OrderLineRequest::into_domain)
                        .collect::<Result<_, _>>()
                })
                .transpose()?,
        })
    }
}
