use sea_orm::DeriveEntityModel;
use sea_orm::entity::prelude::*;


#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "sys_user")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub username: Option<String>,
    pub password: Option<String>,
    pub nickname: Option<String>,
    pub create_at:Option<Time>,
    pub update_at:Option<Time>,
}

impl ActiveModelBehavior for ActiveModel {}
