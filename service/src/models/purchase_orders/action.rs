use super::{OrderError, Status};

/// A move of an order that needs no body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Submit,
    Cancel,
    Close,
}

impl Action {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Submit => "submit",
            Self::Cancel => "cancel",
            Self::Close => "close",
        }
    }

    /// The statuses the move starts from. Cancelling relies on receiving to
    /// move an order with posted receipts to a received status.
    #[must_use]
    pub const fn from(self) -> &'static [Status] {
        match self {
            Self::Submit => &[Status::Draft],
            Self::Cancel => &[Status::Draft, Status::PendingApproval, Status::Approved],
            Self::Close => &[Status::Approved, Status::PartiallyReceived],
        }
    }

    /// Where it ends. Submitting ends here only when IAM needs no approval;
    /// otherwise the order waits in `pending_approval` (`Model::submit`).
    #[must_use]
    pub const fn to(self) -> Status {
        match self {
            Self::Submit => Status::Approved,
            Self::Cancel => Status::Cancelled,
            Self::Close => Status::Closed,
        }
    }

    /// Why an order in `status` cannot make this move.
    #[must_use]
    pub const fn refusal(self, status: Status) -> OrderError {
        match (self, status) {
            (Self::Submit, _) => OrderError::NotSubmittable,
            (Self::Cancel, Status::PartiallyReceived | Status::Received) => OrderError::HasReceipts,
            (Self::Cancel, _) => OrderError::NotCancellable,
            (Self::Close, _) => OrderError::NotClosable,
        }
    }
}
