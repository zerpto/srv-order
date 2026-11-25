use tonic::Status;
use zerpto_core::http::problem::Problem;

/// A service this one asks over gRPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Peer {
    Iam,
    Partner,
    Inventory,
    Accounting,
}

impl Peer {
    /// The `503` every call to this peer fails closed with.
    #[must_use]
    pub fn unavailable(self) -> Problem {
        let (code, message) = match self {
            Self::Iam => (
                "iam_unavailable",
                "The company's settings or approval rules could not be checked. Try again shortly.",
            ),
            Self::Partner => (
                "partner_unavailable",
                "The customer or vendor could not be checked. Try again shortly.",
            ),
            Self::Inventory => (
                "inventory_unavailable",
                "Items and stock could not be checked. Try again shortly.",
            ),
            Self::Accounting => (
                "accounting_unavailable",
                "Accounts could not be checked. Try again shortly.",
            ),
        };
        Problem::service_unavailable(code, message)
    }

    /// Logs a failed call and answers [`Peer::unavailable`].
    #[must_use]
    pub fn failed(self, status: &Status) -> Problem {
        tracing::error!(peer = ?self, %status, "peer gRPC call failed");
        self.unavailable()
    }
}
