use loco_rs::prelude::*;

use super::{CheckedChanges, Model, OrderError, Status};
use crate::models::sales_order_lines;

impl Model {
    /// Changes a draft; new lines replace the old ones and bring new totals.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the change was refused; the outer error is a
    /// failed query.
    pub async fn apply(
        self,
        db: &DatabaseConnection,
        changes: CheckedChanges,
    ) -> ModelResult<Result<Self, OrderError>> {
        let txn = db.begin().await?;
        // Checked again under the lock: the order may have moved on while the
        // peers were being asked.
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status != Status::Draft.as_str() {
            return Ok(Err(OrderError::NotEditable));
        }
        let mut order = current.into_active_model();
        if let Some(customer_id) = changes.customer_id {
            order.customer_id = ActiveValue::set(customer_id);
        }
        if let Some(priced) = changes.priced {
            sales_order_lines::Entity::delete_many()
                .filter(sales_order_lines::Column::TenantId.eq(self.tenant_id))
                .filter(sales_order_lines::Column::SalesOrderId.eq(self.id))
                .exec(&txn)
                .await?;
            Self::store_lines(&txn, self.tenant_id, self.id, &priced.lines).await?;
            order.subtotal = ActiveValue::set(priced.subtotal);
            order.tax_total = ActiveValue::set(priced.tax_total);
            order.total = ActiveValue::set(priced.total);
        }
        if let Some(date) = changes.order_date {
            order.order_date = ActiveValue::set(date);
        }
        if let Some(date) = changes.delivery_date {
            order.delivery_date = ActiveValue::set(date);
        }
        if let Some(currency) = changes.currency {
            order.currency = ActiveValue::set(currency);
        }
        if let Some(notes) = changes.notes {
            order.notes = ActiveValue::set(notes);
        }
        let order = order.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(order))
    }
}
