/// An approver's decision, as IAM publishes it in `approval.decided`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Rejected,
}

impl Decision {
    /// Reads the `status` of the event; `None` for a value this service does
    /// not know (new values may be added, and a consumer ignores them).
    #[must_use]
    pub fn parse(status: &str) -> Option<Self> {
        match status {
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }
}
