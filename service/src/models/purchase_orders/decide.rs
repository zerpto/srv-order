use loco_rs::prelude::*;

use super::{Decision, Model, Status};
use crate::models::handled_events;

impl Model {
    /// Applies an approver's decision (the event `approval.decided`) to the
    /// tenant's order. Returns whether the order changed.
    ///
    /// Idempotent on `event_id`: the id is recorded in the same transaction,
    /// so a redelivered event changes nothing. A decision is also ignored
    /// when the order is gone, is no longer pending approval, or waits on a
    /// different approval request than the one decided.
    ///
    /// Approved moves the order to approved, keeps the approval id and
    /// records `purchase_order.approved` in the same transaction. Rejected
    /// returns it to draft and clears the approval id.
    ///
    /// # Errors
    ///
    /// When a query fails; nothing is recorded then, so the event can be
    /// redelivered.
    pub async fn decide(
        db: &DatabaseConnection,
        event_id: Uuid,
        tenant_id: Uuid,
        order_id: Uuid,
        approval_id: Uuid,
        decision: Decision,
    ) -> ModelResult<bool> {
        let txn = db.begin().await?;
        if !handled_events::Model::record(&txn, event_id, "approval.decided").await? {
            // Dropping the transaction rolls it back.
            return Ok(false);
        }
        let current = match Self::lock(&txn, tenant_id, order_id).await {
            Ok(order) => order,
            Err(ModelError::EntityNotFound) => {
                txn.commit().await?;
                return Ok(false);
            }
            Err(err) => return Err(err),
        };
        let waiting = current.status == Status::PendingApproval.as_str()
            && current
                .approval_id
                .is_none_or(|stored| stored == approval_id);
        if !waiting {
            txn.commit().await?;
            return Ok(false);
        }
        let mut order = current.into_active_model();
        match decision {
            Decision::Approved => {
                order.status = ActiveValue::set(Status::Approved.as_str().to_string());
                order.approval_id = ActiveValue::set(Some(approval_id));
            }
            Decision::Rejected => {
                order.status = ActiveValue::set(Status::Draft.as_str().to_string());
                order.approval_id = ActiveValue::set(None);
            }
        }
        let order = order.update(&txn).await?;
        if decision == Decision::Approved {
            crate::events::purchase_order_approved(&txn, &order).await?;
        }
        txn.commit().await?;
        Ok(true)
    }
}
