use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use super::PurchaseOrderLine;
use crate::{http::IdKind, models::purchase_orders::Detail};

/// A purchase order with its lines and totals.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct PurchaseOrder {
    pub id: String,
    pub number: String,
    pub vendor_id: String,
    pub status: String,
    pub order_date: NaiveDate,
    pub expected_date: Option<NaiveDate>,
    pub currency: String,
    pub notes: Option<String>,
    pub lines: Vec<PurchaseOrderLine>,
    pub subtotal: String,
    pub tax_total: String,
    pub total: String,
    /// Paid ahead against the order, and how much of it no bill has used.
    pub down_payment_paid: String,
    pub down_payment_balance: String,
    /// Set while or after the order is in approval.
    pub approval_id: Option<String>,
    /// The request for quotation the order was made from.
    pub rfq_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Detail> for PurchaseOrder {
    fn from(detail: Detail) -> Self {
        let order = detail.order;
        Self {
            id: IdKind::PurchaseOrder.ids().encode(&order.id),
            number: order.number,
            vendor_id: IdKind::Vendor.ids().encode(&order.vendor_id),
            status: order.status,
            order_date: order.order_date,
            expected_date: order.expected_date,
            currency: order.currency,
            notes: order.notes,
            lines: detail.lines.into_iter().map(Into::into).collect(),
            subtotal: format_amount(&order.subtotal),
            tax_total: format_amount(&order.tax_total),
            total: format_amount(&order.total),
            down_payment_paid: format_amount(&detail.down_payment_paid),
            down_payment_balance: format_amount(&detail.down_payment_balance),
            approval_id: order
                .approval_id
                .map(|id| IdKind::Approval.ids().encode(&id)),
            // TODO(quotation): set once an RFQ can be converted into an order.
            rfq_id: None,
            created_at: order.created_at.with_timezone(&Utc),
            updated_at: order.updated_at.with_timezone(&Utc),
        }
    }
}
