use zerpto_core::http::problem::Problem;

use crate::models::sales_orders::OrderError;

impl From<OrderError> for Problem {
    fn from(err: OrderError) -> Self {
        match err {
            OrderError::UnknownCustomer => {
                Self::unprocessable("unknown_customer", "This customer does not exist.")
                    .field("customer_id")
            }
            OrderError::CustomerArchived => Self::unprocessable(
                "customer_archived",
                "This customer is archived and cannot take new orders.",
            )
            .field("customer_id"),
            OrderError::NotEditable => {
                Self::conflict("order_not_editable", "Only a draft order can be edited.")
            }
            OrderError::NotConfirmable => Self::conflict(
                "order_not_confirmable",
                "Only a draft order can be confirmed.",
            ),
            OrderError::HasNoLines => {
                Self::unprocessable("order_has_no_lines", "Add a line before confirming.")
            }
            OrderError::InsufficientStock => Self::unprocessable(
                "insufficient_stock",
                "A stocked item has less available than the order asks for.",
            )
            .field("lines"),
            OrderError::ChangedWhileConfirming => Self::conflict(
                "order_changed",
                "The order changed while it was being confirmed. Try again.",
            ),
            OrderError::HasDeliveries => Self::conflict(
                "has_deliveries",
                "Goods were delivered against this order, so it cannot be cancelled.",
            ),
            OrderError::AlreadyCancelled => Self::conflict(
                "order_already_cancelled",
                "This order is already cancelled.",
            ),
        }
    }
}
