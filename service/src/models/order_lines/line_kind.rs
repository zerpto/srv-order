use uuid::Uuid;

use crate::grpc::peers::PeerItem;

/// Which side of the books a line is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Purchase,
    Sales,
}

impl LineKind {
    /// The item's account a line of this kind is booked to when it names none.
    #[must_use]
    pub const fn default_account(self, item: &PeerItem) -> Option<Uuid> {
        match self {
            Self::Purchase => item.purchase_account_id,
            Self::Sales => item.sales_account_id,
        }
    }
}
