use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use super::SalesOrderLine;
use crate::{http::IdKind, models::sales_orders::Detail};

/// A sales order with its lines and totals.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct SalesOrder {
    pub id: String,
    pub number: String,
    pub customer_id: String,
    pub status: String,
    pub order_date: NaiveDate,
    pub delivery_date: Option<NaiveDate>,
    pub currency: String,
    pub notes: Option<String>,
    /// The quotation the order was made from.
    pub quotation_id: Option<String>,
    pub lines: Vec<SalesOrderLine>,
    pub subtotal: String,
    pub tax_total: String,
    pub total: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Detail> for SalesOrder {
    fn from(detail: Detail) -> Self {
        let order = detail.order;
        Self {
            id: IdKind::SalesOrder.ids().encode(&order.id),
            number: order.number,
            customer_id: IdKind::Customer.ids().encode(&order.customer_id),
            status: order.status,
            order_date: order.order_date,
            delivery_date: order.delivery_date,
            currency: order.currency,
            notes: order.notes,
            quotation_id: detail
                .quotation_id
                .map(|id| IdKind::Quotation.ids().encode(&id)),
            lines: detail.lines.into_iter().map(Into::into).collect(),
            subtotal: format_amount(&order.subtotal),
            tax_total: format_amount(&order.tax_total),
            total: format_amount(&order.total),
            created_at: order.created_at.with_timezone(&Utc),
            updated_at: order.updated_at.with_timezone(&Utc),
        }
    }
}
