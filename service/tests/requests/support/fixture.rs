use uuid::Uuid;
use zerpto_order::http::IdKind;

/// The users and records the stand-ins know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixture {
    /// May do everything.
    Owner,
    /// Holds only `purchasing.read` and `sales.read`.
    Reader,
    /// Holds nothing.
    Outsider,
    Vendor,
    OtherVendor,
    ArchivedVendor,
    Customer,
    ArchivedCustomer,
    ExpenseAccount,
    RevenueAccount,
    /// A grouping account: nothing can be posted to it.
    HeaderAccount,
    /// Stocked goods with a purchase and a sales account.
    Item,
    /// A service with a purchase and a sales account.
    ServiceItem,
    ArchivedItem,
    /// Its accounts are the grouping account.
    HeaderAccountItem,
    /// It has no accounts.
    BareItem,
}

impl Fixture {
    pub const fn uuid(self) -> Uuid {
        Uuid::from_u128(0x0192_f000_0000_7000_8000_0000_0000_0000 + self as u128)
    }

    /// The API id; users are written as IAM writes them.
    pub fn id(self) -> String {
        let kind = match self {
            Self::Owner | Self::Reader | Self::Outsider => return format!("usr-{}", self.uuid()),
            Self::Vendor | Self::OtherVendor | Self::ArchivedVendor => IdKind::Vendor,
            Self::Customer | Self::ArchivedCustomer => IdKind::Customer,
            Self::ExpenseAccount | Self::RevenueAccount | Self::HeaderAccount => IdKind::Account,
            Self::Item
            | Self::ServiceItem
            | Self::ArchivedItem
            | Self::HeaderAccountItem
            | Self::BareItem => IdKind::Item,
        };
        kind.ids().encode(&self.uuid())
    }
}
