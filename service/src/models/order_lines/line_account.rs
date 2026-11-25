use uuid::Uuid;

use super::{LineKind, NewLine};
use crate::{grpc::peers::PeerItem, http::IdKind};

/// The line's own account, otherwise the item's account for this kind of
/// order. Whether it accepts postings is checked by the caller.
pub(super) fn line_account(
    line: &NewLine,
    item: Option<&PeerItem>,
    kind: LineKind,
) -> Option<Uuid> {
    line.account_id.as_ref().map_or_else(
        || item.and_then(|item| kind.default_account(item)),
        |api_id| IdKind::Account.ids().parse(api_id),
    )
}
