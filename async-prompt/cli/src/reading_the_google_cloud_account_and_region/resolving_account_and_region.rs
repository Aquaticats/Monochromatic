//! What:
//! Resolves the Google Cloud account and compute region from an environment snapshot,
//! following `gcloud`'s order:
//! the installation's properties file first,
//! then the active configuration's file,
//! then each property's environment variable before the files.
//! Why:
//! This is the one function callers use;
//! it never logs,
//! prints or writes the account,
//! and returns each value as found so another piece can mask it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readGoogleCloudAccountAndRegion(): GoogleCloudAccountAndRegion;
//! function resolveGoogleCloudAccountAndRegion(environment: GoogleCloudEnvironment): GoogleCloudAccountAndRegion;
//! ```

/// Import the resolved account and region record.
/// What:
/// `GoogleCloudAccountAndRegion` holds the two optional owned texts this function returns.
/// Why:
/// The caller receives both values together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GoogleCloudAccountAndRegion } from './account_and_region.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::account_and_region::GoogleCloudAccountAndRegion;

/// Import the environment snapshot and its process reader.
/// What:
/// `GoogleCloudEnvironment` is the record of variables and platform;
/// `from_this_process` is the function that copies the running process's values into it.
/// Why:
/// One entry function reads the process,
/// and the other takes a made-up snapshot in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GoogleCloudEnvironment } from './environment.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::environment::{
    GoogleCloudEnvironment,
    from_this_process,
};

/// Import the configuration folder finder.
/// What:
/// `configuration_folder` resolves `CLOUDSDK_CONFIG` or the platform's default folder.
/// Why:
/// Both `active_config` and the configuration files live in that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configurationFolder } from './configuration_folder.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::configuration_folder::configuration_folder;

/// Import the properties record,
/// its file reader and its parser.
/// What:
/// `GoogleCloudProperties` holds the two optional values from one file;
/// `read_properties_file` reads one path;
/// `parse_properties` parses already-read legacy text.
/// Why:
/// The installation and active files are read through these functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GoogleCloudProperties, parseProperties, readPropertiesFile } from './properties_file.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::properties_file::{
    GoogleCloudProperties,
    parse_properties,
    read_properties_file,
};

/// Import the SDK-root properties finder.
/// What:
/// `installation_properties_path` finds the installation-wide `properties` file through `PATH`.
/// Why:
/// `gcloud` loads that file before the active configuration's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installationPropertiesPath } from './sdk_root.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::sdk_root::installation_properties_path;

/// Import the active configuration resolver and its result cases.
/// What:
/// `ActiveConfiguration` says where active properties come from;
/// `active_configuration` chooses that source from the environment and `active_config`.
/// Why:
/// The active configuration's values override the installation's values key by key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ActiveConfiguration, activeConfiguration } from './active_configuration.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::active_configuration::{
    ActiveConfiguration,
    active_configuration,
};

/// What:
/// Reads the Google Cloud account and compute region from this process's environment and files.
/// `GoogleCloudAccountAndRegion` is the record of two optional texts returned.
/// Why:
/// A prompt calls this without arguments;
/// tests use the snapshot-taking function below instead so they never change this process's variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readGoogleCloudAccountAndRegion(): GoogleCloudAccountAndRegion
/// ```
pub fn read_google_cloud_account_and_region() -> GoogleCloudAccountAndRegion {
    // What:
    // `from_this_process()` copies the named variables and platform into one owned record.
    // Why:
    // The resolver then works from a plain value rather than global state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = fromThisProcess();
    // ```
    let environment: GoogleCloudEnvironment = from_this_process();
    // What:
    // `&environment` lends the record to the resolver and returns its `GoogleCloudAccountAndRegion`.
    // Why:
    // The record is not needed after the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolveGoogleCloudAccountAndRegion(environment);
    // ```
    return resolve_google_cloud_account_and_region(&environment);
}

