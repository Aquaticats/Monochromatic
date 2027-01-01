//! What:
//! Makes the certificates that the service shows to programs.
//! Why:
//! A program only sends its request when the other side proves to be the site.
//! The service stands in between,
//! so it needs a certificate of its own for each site.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_authority.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './the_authority';
//! ```

/// The authority that signs them,
/// which only programs in a `secret shell` trust.
pub mod the_authority;
