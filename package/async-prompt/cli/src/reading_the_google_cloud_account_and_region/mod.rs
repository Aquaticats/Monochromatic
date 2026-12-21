//! What:
//! Reads the Google Cloud account and compute region that `gcloud` itself would resolve:
//! the active configuration's folder,
//! the active configuration's name,
//! the installation-wide and configuration `properties` files,
//! and the properties' environment variables.
//! Why:
//! The prompt segment needs the same account and region `gcloud` reports,
//! including the cases where Starship 1.28.0 would show another value;
//! it reads files only and never logs,
//! prints or writes the account.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `account_and_region.rs`:
//!   the record returned with the account and region,
//!   each present or absent.
//! - `environment.rs`:
//!   the snapshot of variables and platform the reading follows.
//! - `configuration_folder.rs`:
//!   finds the `gcloud` configuration folder from `CLOUDSDK_CONFIG` or the platform default.
//! - `properties_file.rs`:
//!   reads one properties file into its account and region values.
//! - `sdk_root.rs`:
//!   finds the installation-wide `properties` file through the `gcloud` program on `PATH`.
//! - `active_configuration.rs`:
//!   chooses the active configuration name and where its properties text comes from.
//! - `resolving_account_and_region.rs`:
//!   merges those sources in `gcloud`'s order and applies the property environment variables.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './account_and_region';
//! export * from './environment';
//! export * from './configuration_folder';
//! export * from './properties_file';
//! export * from './sdk_root';
//! export * from './active_configuration';
//! export * from './resolving_account_and_region';
//! ```

/// The record returned with the account and region,
/// each present or absent.
pub mod account_and_region;

/// The snapshot of variables and platform the reading follows.
pub mod environment;

/// Finds the `gcloud` configuration folder.
pub mod configuration_folder;

/// Reads one properties file into its account and region values.
pub mod properties_file;

/// Finds the installation-wide `properties` file through the `gcloud` program on `PATH`.
pub mod sdk_root;

/// Chooses the active configuration name and where its properties text comes from.
pub mod active_configuration;

/// Merges the property sources in `gcloud`'s order and applies the property environment variables.
pub mod resolving_account_and_region;
