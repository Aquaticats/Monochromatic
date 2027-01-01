//! Holds the one provider that asks real Git for a repository fact:
//! the executable path,
//! the global options and the child environment it carries,
//! the one counted query every fact goes through,
//! and the message a fact reports when Git could not be started.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `repository_facts_git_provider.rs`:
//!   the provider that asks real Git for a fact:
//!   the values it holds,
//!   the one query every fact goes through,
//!   and the small messages its questions report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_provider_that_asks_real_git_for_a_repository_fact/index.ts: one `export * from './file'` per module below.
//! ```
/// The provider that asks real Git for a repository fact,
///  beside the interface it implements.
pub mod repository_facts_git_provider;
