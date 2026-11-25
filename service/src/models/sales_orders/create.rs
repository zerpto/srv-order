use loco_rs::prelude::*;
use sea_orm::SqlErr;

use super::{ActiveModel, CheckedOrder, Model, Status};

impl Model {
    /// Creates a draft order for one customer, numbered in the tenant's sequence.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn create(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        order: &CheckedOrder,
    ) -> ModelResult<Self> {
        // Numbering again after losing a race for the number is safe; this
        // many attempts is far more than a race needs.
        const ATTEMPTS: usize = 3;

        let mut attempt = 1;
        loop {
            match Self::try_create(db, tenant_id, order).await {
                Err(err)
                    if attempt < ATTEMPTS
                        && matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) =>
                {
                    attempt += 1;
                }
                result => return Ok(result?),
            }
        }
    }

    async fn try_create(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        order: &CheckedOrder,
    ) -> Result<Self, DbErr> {
        let txn = db.begin().await?;
        let number = Self::next_number(&txn, tenant_id, order.order_date).await?;
        let created = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            customer_id: ActiveValue::set(order.customer_id),
            number: ActiveValue::set(number),
            status: ActiveValue::set(Status::Draft.as_str().to_string()),
            order_date: ActiveValue::set(order.order_date),
            delivery_date: ActiveValue::set(order.delivery_date),
            currency: ActiveValue::set(order.currency.clone()),
            notes: ActiveValue::set(order.notes.clone()),
            subtotal: ActiveValue::set(order.priced.subtotal),
            tax_total: ActiveValue::set(order.priced.tax_total),
            total: ActiveValue::set(order.priced.total),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        Self::store_lines(&txn, tenant_id, created.id, &order.priced.lines).await?;
        txn.commit().await?;
        Ok(created)
    }
}
