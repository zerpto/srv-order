use loco_rs::prelude::*;

use super::{Column, Entity, Model};

impl Model {
    /// Reads the tenant's order and locks its row until the transaction ends,
    /// so changes to one order happen one after another.
    ///
    /// # Errors
    ///
    /// When the query fails, or the order is gone.
    pub(super) async fn lock<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .lock_exclusive()
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }
}
