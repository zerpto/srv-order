use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// How much of each sales order line is on posted invoices, counted from invoicing's events, so it
/// starts at zero. `counted_invoices` keeps one row per invoice, by invoicing's invoice id, so an
/// invoice is never counted twice and a void that arrives before its posting cancels it out.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "ALTER TABLE sales_order_lines ADD COLUMN invoiced_quantity numeric(19,2) NOT NULL DEFAULT 0",
        )
        .await?;
        db.execute_unprepared(
            "CREATE TABLE counted_invoices (
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                voided boolean NOT NULL
            )",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared("DROP TABLE IF EXISTS counted_invoices")
            .await?;
        db.execute_unprepared(
            "ALTER TABLE sales_order_lines DROP COLUMN IF EXISTS invoiced_quantity",
        )
        .await?;
        Ok(())
    }
}
