//! Scoped memory storage for bichique.
//!
//! The scaffold ships an in-memory implementation with explicit ACL checks.
//! A PostgreSQL/pgvector implementation will follow the same trait.

pub mod access;
pub mod error;
pub mod in_memory;
pub mod store;

pub use access::{MemoryFilter, MemoryPrincipal, WriteMemoryRequest};
pub use error::{MemoryError, Result};
pub use in_memory::InMemoryStore;
pub use store::MemoryStore;
