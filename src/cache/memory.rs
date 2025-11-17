//! In-memory cache implementation with TTL and capacity limits

use crate::cache::traits::Cache;
use async_trait::async_trait;
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

/// Cache entry with timestamp for TTL tracking
#[derive(Clone)]
struct CacheEntry<V> {
    value: V,
    created_at: Instant,
}

/// Thread-safe in-memory cache with TTL and capacity limits
pub struct MemoryCache<K, V> {
    data: Arc<RwLock<HashMap<K, CacheEntry<V>>>>,
    insertion_order: Arc<RwLock<VecDeque<K>>>, // Track insertion order for FIFO eviction
    ttl: Duration,
    max_size: Option<usize>,
}

impl<K, V> MemoryCache<K, V>
where
    K: Hash + Eq + Send + Sync + Clone,
    V: Send + Sync + Clone,
{
    /// Create a new cache with default TTL (1 hour) and no size limit
    pub fn new() -> Self {
        Self::with_ttl(Duration::from_secs(3600), None)
    }

    /// Create a new cache with custom TTL and optional max size
    pub fn with_ttl(ttl: Duration, max_size: Option<usize>) -> Self {
        Self {
            data: Arc::new(RwLock::new(HashMap::new())),
            insertion_order: Arc::new(RwLock::new(VecDeque::new())),
            ttl,
            max_size,
        }
    }

    /// Clean up expired entries
    #[allow(dead_code)] // Reserved for future cache maintenance features
    pub async fn cleanup_expired(&self) -> usize {
        let mut data = self.data.write().await;
        let now = Instant::now();
        let initial_size = data.len();
        
        data.retain(|_, entry| {
            now.duration_since(entry.created_at) < self.ttl
        });
        
        initial_size - data.len()
    }

    /// Get cache statistics
    #[allow(dead_code)] // Reserved for future cache monitoring features
    pub async fn stats(&self) -> CacheStats {
        let data = self.data.read().await;
        let now = Instant::now();
        let mut expired_count = 0;
        
        for entry in data.values() {
            if now.duration_since(entry.created_at) >= self.ttl {
                expired_count += 1;
            }
        }
        
        CacheStats {
            size: data.len(),
            max_size: self.max_size,
            expired_entries: expired_count,
        }
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
#[allow(dead_code)] // Reserved for future cache monitoring features
pub struct CacheStats {
    pub size: usize,
    pub max_size: Option<usize>,
    pub expired_entries: usize,
}

#[async_trait]
impl<K, V> Cache<K, V> for MemoryCache<K, V>
where
    K: Hash + Eq + Send + Sync + Clone,
    V: Send + Sync + Clone,
{
    async fn get(&self, key: &K) -> Option<V> {
        // First, try read lock for better concurrency
        let entry = {
            let data = self.data.read().await;
            let entry = data.get(key)?;
            
            // Check if expired (read-only check)
            let now = Instant::now();
            if now.duration_since(entry.created_at) >= self.ttl {
                // Need to remove expired entry, upgrade to write lock
                drop(data);
                let mut data = self.data.write().await;
                data.remove(key);
                // Also remove from insertion order
                let mut order = self.insertion_order.write().await;
                order.retain(|k| k != key);
                return None;
            }
            
            entry.value.clone()
        };
        
        Some(entry)
    }

    async fn set(&self, key: K, value: V) {
        let mut data = self.data.write().await;
        let mut order = self.insertion_order.write().await;
        let is_new_key = !data.contains_key(&key);
        
        // Check capacity limit
        if let Some(max_size) = self.max_size {
            if data.len() >= max_size && is_new_key {
                // Remove oldest entry (FIFO strategy using insertion order)
                if let Some(oldest_key) = order.pop_front() {
                    data.remove(&oldest_key);
                }
            }
        }
        
        // Clean expired entries periodically (every 10% of capacity)
        if let Some(max_size) = self.max_size {
            if data.len() > max_size / 10 {
                let now = Instant::now();
                let expired_keys: Vec<K> = data
                    .iter()
                    .filter(|(_, entry)| now.duration_since(entry.created_at) >= self.ttl)
                    .map(|(k, _)| k.clone())
                    .collect();
                
                for expired_key in &expired_keys {
                    data.remove(expired_key);
                    order.retain(|k| k != expired_key);
                }
            }
        }
        
        // Insert or update entry
        data.insert(key.clone(), CacheEntry {
            value,
            created_at: Instant::now(),
        });
        
        // Update insertion order (only for new keys)
        if is_new_key {
            order.push_back(key);
        }
    }

    async fn remove(&self, key: &K) {
        let mut data = self.data.write().await;
        let mut order = self.insertion_order.write().await;
        data.remove(key);
        order.retain(|k| k != key);
    }

    async fn clear(&self) {
        let mut data = self.data.write().await;
        let mut order = self.insertion_order.write().await;
        data.clear();
        order.clear();
    }

    async fn contains_key(&self, key: &K) -> bool {
        let data = self.data.read().await;
        if let Some(entry) = data.get(key) {
            let now = Instant::now();
            if now.duration_since(entry.created_at) < self.ttl {
                return true;
            }
        }
        false
    }
}

impl<K, V> Default for MemoryCache<K, V>
where
    K: Hash + Eq + Send + Sync + Clone,
    V: Send + Sync + Clone,
{
    fn default() -> Self {
        Self::new()
    }
}

