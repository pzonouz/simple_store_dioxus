use crate::models::categories::{Category, CategorySql};
#[cfg(feature = "server")]
use crate::server::db::get_db;
use dioxus::prelude::*;
use uuid::Uuid;
#[server]
pub async fn get_all_categories() -> Result<Vec<Category>, ServerFnError> {
    use crate::models::categories::CategorySql;

    let db = get_db().await;
    let rows: Vec<CategorySql> = sqlx::query_as!(CategorySql, "SELECT * FROM categories")
        .fetch_all(db)
        .await
        .unwrap();
    let mut v = vec![];
    for row in rows {
        let category = Category {
            id: row.id,
            name: row.name,
            parent: row.parent,
        };
        v.push(category);
    }
    Ok(v)
}
#[server]
pub async fn get_catgeoy_by_id(id: uuid::Uuid) -> Result<Category, ServerFnError> {
    let db = get_db().await;
    let rows: Vec<CategorySql> =
        sqlx::query_as!(CategorySql, "SELECT * FROM categories WHERE id=$1", id)
            .fetch_all(db)
            .await
            .unwrap();
    if rows.len() == 0 {
        let mes = format!("Category id:{} not found", id);
        Err(ServerFnError::new(mes))
    } else {
        let todo = Category {
            id: rows[0].id,
            name: rows[0].name.clone(),
            parent: rows[0].parent,
        };
        Ok(todo)
    }
}
#[server]
pub async fn create_category(name: String, parent: Option<Uuid>) -> Result<Uuid, ServerFnError> {
    let db = get_db().await;
    let cat = sqlx::query_as!(
        CategorySql,
        "INSERT INTO categories (name,parent) VALUES ($1,$2) RETURNING id,name,parent;",
        name,
        parent
    )
    .fetch_one(db)
    .await
    .unwrap();
    Ok(cat.id)
}
#[server]
pub async fn delete_category(id: Uuid) -> Result<(), ServerFnError> {
    let db = get_db().await;
    sqlx::query_as!(CategorySql, "DELETE FROM categories WHERE id=$1", id)
        .execute(db)
        .await
        .unwrap();
    Ok(())
}

#[server]
pub async fn update_category(id: Uuid, name: String, parent: Uuid) -> Result<(), ServerFnError> {
    let db = get_db().await;
    sqlx::query_as!(
        CategorySql,
        "UPDATE categories SET name=$2,parent=$3 WHERE id=$1",
        id,
        name,
        parent
    )
    .execute(db)
    .await
    .unwrap();
    Ok(())
}
