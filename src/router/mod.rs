pub use crate::router::create_router;
mod products;
mod router;
mod users;

use std::sync::Arc;

use sqlx::PgPool;
use tokio::sync::Semaphore;

#[derive(Clone)]
pub(super) struct AppState {
    pub(super) pool: PgPool,
    pub(super) hash_semaphore: Arc<Semaphore>,
}
