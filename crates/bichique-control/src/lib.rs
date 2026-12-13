//! Control plane library for bichique.
//!
//! The control plane owns organizations, teams, projects, tasks, sessions,
//! policies, audit entries and memory metadata. It uses Toasty models backed by
//! PostgreSQL, with row-level security scoped by organization.
#![recursion_limit = "512"]

pub mod audit;
pub mod control;
pub mod db;
pub mod error;
pub mod mapping;
pub mod models;
pub mod org;
pub mod policy;
pub mod project;
pub mod queue;
pub mod session;
pub mod task;
pub mod team;

pub use db::{
    ControlPlane, DEFAULT_DATABASE_URL, DEMO_ORG_ID, database_url_from_env, default_org_from_env,
    demo_org_id,
};
pub use error::{ControlError, Result};
