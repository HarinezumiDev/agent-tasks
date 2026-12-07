use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub secure_cookies: bool,
}

impl AppState {
    pub fn new(pool: SqlitePool, secure_cookies: bool) -> Self {
        Self {
            pool,
            secure_cookies,
        }
    }
}
