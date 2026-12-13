//! Versioned wire types shared by the bichique runner, control plane, web app
//! and terminal client.
//!
//! The protocol is versioned as a whole. Additive changes stay within the
//! current version; breaking changes require a new `PROTOCOL_VERSION` and a
//! migration note in `docs/event-protocol.md`.

pub mod control;
pub mod events;
pub mod ids;
pub mod memory;
pub mod policy;

pub use control::*;
pub use events::*;
pub use ids::*;
pub use memory::*;
pub use policy::*;

/// Current protocol version. Clients must reject streams from a different
/// major version.
pub const PROTOCOL_VERSION: u32 = 1;

/// Human-readable form of [`PROTOCOL_VERSION`].
pub const PROTOCOL_VERSION_STR: &str = "1";
