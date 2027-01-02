//! What:
//!  Report every place outside tests where Rust code takes connections without the shared library.
//! Why:
//!  The decision makes `package/connection-between-a-client-and-its-server` the only place that takes connections,
//!  and a configured allow list tolerates today's exceptions until they move.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export the rule id, the listener check, and the allow-list step
//! ```

/// The rule identifier every finding carries.
pub const RULE: &str = "rust/only-the-library-takes-connections";
/// The shared library the decision names.
pub(crate) const LIBRARY: &str = "package/connection-between-a-client-and-its-server";
/// The decision that makes the shared library the only listener.
pub(crate) const DECISION: &str = "doc/decision/no-server-of-ours-may-stop-taking-connections.md";

/// Allow-list filtering and dead-entry reporting for one run.
#[path = "rust_connection_allow_list.rs"]
mod rust_connection_allow_list;
/// Listener detection in one parsed Rust source.
#[path = "rust_connection_listeners.rs"]
mod rust_connection_listeners;

/// Drop tolerated findings and report allow entries that matched no listener.
pub(crate) use rust_connection_allow_list::apply_allow_list;
/// Report listener calls in one Rust source outside tests.
pub use rust_connection_listeners::check_only_the_library_takes_connections;

/// Keep behavior fixtures out of release artifacts.
#[cfg(test)]
#[path = "rust_only_the_library_takes_connections_tests.rs"]
mod tests;