/// What:
/// Resolves the Google Cloud account and compute region from one environment snapshot and the files it names.
/// `GoogleCloudAccountAndRegion` is the record of two optional owned texts returned;
/// the record cannot be borrowed because its texts are parsed into fresh `String`s.
/// Why:
/// Keeping every input in `environment` lets one test cover each record case with a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveGoogleCloudAccountAndRegion(environment: GoogleCloudEnvironment): GoogleCloudAccountAndRegion
/// ```
pub fn resolve_google_cloud_account_and_region(
    environment: &GoogleCloudEnvironment
) -> GoogleCloudAccountAndRegion {
    // What:
    // `let Some(configuration_folder_path) = ... else { return ...; }` extracts the owned folder path
    // or returns the empty record when no folder can be named.
    // `GoogleCloudAccountAndRegion::default()` makes both fields `None`.
    // Why:
    // Without a configuration folder neither `active_config` nor a configuration file can be located.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = configurationFolder(environment);
    // if (folder === undefined) return {};
    // ```
    let Some(configuration_folder_path) = configuration_folder(environment) else {
        return GoogleCloudAccountAndRegion::default();
    };
    // What:
    // `GoogleCloudProperties::default()` starts the file properties with both fields `None`.
    // Why:
    // The installation file may be absent, in which case the active file stands alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let fileProperties: GoogleCloudProperties = {};
    // ```
    let mut file_properties: GoogleCloudProperties = GoogleCloudProperties::default();
    // What:
    // `if let Some(installation_path)` tests the optional path while borrowing it.
    // Why:
    // When the SDK is installed, its `properties` file is loaded before the active file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const installationPath = installationPropertiesPath(environment);
    // if (installationPath !== undefined) fileProperties = readPropertiesFile(installationPath);
    // ```
    if let Some(installation_path) = installation_properties_path(environment) {
        file_properties = read_properties_file(&installation_path);
    }
    // What:
    // `active_configuration(&folder, environment)` returns one of the three active-property cases.
    // The `&configuration_folder_path` lends the folder rather than moving it.
    // Why:
    // The active configuration's properties are loaded after the installation's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const active = activeConfiguration(folder, environment);
    // ```
    let active: ActiveConfiguration = active_configuration(&configuration_folder_path, environment);
    // What:
    // `match` reads each `ActiveConfiguration` variant:
    // no properties gives an empty record,
    // a file path is read from disk,
    // migrated legacy text is parsed directly.
    // `default()` and `parse_properties(...)` both produce owned `GoogleCloudProperties`.
    // Why:
    // The three cases produce the same record shape so the merge below is one path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let activeProperties: GoogleCloudProperties;
    // if (active.kind === 'no properties') activeProperties = {};
    // else if (active.kind === 'file') activeProperties = readPropertiesFile(active.path);
    // else activeProperties = parseProperties(active.text);
    // ```
    let active_properties: GoogleCloudProperties = match active {
        ActiveConfiguration::NoProperties => GoogleCloudProperties::default(),
        ActiveConfiguration::PropertiesFile {
            path,
        } => read_properties_file(&path),
        ActiveConfiguration::MigratedProperties {
            text,
        } => parse_properties(&text),
    };
    // What:
    // `merge_properties` lets each value the active configuration sets override the installation's value.
    // Why:
    // `gcloud` loads the active file second, so its section and key replace the earlier one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fileProperties = mergeProperties(fileProperties, activeProperties);
    // ```
    file_properties = merge_properties(file_properties, active_properties);
    // What:
    // `.as_deref()` borrows the optional environment text as `Option<&str>`;
    // `resolve_property` applies the environment-first order and treats an empty value as unset.
    // `Option<String>` holds the account text or `None`.
    // Why:
    // `CLOUDSDK_CORE_ACCOUNT` overrides the file, and an empty variable hides the file's account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const account: string | undefined = resolveProperty(
    //   environment.cloudsdkCoreAccount,
    //   fileProperties.account,
    // );
    // ```
    let account: Option<String> = resolve_property(
        environment.cloudsdk_core_account.as_deref(),
        file_properties.account,
    );
    // What:
    // `resolve_property` applies the same order to the compute region from `CLOUDSDK_COMPUTE_REGION`.
    // Why:
    // The region property follows the same precedence as the account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const region: string | undefined = resolveProperty(
    //   environment.cloudsdkComputeRegion,
    //   fileProperties.region,
    // );
    // ```
    let region: Option<String> = resolve_property(
        environment.cloudsdk_compute_region.as_deref(),
        file_properties.region,
    );
    // What:
    // The struct literal builds `GoogleCloudAccountAndRegion` from the two owned options.
    // Why:
    // The caller receives both resolved values in one record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { account, region };
    // ```
    return GoogleCloudAccountAndRegion {
        account,
        region,
    };
}

