use sea_orm::{prelude::*, sea_query::Expr};

use super::{Column, Entity, Model};

impl Model {
    /// Records a voided invoice. Returns `true` when its quantities are to be taken back: `false`
    /// when it was voided before, or was never counted. A void that arrives before its posting
    /// leaves the invoice recorded as voided, so the posting counts nothing.
    ///
    /// A concurrent transaction writing the same invoice is waited for.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn uncount<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        invoice_id: Uuid,
    ) -> Result<bool, DbErr> {
        // Only UUIDs go into the statement.
        let inserted = db
            .execute_unprepared(&format!(
                "INSERT INTO counted_invoices (id, tenant_id, voided) \
                 VALUES ('{invoice_id}', '{tenant_id}', true) ON CONFLICT (id) DO NOTHING"
            ))
            .await?;
        if inserted.rows_affected() == 1 {
            return Ok(false);
        }
        let updated = Entity::update_many()
            .col_expr(Column::Voided, Expr::value(true))
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(invoice_id))
            .filter(Column::Voided.eq(false))
            .exec(db)
            .await?;
        Ok(updated.rows_affected == 1)
    }
}
