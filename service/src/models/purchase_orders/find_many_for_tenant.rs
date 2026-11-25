use loco_rs::prelude::*;

use super::{Column, Entity, Model};

impl Model {
    /// The tenant's orders among `ids`, oldest first. An id the tenant does
    /// not have is left out.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_many_for_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        ids: Vec<Uuid>,
    ) -> ModelResult<Vec<Self>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.is_in(ids))
            .order_by_asc(Column::Id)
            .all(db)
            .await?)
    }
}