/// What:
/// Overlays a later properties file's set values onto an earlier file's values.
/// `GoogleCloudProperties` is the record being merged;
/// its sibling `Result<GoogleCloudProperties, Error>` would invent a failure,
/// and plain `(Option<String>, Option<String>)` would lose the named fields.
/// Why:
/// `gcloud` loads the installation file then the active file,
/// so an active value replaces an installation value only when the active file sets that key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeProperties(earlier: GoogleCloudProperties, later: GoogleCloudProperties): GoogleCloudProperties {
///   return {
///     account: later.account !== undefined ? later.account : earlier.account,
///     region: later.region !== undefined ? later.region : earlier.region,
///   };
/// }
/// ```
fn merge_properties(
    earlier: GoogleCloudProperties,
    later: GoogleCloudProperties,
) -> GoogleCloudProperties {
    // What:
    // `mut merged = earlier` takes ownership of the earlier record so its fields can be replaced.
    // Why:
    // The merged record keeps both the installation and active values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let merged = { ...earlier };
    // ```
    let mut merged: GoogleCloudProperties = earlier;
    // What:
    // `if let Some(account) = later.account` moves a set account out of the later record.
    // `Some(account)` puts it into the merged record as present.
    // Why:
    // A key the later file does not set must leave the earlier value alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (later.account !== undefined) merged.account = later.account;
    // ```
    if let Some(account) = later.account {
        merged.account = Some(account);
    }
    // What:
    // The same replacement for the region field.
    // Why:
    // The region overlays independently of the account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (later.region !== undefined) merged.region = later.region;
    // ```
    if let Some(region) = later.region {
        merged.region = Some(region);
    }
    return merged;
}

/// What:
/// Resolves one property from its environment value and its file value.
/// `Option<String>` is the result;
/// its siblings are `Result<String, Error>` for a failure with a reason
/// and a plain `String` when a value always exists;
/// the inner `String` owns the value,
/// unlike a borrowed `&str`.
/// Why:
/// `gcloud` checks the environment variable first,
/// and a variable that is present but empty hides the file value instead of falling through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveProperty(environmentValue: string | undefined, fileValue: string | undefined): string | undefined {
///   if (environmentValue !== undefined) return environmentValue === '' ? undefined : environmentValue;
///   if (fileValue !== undefined) return fileValue === '' ? undefined : fileValue;
///   return undefined;
/// }
/// ```
fn resolve_property(
    environment_value: Option<&str>,
    file_value: Option<String>,
) -> Option<String> {
    // What:
    // `if let Some(value_from_environment) = ...` tests a present variable while borrowing its text.
    // `Some(value_from_environment.to_string())` copies that borrowed text into the owned result.
    // `None` means an empty setting hides the value and is reported as no value.
    // Why:
    // A set environment variable wins even when empty;
    // an empty value is how `gcloud config get-value` reports `(unset)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (environmentValue !== undefined) {
    //   return environmentValue === '' ? undefined : environmentValue;
    // }
    // ```
    if let Some(value_from_environment) = environment_value {
        if value_from_environment.is_empty() {
            return None;
        }
        return Some(value_from_environment.to_string());
    }
    // What:
    // `if let Some(value_from_file) = file_value` moves a set file value out of the option.
    // The empty check turns an empty file property into `None`;
    // `Some(value_from_file)` returns the owned nonempty value.
    // Why:
    // A file value applies only when the environment variable is absent,
    // and an empty file value also means unset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fileValue !== undefined) {
    //   return fileValue === '' ? undefined : fileValue;
    // }
    // ```
    if let Some(value_from_file) = file_value {
        if value_from_file.is_empty() {
            return None;
        }
        return Some(value_from_file);
    }
    return None;
}
