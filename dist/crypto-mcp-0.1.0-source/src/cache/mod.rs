//! Cache abstraction layer

pub mod traits;
pub mod memory;

pub use memory::MemoryCache;
pub use traits::Cache;

