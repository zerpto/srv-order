use serde::Deserialize;
use uuid::Uuid;
use zerpto_core::http::{filters::QueryParam, problem::Problem};

use crate::{
    http::IdKind,
    models::{
        purchase_orders::{Filter, Status},
        Sort,
    },
};

/// The query of `GET /v1/purchasing/orders`, besides the paging.
#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub status: Option<String>,
    pub vendor_id: Option<String>,
    pub sort: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
}

impl ListQuery {
    /// # Errors
    ///
    /// `400` for an unknown `status` or `sort`, or a malformed time.
    pub fn into_domain(self) -> Result<(Filter, Sort), Problem> {
        let sort = match self.sort.as_deref() {
            None => Sort::default(),
            Some(value) => Sort::parse(value).ok_or_else(|| {
                Problem::bad_request(
                    "invalid_sort",
                    "`sort` must be `created_at`, `order_date` or `number`, with `-` in front for descending.",
                )
                .field("sort")
            })?,
        };
        let status = self
            .status
            .as_deref()
            .map(|value| {
                Status::parse(value).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_status",
                        "`status` is not a purchase order status.",
                    )
                    .field("status")
                })
            })
            .transpose()?;
        let filter = Filter {
            status,
            // An id that is not a vendor id matches nothing.
            vendor_id: self
                .vendor_id
                .map(|id| IdKind::Vendor.ids().parse(&id).unwrap_or(Uuid::nil())),
            created_after: QueryParam::new(
                self.created_after.as_deref(),
                "created_after",
                "invalid_created_after",
            )
            .timestamp()?,
            created_before: QueryParam::new(
                self.created_before.as_deref(),
                "created_before",
                "invalid_created_before",
            )
            .timestamp()?,
        };
        Ok((filter, sort))
    }
}
