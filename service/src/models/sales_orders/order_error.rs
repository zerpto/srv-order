/// Why a sales order was refused. What is wrong with its lines or currency is
/// a `LineError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderError {
    UnknownCustomer,
    CustomerArchived,
    /// Only a draft can be edited.
    NotEditable,
    NotConfirmable,
    HasNoLines,
    /// A stocked item has less available than the order asks for.
    InsufficientStock,
    /// The lines were replaced while stock was being looked up.
    ChangedWhileConfirming,
    /// Goods were delivered, so the order cannot be cancelled.
    HasDeliveries,
    AlreadyCancelled,
}
