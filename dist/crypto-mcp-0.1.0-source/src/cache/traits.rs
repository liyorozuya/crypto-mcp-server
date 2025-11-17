//! Cache trait definitions

use async_trait::async_trait;

/// Trait for cache implementations
#[async_trait]
pub trait Cache<K, V>: Send + Sync
where
    K: Send + Sync,
    V: Send + Sync + Clone,
{
    /// Get a value from cache
    async fn get(&self, key: &K) -> Option<V>;

    /// Insert a value into cache
    async fn set(&self, key: K, value: V);

    /// Remove a value from cache
    async fn remove(&self, key: &K);

    /// Clear all entries
    async fn clear(&self);

    /// Check if key exists
    async fn contains_key(&self, key: &K) -> bool;
}

