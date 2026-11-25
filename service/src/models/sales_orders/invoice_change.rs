/// What happened to an invoice that bills sales order lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvoiceChange {
    Posted,
    Voided,
}

impl InvoiceChange {
    /// The event's type, as recorded in `handled_events`.
    #[must_use]
    pub const fn event_type(self) -> &'static str {
        match self {
            Self::Posted => "ar_invoice.posted",
            Self::Voided => "ar_invoice.voided",
        }
    }
}
