use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Order headers. `vendor_id` is another service's record: a plain UUID with no
/// foreign key. A number is unique within a tenant.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE purchase_orders (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                vendor_id uuid NOT NULL,
                number varchar NOT NULL,
                status varchar NOT NULL CHECK (status IN ('draft', 'pending_approval', 'approved', 'partially_received', 'received', 'closed', 'cancelled')),
                order_date date NOT NULL,
                expected_date date NULL,
                currency varchar NOT NULL,
                notes text NULL,
                subtotal numeric(19,2) NOT NULL,
                tax_total numeric(19,2) NOT NULL,
                total numeric(19,2) NOT NULL
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX idx_purchase_orders_tenant_number ON purchase_orders (tenant_id, number)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_purchase_orders_tenant_status ON purchase_orders (tenant_id, status)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_purchase_orders_tenant_vendor_id ON purchase_orders (tenant_id, vendor_id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_purchase_orders_tenant_created ON purchase_orders (tenant_id, created_at, id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS purchase_orders")
            .await?;
        Ok(())
    }
}
