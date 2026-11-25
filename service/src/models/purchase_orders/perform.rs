use loco_rs::prelude::*;

use super::{Action, ApprovalOutcome, Model, OrderError, Status};
use crate::models::purchase_order_lines;

impl Model {
    /// Moves the order. The row is locked while its status is checked and
    /// changed, so only one request can win a move.
    ///
    /// Submitting goes through [`Model::submit`], which needs IAM's answer.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn perform(
        self,
        db: &DatabaseConnection,
        action: Action,
    ) -> ModelResult<Result<Self, OrderError>> {
        self.move_to(db, action, action.to(), None).await
    }

    /// Submits the draft: approved at once when IAM needs no approval, else
    /// pending approval with IAM's request stored. Ask IAM first
    /// (`grpc::peers::request_approval`), outside any transaction.
    ///
    /// # Errors
    ///
    /// As [`Model::perform`].
    pub async fn submit(
        self,
        db: &DatabaseConnection,
        outcome: ApprovalOutcome,
    ) -> ModelResult<Result<Self, OrderError>> {
        match outcome {
            ApprovalOutcome::NotRequired => {
                self.move_to(db, Action::Submit, Status::Approved, None)
                    .await
            }
            ApprovalOutcome::Pending(approval_id) => {
                self.move_to(
                    db,
                    Action::Submit,
                    Status::PendingApproval,
                    Some(approval_id),
                )
                .await
            }
        }
    }

    /// Whether the draft can be submitted, read without a lock. Run it before
    /// asking IAM, so a refused order never opens an approval request;
    /// [`Model::submit`] checks again under the lock.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn check_submittable<C: ConnectionTrait>(
        &self,
        db: &C,
    ) -> ModelResult<Result<(), OrderError>> {
        let current = Self::find_for_tenant(db, self.tenant_id, self.id)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        if current.status != Status::Draft.as_str() {
            return Ok(Err(OrderError::NotSubmittable));
        }
        if Self::count_lines(db, self.tenant_id, self.id).await? == 0 {
            return Ok(Err(OrderError::HasNoLines));
        }
        Ok(Ok(()))
    }

    async fn count_lines<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<u64> {
        Ok(purchase_order_lines::Entity::find()
            .filter(purchase_order_lines::Column::TenantId.eq(tenant_id))
            .filter(purchase_order_lines::Column::PurchaseOrderId.eq(id))
            .count(db)
            .await?)
    }

    async fn move_to(
        self,
        db: &DatabaseConnection,
        action: Action,
        to: Status,
        approval_id: Option<Uuid>,
    ) -> ModelResult<Result<Self, OrderError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        let status = Status::parse(&current.status)
            .ok_or_else(|| ModelError::msg("the order has an unknown status"))?;
        if !action.from().contains(&status) {
            return Ok(Err(action.refusal(status)));
        }
        if action == Action::Submit && Self::count_lines(&txn, self.tenant_id, self.id).await? == 0
        {
            return Ok(Err(OrderError::HasNoLines));
        }
        let mut order = current.into_active_model();
        order.status = ActiveValue::set(to.as_str().to_string());
        if approval_id.is_some() {
            order.approval_id = ActiveValue::set(approval_id);
        }
        let order = order.update(&txn).await?;
        // The same transaction, so the event exists exactly when the order is approved.
        if to == Status::Approved {
            crate::events::purchase_order_approved(&txn, &order).await?;
        }
        txn.commit().await?;
        Ok(Ok(order))
    }
}
