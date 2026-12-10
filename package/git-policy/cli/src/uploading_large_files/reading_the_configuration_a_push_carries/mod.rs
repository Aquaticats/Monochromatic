//! Reads the configuration a push carries on its command line,
//! the pairs that -c and --config-env name,
//! and builds the variables a child that reads Git's configuration receives for them.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lfs_command_line_configuration.rs`:
//!   the configuration a push carries on its command line,
//!   read by the upload child and by the switch that turns the upload off.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_configuration_a_push_carries/index.ts: one `export * from './file'` per module below.
//! ```
/// The configuration a push carries on its command line,
/// read by the upload child and by the switch that turns the upload off.
pub mod lfs_command_line_configuration;
