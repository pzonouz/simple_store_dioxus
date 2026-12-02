use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
pub struct CategoryCreate {
    #[validate(length(min = 1, message = "نام را وارد کنید"))]
    pub name: String,
    pub parent: Option<Uuid>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
pub struct Category {
    pub id: Uuid,
    #[validate(length(min = 1))]
    pub name: String,
    pub parent: Option<Uuid>,
}
#[cfg_attr(feature = "server", derive(sqlx::FromRow))]
pub struct CategorySql {
    pub id: Uuid,
    pub name: String,
    pub parent: Option<Uuid>,
}
