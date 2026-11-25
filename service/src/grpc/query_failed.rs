use tonic::Status;

/// The `INTERNAL` status for a failed read, logged with the rpc that ran it.
/// The caller fails closed on it.
#[must_use]
pub fn query_failed(rpc: &str, err: &impl std::fmt::Display) -> Status {
    tracing::error!(error = %err, rpc, "order gRPC query failed");
    Status::internal("The orders could not be read.")
}
