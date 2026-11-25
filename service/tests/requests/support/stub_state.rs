use zerpto_proto::iam::v1::RequestApprovalRequest;

/// What a test can change while the stand-ins run.
#[derive(Debug)]
pub struct StubState {
    /// The quantity on hand of `Fixture::Item`.
    pub on_hand: String,
    /// Partner, inventory and accounting answer `unimplemented`, as while
    /// those services do not serve their contracts.
    pub peers_down: bool,
    /// IAM's approval rules: `Some(id)` makes every request `PENDING` with
    /// that approval id; `None` means no rule covers anything.
    pub pending_approval: Option<String>,
    /// `Approvals` answers `unavailable` (the rest of IAM keeps answering).
    pub approvals_down: bool,
    /// Every `RequestApproval` the stand-in received.
    pub approval_requests: Vec<RequestApprovalRequest>,
}

impl Default for StubState {
    fn default() -> Self {
        Self {
            on_hand: "0.00".to_string(),
            peers_down: false,
            pending_approval: None,
            approvals_down: false,
            approval_requests: Vec::new(),
        }
    }
}
