//! Audit a GitHub profile the way a recruiter reads it.

pub mod audit;
pub mod github;
pub mod report;

pub use audit::{audit, Audit};
pub use github::{Client, Repo};
