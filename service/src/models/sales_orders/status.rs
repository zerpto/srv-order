use sea_orm::prelude::Decimal;

use crate::models::sales_order_lines;

/// Where a sales order is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Draft,
    Confirmed,
    /// Set by a posted delivery ([`super::Model::deliver`]).
    PartiallyDelivered,
    /// Set by a posted delivery ([`super::Model::deliver`]).
    Delivered,
    /// Delivered and invoiced in full ([`super::Model::invoice`]).
    Invoiced,
    Cancelled,
}

impl Status {
    /// Where a confirmed order is, by what its lines say has been delivered and invoiced. The two
    /// are counted from different services' events, so the answer does not depend on which arrived
    /// first: `invoiced` needs both in full.
    pub(super) fn of_progress(lines: &[sales_order_lines::Model]) -> Self {
        let delivered = lines
            .iter()
            .all(|line| line.delivered_quantity >= line.quantity);
        if delivered
            && lines
                .iter()
                .all(|line| line.invoiced_quantity >= line.quantity)
        {
            Self::Invoiced
        } else if delivered {
            Self::Delivered
        } else if lines
            .iter()
            .any(|line| line.delivered_quantity > Decimal::ZERO)
        {
            Self::PartiallyDelivered
        } else {
            Self::Confirmed
        }
    }

    /// As stored and as the API writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Confirmed => "confirmed",
            Self::PartiallyDelivered => "partially_delivered",
            Self::Delivered => "delivered",
            Self::Invoiced => "invoiced",
            Self::Cancelled => "cancelled",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        [
            Self::Draft,
            Self::Confirmed,
            Self::PartiallyDelivered,
            Self::Delivered,
            Self::Invoiced,
            Self::Cancelled,
        ]
        .into_iter()
        .find(|status| status.as_str() == value)
    }
}
