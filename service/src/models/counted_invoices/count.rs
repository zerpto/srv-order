use sea_orm::prelude::*;

use super::Model;

impl Model {
    /// Records a posted invoice. Returns `true` when its quantities are to be added: `false` when
    /// the invoice was counted before, or was voided before its posting arrived.
    ///
    /// A concurrent transaction writing the same invoice is waited for.
    ///
    /// # Errors
    ///
    /// When the insert fails.
    pub async fn count<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        invoice_id: Uuid,
    ) -> Result<bool, DbErr> {
        // Only UUIDs go into the statement.
        let inserted = db
            .execute_unprepared(&format!(
                "INSERT INTO counted_invoices (id, tenant_id, voided) \
                 VALUES ('{invoice_id}', '{tenant_id}', false) ON CONFLICT (id) DO NOTHING"
            ))
            .await?;
        Ok(inserted.rows_affected() == 1)
    }
}
