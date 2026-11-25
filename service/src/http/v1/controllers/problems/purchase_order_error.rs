use zerpto_core::http::problem::Problem;

use crate::models::purchase_orders::OrderError;

impl From<OrderError> for Problem {
    fn from(err: OrderError) -> Self {
        match err {
            OrderError::UnknownVendor => {
                Self::unprocessable("unknown_vendor", "This vendor does not exist.")
                    .field("vendor_id")
            }
            OrderError::VendorArchived => Self::unprocessable(
                "vendor_archived",
                "This vendor is archived and cannot take new orders.",
            )
            .field("vendor_id"),
            OrderError::NotEditable => {
                Self::conflict("order_not_editable", "Only a draft order can be edited.")
            }
            OrderError::NotSubmittable => Self::conflict(
                "order_not_submittable",
                "Only a draft order can be submitted.",
            ),
            OrderError::HasNoLines => {
                Self::unprocessable("order_has_no_lines", "Add a line before submitting.")
            }
            OrderError::NotCancellable => Self::conflict(
                "order_not_cancellable",
                "This order is closed or already cancelled.",
            ),
            OrderError::HasReceipts => Self::conflict(
                "order_has_receipts",
                "Goods were received against this order; close it instead.",
            ),
            OrderError::NotClosable => Self::conflict(
                "order_not_closable",
                "Only an approved or partially received order can be closed.",
            ),
        }
    }
}
