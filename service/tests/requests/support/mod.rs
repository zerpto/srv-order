//! Stand-ins for IAM and the peers on the port `config/test.yaml` points at,
//! fixed records they know, signed tokens and a request helper.

mod accounting_stub;
mod call;
mod fixture;
mod iam_stub;
mod inventory_stub;
mod invoiced;
mod partner_stub;
mod posted;
mod stub;
mod stub_state;
mod stubs;
mod token_for;

pub use call::call;
pub use fixture::Fixture;
pub use invoiced::invoiced;
pub use posted::{hand, plain, posted};
pub use stubs::Stubs;
pub use token_for::token_for;
