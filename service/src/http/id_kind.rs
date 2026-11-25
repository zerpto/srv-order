use zerpto_core::http::ids::ApiIds;

/// The API id prefixes this service reads and writes.
///
/// `zerpto-core` registers
/// none. Order owns the purchase and sales order kinds; the others are
/// references to records of other services, and must match the owner's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdKind {
    /// Owned by IAM; only read from the token.
    Tenant,
    /// Owned by IAM; read from the token (the user who submits).
    User,
    /// Owned by IAM: the approval request of a purchase order.
    Approval,
    /// Owned by partner.
    Vendor,
    /// Owned by partner.
    Customer,
    /// Owned by inventory.
    Item,
    /// Owned by accounting.
    Account,
    /// Owned by the tax service. No line carries one yet.
    TaxRate,
    /// Owned by quotation. No order names one yet.
    Quotation,
    PurchaseOrder,
    PurchaseOrderLine,
    SalesOrder,
    SalesOrderLine,
}

impl IdKind {
    /// The ids of this kind: `<prefix>-<uuid>`.
    #[must_use]
    pub const fn ids(self) -> ApiIds<'static> {
        ApiIds::new(match self {
            Self::Tenant => "ten",
            Self::User => "usr",
            Self::Approval => "apr",
            Self::Vendor => "vnd",
            Self::Customer => "cus",
            Self::Item => "itm",
            Self::Account => "acc",
            Self::TaxRate => "tax",
            Self::Quotation => "quo",
            Self::PurchaseOrder => "po",
            Self::PurchaseOrderLine => "pol",
            Self::SalesOrder => "so",
            Self::SalesOrderLine => "sol",
        })
    }
}
