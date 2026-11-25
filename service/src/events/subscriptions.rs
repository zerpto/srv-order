use std::sync::Arc;

use zerpto_core::events::consumer::Subscription;

use super::{
    ApprovalDecidedHandler, ArInvoicePostedHandler, ArInvoiceVoidedHandler, DeliveryPostedHandler,
    GoodsReceiptPostedHandler,
};

/// The events this service consumes: IAM's decisions on approval requests, the
/// goods receipts and deliveries fulfillment posted, and the customer invoices
/// invoicing posted or voided.
#[must_use]
pub fn subscriptions() -> Vec<Subscription> {
    vec![
        Subscription {
            stream: "IAM".to_string(),
            durable: "order-approval-decided".to_string(),
            filter_subject: "zerpto.iam.approval.decided".to_string(),
            handler: Arc::new(ApprovalDecidedHandler),
        },
        Subscription {
            stream: "FULFILLMENT".to_string(),
            durable: "order-goods-receipt-posted".to_string(),
            filter_subject: "zerpto.fulfillment.goods_receipt.posted".to_string(),
            handler: Arc::new(GoodsReceiptPostedHandler),
        },
        Subscription {
            stream: "FULFILLMENT".to_string(),
            durable: "order-delivery-posted".to_string(),
            filter_subject: "zerpto.fulfillment.delivery.posted".to_string(),
            handler: Arc::new(DeliveryPostedHandler),
        },
        Subscription {
            stream: "INVOICING".to_string(),
            durable: "order-ar-invoice-posted".to_string(),
            filter_subject: "zerpto.invoicing.ar_invoice.posted".to_string(),
            handler: Arc::new(ArInvoicePostedHandler),
        },
        Subscription {
            stream: "INVOICING".to_string(),
            durable: "order-ar-invoice-voided".to_string(),
            filter_subject: "zerpto.invoicing.ar_invoice.voided".to_string(),
            handler: Arc::new(ArInvoiceVoidedHandler),
        },
    ]
}
