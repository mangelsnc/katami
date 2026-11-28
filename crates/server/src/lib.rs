//! The owner's instance: the HTTP boundary of a self-hosted Eternia
//! (ADR 0018, ADR 0019).
//!
//! This is the only crate with network dependencies, which `make
//! check-no-network` enforces. It implements no cryptography (ADR 0004): the
//! primitives it needs come from `eternia-core`.
//!
//! No request body is ever logged, at any level. Unlock requests will carry
//! the heirs' shares, so the rule is a property of the boundary rather than a
//! setting the owner could turn off.

pub mod activation;
pub mod assets;
pub mod check_in;
pub mod check_in_routes;
pub mod check_in_token;
pub mod config;
pub mod documents;
pub mod open_vaults;
pub mod pipeline;
pub mod router;
pub mod runner;
pub mod schedule;
pub mod session;
pub mod throttle;
pub mod timestamp;
pub mod unlock_routes;
pub mod vaults;

pub use config::{Config, ConfigError, Language};
pub use router::{router, Instance};
pub use session::COOKIE_NAME;
