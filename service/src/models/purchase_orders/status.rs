/// Where a purchase order is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Draft,
    PendingApproval,
    Approved,
    /// Set by a posted goods receipt ([`super::Model::receive`]).
    PartiallyReceived,
    /// Set by a posted goods receipt ([`super::Model::receive`]).
    Received,
    Closed,
    Cancelled,
}

impl Status {
    /// As stored and as the API writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::PendingApproval => "pending_approval",
            Self::Approved => "approved",
            Self::PartiallyReceived => "partially_received",
            Self::Received => "received",
            Self::Closed => "closed",
            Self::Cancelled => "cancelled",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        [
            Self::Draft,
            Self::PendingApproval,
            Self::Approved,
            Self::PartiallyReceived,
            Self::Received,
            Self::Closed,
            Self::Cancelled,
        ]
        .into_iter()
        .find(|status| status.as_str() == value)
    }
}
