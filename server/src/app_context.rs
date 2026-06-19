use crate::database::SqlitePool;

/// All members are behind `Arc` so this is cheap to clone
pub struct AppContext {
    pool: SqlitePool,
}
impl Clone for AppContext {
    fn clone(&self) -> Self {
        Self {
            pool: self.pool.clone(),
        }
    }
}

impl AppContext {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}
