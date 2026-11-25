use uuid::Uuid;

/// What IAM answered when asked whether a submitted order needs approval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalOutcome {
    /// No rule covers the order: it is approved at once.
    NotRequired,
    /// An approval request is open: the order waits for an approver.
    Pending(Uuid),
}
