use sea_orm::{prelude::*, ActiveValue, SqlErr};

use super::{ActiveModel, Model};

impl Model {
    /// Writes the id of a consumed event. Returns `false` when it was already
    /// there, which means the event was handled before.
    ///
    /// Call it first in the transaction of the change. When it returns `false`
    /// the statement failed inside Postgres, so the transaction is unusable:
    /// drop it (roll back) and stop.
    ///
    /// # Errors
    ///
    /// When the insert fails for any other reason.
    pub async fn record<C: ConnectionTrait>(
        db: &C,
        event_id: Uuid,
        event_type: &str,
    ) -> Result<bool, DbErr> {
        let row = ActiveModel {
            event_id: ActiveValue::set(event_id),
            event_type: ActiveValue::set(event_type.to_string()),
            handled_at: ActiveValue::set(chrono::Utc::now().into()),
        };
        match row.insert(db).await {
            Ok(_) => Ok(true),
            Err(err) if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                Ok(false)
            }
            Err(err) => Err(err),
        }
    }
}
