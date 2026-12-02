use std::env;

use sqlx::{postgres::PgPoolOptions, PgPool};
use tokio::sync::OnceCell;

static POOL: OnceCell<PgPool> = OnceCell::const_new();
async fn init_db() -> PgPool {
    let database_url = env::var("DATABASE_URL").expect("No DATABASE_URL found");
    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed Connect to Database")
}
pub async fn get_db() -> &'static PgPool {
    POOL.get_or_init(init_db).await
}
