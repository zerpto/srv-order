//! What this service asks of its peers over gRPC.
//!
//! Every call fails closed with
//! `503` when the peer cannot answer, `unimplemented` included. Never call one
//! while a database transaction is open: ask first and pass the answer in.
//!
//! - IAM (`zerpto.iam.v1.Tenants`): `base_currency`.
//! - IAM (`zerpto.iam.v1.Approvals`): `request_approval`.
//! - Partner (`zerpto.partner.v1`): `vendor_status`, `customer_status`.
//! - Inventory (`zerpto.inventory.v1`): `items`, `stock_on_hand`.
//! - Accounting (`zerpto.accounting.v1`): `postable_accounts`.

mod base_currency;
mod customer_status;
mod items;
mod peer;
mod peer_clients;
mod peer_item;
mod peer_settings;
mod postable_accounts;
mod request_approval;
mod stock_on_hand;
mod vendor_status;

pub use base_currency::base_currency;
pub use customer_status::customer_status;
pub use items::items;
pub use peer::Peer;
pub use peer_clients::PeerClients;
pub use peer_item::PeerItem;
pub use peer_settings::PeerSettings;
pub use postable_accounts::postable_accounts;
pub use request_approval::request_approval;
pub use stock_on_hand::stock_on_hand;
pub use vendor_status::vendor_status;
