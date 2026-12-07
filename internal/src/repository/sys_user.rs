use sea_orm::{DbErr, EntityTrait};
use crate::model::sys_user;

pub async fn find_by_id(id: i64) -> Result<Option<sys_user::Model>,DbErr>{
    let db = crate::global::GLOBAL_DATABASE.get().unwrap();

    sys_user::Entity::find_by_id(id).one(db).await
}