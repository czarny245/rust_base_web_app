//! Model Layer
//!
//! Design:
//! - The Model layer normalizes the application's data type
//!   structures and access.
//! - All application code data access must go through the Model layer.
//! - The `ModelManager` holds the internal states/recources
//!   needed by ModelControllers to access data.
//!   (e.g, db_pool, S3 client, redis client).
//! - Model Controllers (e.g. `TaksBmc`, `ProductBmc`) implement
//!   CRUD and other data access methods on a given "entity"
//!   (e.g., `Taks`, `Product`)
//!   (`Bmc is short for Backend Model Controller`).
//! - In frameworks like Axum, Tauri, `ModelManager` are typically
//!   used as App State
//! - ModelManager are designed to be passed as an argument
//!   to all Model Controllers functions.

mod base;
mod error;
mod store;
pub mod task;
pub mod user;
mod util;

use store::{new_db_pool, Db};

pub use self::error::{Error, Result};

#[derive(Clone)]
pub struct ModelManager {
    db: Db,
}

impl ModelManager {
    /// Constructor
    pub async fn new() -> Result<Self> {
        let db = store::new_db_pool().await?;
        Ok(ModelManager { db })
    }

    // Returns the sqlx db pool reference.
    // (expose db to model crate and down the tree)
    pub(in crate::model) fn db(&self) -> &Db {
        &self.db
    }
}
