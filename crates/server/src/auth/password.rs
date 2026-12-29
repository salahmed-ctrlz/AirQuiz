use std::sync::Arc;

use argon2::password_hash::phc::PasswordHash;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use tokio::sync::Semaphore;

use crate::error::{Failure, Result};

/// Each Argon2 run takes about 20 MB and a core, so only a few run at once.
const CONCURRENT: usize = 3;

pub(crate) struct Passwords {
    permits: Arc<Semaphore>,
    /// Checked for unknown users so that they take as long as known ones.
    decoy: String,
}

impl Passwords {
    /// Blocking: hashes the decoy.
    pub fn new() -> Result<Self> {
        let decoy = hash_now(&crate::ids::new_token())?;
        Ok(Self { permits: Arc::new(Semaphore::new(CONCURRENT)), decoy })
    }

    pub async fn hash(&self, password: String) -> Result<String> {
        self.run(move || hash_now(&password)).await?
    }

    /// False for a wrong password and for `None` (no such user).
    pub async fn verify(&self, password: String, stored: Option<String>) -> Result<bool> {
        let known = stored.is_some();
        let stored = stored.unwrap_or_else(|| self.decoy.clone());
        let matches = self
            .run(move || {
                PasswordHash::new(&stored)
                    .is_ok_and(|hash| Argon2::default().verify_password(password.as_bytes(), &hash).is_ok())
            })
            .await?;
        Ok(known && matches)
    }

    async fn run<T: Send + 'static>(&self, work: impl FnOnce() -> T + Send + 'static) -> Result<T> {
        let permit = self.permits.clone().acquire_owned().await.map_err(Failure::internal)?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            work()
        })
        .await
        .map_err(Failure::internal)
    }
}

fn hash_now(password: &str) -> Result<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(Failure::internal)
}
