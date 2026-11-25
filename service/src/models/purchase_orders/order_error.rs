/// Why a purchase order was refused. What is wrong with its lines or currency
/// is a `LineError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError {
    UnknownVendor,
    VendorArchived,
    /// Only a draft can be edited.
    NotEditable,
    NotSubmittable,
    HasNoLines,
    NotCancellable,
    /// Goods were received, so the order is closed instead.
    HasReceipts,
    NotClosable,
}
