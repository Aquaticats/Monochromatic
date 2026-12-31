#![cfg(unix)]

//! What:
//! Checks property resolution:
//! the account and region environment variables before the files,
//! the installation-wide `properties` file before the active configuration's file,
//! and the parser's section and key rules.
//! Why:
//! The record names each of these sources and where Starship read a different value.

use monochromatic_empty_home as _;

mod google_cloud_fixtures;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path that belongs to someone else;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Helpers take fixture folders and return the SDK root they made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the account and region record.
/// What:
/// `GoogleCloudAccountAndRegion` holds the resolved account and region.
/// Why:
/// Tests compare both optional values with what each case expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GoogleCloudAccountAndRegion } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/account_and_region.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::account_and_region::GoogleCloudAccountAndRegion;

/// Import the environment snapshot type.
/// What:
/// `GoogleCloudEnvironment` holds the variables and platform the resolver reads.
/// Why:
/// Every case builds its own snapshot without touching process variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GoogleCloudEnvironment } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/environment.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::environment::GoogleCloudEnvironment;

/// Import the properties record and parser.
/// What:
/// `GoogleCloudProperties` holds the two optional values;
/// `parse_properties` reads one file's text into that record.
/// Why:
/// The parser's branches are checked directly beside the end-to-end property cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GoogleCloudProperties, parseProperties } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/properties_file.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::properties_file::{
    GoogleCloudProperties,
    parse_properties,
};

/// Import the process starter for the one test that checks the process-environment entry point.
/// What:
/// `Command` describes a child program,
/// its arguments and its variables,
/// and then starts it without a shell.
/// Why:
/// The process-reading wrapper can only be given a disposable environment by starting a child test process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the process-environment entry point under test.
/// What:
/// `read_google_cloud_account_and_region` takes no arguments and reads this process's environment and files.
/// Why:
/// The child test exercises the actual entry point with a disposable environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGoogleCloudAccountAndRegion } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/resolving_account_and_region.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::resolving_account_and_region::read_google_cloud_account_and_region;

/// What:
/// The variable that tells the child process it is the fixture arm of its test.
/// Why:
/// The same test function runs normally with the variable absent and only asserts in the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_MARKER = 'ASYNC_PROMPT_GOOGLE_CLOUD_CHILD_FIXTURE';
/// ```
const CHILD_MARKER: &str = "ASYNC_PROMPT_GOOGLE_CLOUD_CHILD_FIXTURE";

/// What:
/// The child fixture's account,
/// made up under `example.com`.
/// Why:
/// The child process must compare the entry point's answer without printing an address from outside the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_ACCOUNT = 'child@example.com';
/// ```
const CHILD_ACCOUNT: &str = "child@example.com";

/// What:
/// The child fixture's region.
/// Why:
/// The child checks both resolved values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_REGION = 'child-region';
/// ```
const CHILD_REGION: &str = "child-region";

/// What:
/// Builds an environment that reads one fixture configuration folder.
/// `GoogleCloudEnvironment` owns the snapshot.
/// Why:
/// Each test needs its configuration folder in `CLOUDSDK_CONFIG`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function environmentFor(folder: string): GoogleCloudEnvironment {
///   const environment = unixEnvironment();
///   environment.cloudsdkConfig = folder;
///   return environment;
/// }
/// ```
fn environment_for(folder: &Path) -> GoogleCloudEnvironment {
    // What:
    // `google_cloud_fixtures::unix_environment()` starts empty and `use_configuration_folder` sets `CLOUDSDK_CONFIG`.
    // Why:
    // The fixture folder replaces the real configuration folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = unixEnvironment();
    // environment.cloudsdkConfig = folder;
    // ```
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    google_cloud_fixtures::use_configuration_folder(&mut environment, folder);
    return environment;
}

/// What:
/// Writes `active_config` in a fixture folder.
/// Why:
/// Most property cases select `default` or another named file through this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeActiveConfig(folder: string, name: string): void {
///   writeFile(join(folder, 'active_config'), name);
/// }
/// ```
fn write_active_config(
    folder: &Path,
    name: &str,
) {
    // What:
    // `.join("active_config")` builds the path and `write_file` writes the name text.
    // Why:
    // The active configuration name comes from this file when the variable is unset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(folder, 'active_config'), name);
    // ```
    let active_config_path: PathBuf = folder.join("active_config");
    google_cloud_fixtures::write_file(&active_config_path, name);
}

/// What:
/// Makes a stand-in SDK root holding an installation-wide `properties` file and a `gcloud` program.
/// `PathBuf` owns the returned SDK root path;
/// its sibling `&Path` would borrow the local folder.
/// Why:
/// Tests need the installation file found through `PATH` the way `gcloud` loads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeSdkRoot(folder: string, properties: string): string {
///   const root = join(folder, 'sdk');
///   writeFile(join(root, '.install', 'placeholder'), '');
///   writeFile(join(root, 'properties'), properties);
///   writeStandInGcloudProgram(join(root, 'bin', 'gcloud'));
///   return root;
/// }
/// ```
fn write_sdk_root(
    folder: &Path,
    properties: &str,
) -> PathBuf {
    // What:
    // `folder.join("sdk")` is the made-up installation root.
    // Why:
    // All installation files sit under one folder inside the disposable fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(folder, 'sdk');
    // ```
    let root: PathBuf = folder.join("sdk");
    // What:
    // A placeholder file under `.install` creates that marker folder.
    // Why:
    // The SDK root finder walks upward looking for a directory named `.install`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(root, '.install', 'placeholder'), '');
    // ```
    google_cloud_fixtures::write_file(&root.join(".install").join("placeholder"), "");
    // What:
    // The installation-wide `properties` file is written at the root.
    // Why:
    // `gcloud` reads `<SDK root>/properties` before the active configuration file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(root, 'properties'), properties);
    // ```
    google_cloud_fixtures::write_file(&root.join("properties"), properties);
    // What:
    // A stand-in executable `gcloud` is placed in the root's `bin` folder.
    // Why:
    // The finder reaches the root through an executable `gcloud` on `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeStandInGcloudProgram(join(root, 'bin', 'gcloud'));
    // ```
    google_cloud_fixtures::write_stand_in_gcloud_program(&root.join("bin").join("gcloud"));
    return root;
}

/// What:
/// The record's base case:
/// the active configuration file holds an account and a region.
/// Why:
/// The fixture run showed `gcloud` reported both values from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a configuration file gives the account and region', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'default', configurationText('file@example.com', 'file-region'));
///   writeActiveConfig(folder.path(), 'default');
///   expect(resolve(environmentFor(folder.path()))).toEqual({ account: 'file@example.com', region: 'file-region' });
/// });
/// ```
#[test]
fn configuration_file_gives_the_account_and_region() {
    // What:
    // `config_default` holds the made-up account and region and `active_config` names `default`.
    // Why:
    // It is the ordinary configuration read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('configuration_file_values');
    // ```
    let folder = google_cloud_fixtures::scratch("configuration_file_values");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text("file@example.com", "file-region"),
    );
    write_active_config(folder.path(), "default");
    let environment: GoogleCloudEnvironment = environment_for(folder.path());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some("file@example.com"));
    assert_eq!(result.region.as_deref(), Some("file-region"));
}

/// What:
/// `CLOUDSDK_CORE_ACCOUNT` overrides the file's account.
/// Why:
/// The record names this difference:
/// Starship ignored that variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the account environment variable wins over the file', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'default', configurationText('file@example.com', 'file-region'));
///   writeActiveConfig(folder.path(), 'default');
///   const environment = environmentFor(folder.path());
///   environment.cloudsdkCoreAccount = 'env@example.com';
///   expect(resolve(environment).account).toBe('env@example.com');
/// });
/// ```
#[test]
fn account_environment_variable_wins_over_the_file() {
    // What:
    // The fixture file holds one account and the snapshot holds another.
    // Why:
    // `gcloud` checks the environment variable before the properties files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('account_environment_wins');
    // ```
    let folder = google_cloud_fixtures::scratch("account_environment_wins");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text("file@example.com", "file-region"),
    );
    write_active_config(folder.path(), "default");
    let mut environment: GoogleCloudEnvironment = environment_for(folder.path());
    environment.cloudsdk_core_account = Some(String::from("env@example.com"));
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some("env@example.com"));
    assert_eq!(result.region.as_deref(), Some("file-region"));
}

/// What:
/// An empty `CLOUDSDK_CORE_ACCOUNT` hides the file's account.
/// Why:
/// The record names this difference:
/// gcloud reported `(unset)` while Starship showed the file account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an empty account variable hides the file account', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'default', configurationText('file@example.com', 'file-region'));
///   writeActiveConfig(folder.path(), 'default');
///   const environment = environmentFor(folder.path());
///   environment.cloudsdkCoreAccount = '';
///   expect(resolve(environment).account).toBeUndefined();
/// });
/// ```
#[test]
fn empty_account_environment_variable_hides_the_file_account() {
    // What:
    // The snapshot holds a present empty account variable beside a file account.
    // Why:
    // Presence is different from absence: the variable wins and its empty value means unset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('empty_account_environment_hides');
    // ```
    let folder = google_cloud_fixtures::scratch("empty_account_environment_hides");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text("file@example.com", "file-region"),
    );
    write_active_config(folder.path(), "default");
    let mut environment: GoogleCloudEnvironment = environment_for(folder.path());
    environment.cloudsdk_core_account = Some(String::new());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account, None);
    assert_eq!(result.region.as_deref(), Some("file-region"));
}

/// What:
/// Without a file account,
/// `CLOUDSDK_CORE_ACCOUNT` provides the account.
/// Why:
/// The record's difference list says gcloud reports the environment account when the file has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the environment supplies an account the file lacks', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'default', '[compute]\nregion = file-region\n');
///   writeActiveConfig(folder.path(), 'default');
///   const environment = environmentFor(folder.path());
///   environment.cloudsdkCoreAccount = 'env@example.com';
///   expect(resolve(environment).account).toBe('env@example.com');
/// });
/// ```
#[test]
fn account_environment_variable_supplies_a_missing_file_account() {
    // What:
    // The configuration file sets only the region; the snapshot sets only the account variable.
    // Why:
    // The environment account is used even when the file has no account key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('environment_account_without_file_account');
    // ```
    let folder = google_cloud_fixtures::scratch("environment_account_without_file_account");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        "[compute]\nregion = file-region\n",
    );
    write_active_config(folder.path(), "default");
    let mut environment: GoogleCloudEnvironment = environment_for(folder.path());
    environment.cloudsdk_core_account = Some(String::from("env@example.com"));
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some("env@example.com"));
    assert_eq!(result.region.as_deref(), Some("file-region"));
}

/// What:
/// `CLOUDSDK_COMPUTE_REGION` wins over the file's region,
/// and an empty value hides it.
/// Why:
/// The region property follows the same environment-first order as the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the region variable wins over or hides the file region', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'default', configurationText('file@example.com', 'file-region'));
///   writeActiveConfig(folder.path(), 'default');
///   const preferred = environmentFor(folder.path());
///   preferred.cloudsdkComputeRegion = 'env-region';
///   expect(resolve(preferred).region).toBe('env-region');
///   const hidden = environmentFor(folder.path());
///   hidden.cloudsdkComputeRegion = '';
///   expect(resolve(hidden).region).toBeUndefined();
/// });
/// ```
#[test]
fn region_environment_variable_overrides_or_hides_the_file_region() {
    // What:
    // Two snapshots use the same fixture: one sets a nonempty region variable and one an empty one.
    // Why:
    // Both the override and the hiding branches of property resolution run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('region_environment_variable');
    // ```
    let folder = google_cloud_fixtures::scratch("region_environment_variable");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text("file@example.com", "file-region"),
    );
    write_active_config(folder.path(), "default");
    let mut overridden: GoogleCloudEnvironment = environment_for(folder.path());
    overridden.cloudsdk_compute_region = Some(String::from("env-region"));
    let overridden_result: GoogleCloudAccountAndRegion =
        google_cloud_fixtures::resolve(&overridden);
    assert_eq!(overridden_result.region.as_deref(), Some("env-region"));
    let mut hidden: GoogleCloudEnvironment = environment_for(folder.path());
    hidden.cloudsdk_compute_region = Some(String::new());
    let hidden_result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&hidden);
    assert_eq!(hidden_result.region, None);
    assert_eq!(hidden_result.account.as_deref(), Some("file@example.com"));
}

/// What:
/// A configuration with only one property reports only that value.
/// Why:
/// The design says the segment shows only the account or region that is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only the set property is reported', () => {
///   const accountOnly = scratch('...');
///   writeConfiguration(accountOnly.path(), 'default', '[core]\naccount = only@example.com\n');
///   writeActiveConfig(accountOnly.path(), 'default');
///   expect(resolve(environmentFor(accountOnly.path())).region).toBeUndefined();
///   const regionOnly = scratch('...');
///   writeConfiguration(regionOnly.path(), 'default', '[compute]\nregion = only-region\n');
///   writeActiveConfig(regionOnly.path(), 'default');
///   expect(resolve(environmentFor(regionOnly.path())).account).toBeUndefined();
/// });
/// ```
#[test]
fn only_the_set_property_is_reported() {
    // What:
    // One fixture file holds only the account and a second holds only the region.
    // Why:
    // Each optional field must stay absent when its key is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const accountOnly = scratch('account_only_configuration');
    // const regionOnly = scratch('region_only_configuration');
    // ```
    let account_folder = google_cloud_fixtures::scratch("account_only_configuration");
    google_cloud_fixtures::write_configuration(
        account_folder.path(),
        "default",
        "[core]\naccount = only@example.com\n",
    );
    write_active_config(account_folder.path(), "default");
    let account_environment: GoogleCloudEnvironment = environment_for(account_folder.path());
    let account_result: GoogleCloudAccountAndRegion =
        google_cloud_fixtures::resolve(&account_environment);
    assert_eq!(account_result.account.as_deref(), Some("only@example.com"));
    assert_eq!(account_result.region, None);
    let region_folder = google_cloud_fixtures::scratch("region_only_configuration");
    google_cloud_fixtures::write_configuration(
        region_folder.path(),
        "default",
        "[compute]\nregion = only-region\n",
    );
    write_active_config(region_folder.path(), "default");
    let region_environment: GoogleCloudEnvironment = environment_for(region_folder.path());
    let region_result: GoogleCloudAccountAndRegion =
        google_cloud_fixtures::resolve(&region_environment);
    assert_eq!(region_result.account, None);
    assert_eq!(region_result.region.as_deref(), Some("only-region"));
}

/// What:
/// An empty property in the active configuration file hides a value from the installation file.
/// Why:
/// A later properties file overwrites an earlier section and key even when its value is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an empty active value hides the installation value', () => {
///   const folder = scratch('...');
///   const sdk = writeSdkRoot(folder.path(), configurationText('installed@example.com', 'installed-region'));
///   writeActiveConfig(folder.path(), 'default');
///   writeConfiguration(folder.path(), 'default', '[core]\naccount =\n');
///   const environment = environmentFor(folder.path());
///   environment.searchPath = join(sdk, 'bin');
///   expect(resolve(environment).account).toBeUndefined();
///   expect(resolve(environment).region).toBe('installed-region');
/// });
/// ```
#[test]
fn empty_active_value_hides_the_installation_value() {
    // What:
    // The fixture's SDK properties set both values; `config_default` sets an empty account and no region.
    // Why:
    // The empty later account hides the earlier account, while the missing region leaves the earlier region.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('empty_active_hides_installation');
    // ```
    let folder = google_cloud_fixtures::scratch("empty_active_hides_installation");
    let sdk_root: PathBuf = write_sdk_root(
        folder.path(),
        "[core]\naccount = installed@example.com\n[compute]\nregion = installed-region\n",
    );
    write_active_config(folder.path(), "default");
    google_cloud_fixtures::write_configuration(folder.path(), "default", "[core]\naccount =\n");
    let mut environment: GoogleCloudEnvironment = environment_for(folder.path());
    environment.search_path = Some(google_cloud_fixtures::path_text(&sdk_root.join("bin")));
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account, None);
    assert_eq!(result.region.as_deref(), Some("installed-region"));
}

/// What:
/// The installation-wide `properties` file is read when the active configuration has no value.
/// Why:
/// The record names this difference:
/// `gcloud` loads `$SDK_ROOT/properties` before the active file and Starship did not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('installation properties supply values the configuration lacks', () => {
///   const folder = scratch('...');
///   const sdk = writeSdkRoot(folder.path(), configurationText('installed@example.com', 'installed-region'));
///   const environment = environmentFor(folder.path());
///   environment.searchPath = join(sdk, 'bin');
///   expect(resolve(environment)).toEqual({ account: 'installed@example.com', region: 'installed-region' });
/// });
/// ```
#[test]
fn installation_properties_supply_values_the_configuration_lacks() {
    // What:
    // The fixture has an SDK root with an installation `properties` file and no active configuration file.
    // Why:
    // Both values must come from the installation file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('installation_properties_only');
    // ```
    let folder = google_cloud_fixtures::scratch("installation_properties_only");
    let sdk_root: PathBuf = write_sdk_root(
        folder.path(),
        &google_cloud_fixtures::configuration_text("installed@example.com", "installed-region"),
    );
    let mut environment: GoogleCloudEnvironment = environment_for(folder.path());
    environment.search_path = Some(google_cloud_fixtures::path_text(&sdk_root.join("bin")));
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some("installed@example.com"));
    assert_eq!(result.region.as_deref(), Some("installed-region"));
}

/// What:
/// The active configuration's file overrides the installation file key by key.
/// Why:
/// The record names this difference:
/// `gcloud` reports the installation value only when the active file does not override it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('active configuration overrides installation properties key by key', () => {
///   const folder = scratch('...');
///   const sdk = writeSdkRoot(folder.path(), configurationText('installed@example.com', 'installed-region'));
///   writeActiveConfig(folder.path(), 'default');
///   writeConfiguration(folder.path(), 'default', '[core]\naccount = active@example.com\n');
///   const environment = environmentFor(folder.path());
///   environment.searchPath = join(sdk, 'bin');
///   expect(resolve(environment)).toEqual({ account: 'active@example.com', region: 'installed-region' });
/// });
/// ```
#[test]
fn active_configuration_overrides_installation_properties_key_by_key() {
    // What:
    // Both files are present: installation sets both values and the active file sets only its account.
    // Why:
    // The active account wins and the installation region remains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('active_overrides_installation');
    // ```
    let folder = google_cloud_fixtures::scratch("active_overrides_installation");
    let sdk_root: PathBuf = write_sdk_root(
        folder.path(),
        &google_cloud_fixtures::configuration_text("installed@example.com", "installed-region"),
    );
    write_active_config(folder.path(), "default");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        "[core]\naccount = active@example.com\n",
    );
    let mut environment: GoogleCloudEnvironment = environment_for(folder.path());
    environment.search_path = Some(google_cloud_fixtures::path_text(&sdk_root.join("bin")));
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some("active@example.com"));
    assert_eq!(result.region.as_deref(), Some("installed-region"));
}

/// What:
/// The properties parser handles comments,
/// blank lines,
/// both delimiters,
/// lowercased keys,
/// unknown parts and empty values.
/// Why:
/// The parser's branches must each be exercised,
/// including a malformed header line and a key before any section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the properties parser follows plain configparser lines', () => {
///   const text = '# comment\n; other comment\n\nkey_before_section = ignored\n[broken\n[other]\naccount = ignored@example.com\n[core]\nProject = ignored\nAccount : parsed@example.com\n[compute]\nregion=parsed-region\nempty =\n';
///   expect(parseProperties(text)).toEqual({ account: 'parsed@example.com', region: 'parsed-region' });
///   expect(parseProperties('[core]\naccount =\n').account).toBe('');
/// });
/// ```
#[test]
fn properties_parser_follows_plain_configparser_lines() {
    // What:
    // The text includes every parser path: comments, blank line, key before a section,
    // a broken section header, an unknown section, an unknown key, a colon delimiter,
    // a key with uppercase letters, an equals delimiter and an empty value.
    // Why:
    // Checking the parser directly proves each line rule without extra fixture files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseProperties(text);
    // ```
    let text: &str = "# comment\n; other comment\n\nkey_before_section = ignored\n[broken\n[other]\naccount = ignored@example.com\n[core]\nProject = ignored\nAccount : parsed@example.com\n[compute]\nzone = ignored\nregion=parsed-region\nempty =\n";
    let parsed: GoogleCloudProperties = parse_properties(text);
    assert_eq!(parsed.account.as_deref(), Some("parsed@example.com"));
    assert_eq!(parsed.region.as_deref(), Some("parsed-region"));
    // What:
    // A second text sets only an empty account value.
    // Why:
    // An empty value must stay present as `Some("")` at parse time so it can hide an earlier file's value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parseProperties('[core]\naccount =\n').account).toBe('');
    // ```
    let empty_account: GoogleCloudProperties = parse_properties("[core]\naccount =\n");
    assert_eq!(empty_account.account.as_deref(), Some(""));
    assert_eq!(empty_account.region, None);
}

/// What:
/// Without a configuration folder,
/// the resolver reports no account and no region.
/// Why:
/// A non-Windows snapshot with no `CLOUDSDK_CONFIG` and no `HOME` has no folder to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no configuration folder shows nothing', () => {
///   expect(resolve(unixEnvironment())).toEqual({ account: undefined, region: undefined });
/// });
/// ```
#[test]
fn no_configuration_folder_shows_nothing() {
    // What:
    // `google_cloud_fixtures::unix_environment()` has no variables, so the folder resolver returns `None`.
    // Why:
    // It covers the early return in the main resolver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = unixEnvironment();
    // ```
    let environment: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account, None);
    assert_eq!(result.region, None);
}

/// What:
/// Runs the child test process against one fixture folder and returns its finished result.
/// `std::process::Output` holds the exit status and captured streams;
/// its siblings are the status alone or a live child handle,
/// and this test waits for both streams.
/// Why:
/// Both the passing arm and the positive control build the same child command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runChildTest(folder: string): SpawnSyncReturns<Buffer> {
///   return spawnSync(process.execPath, [__filename, '--exact', 'child_process_environment_case'], {
///     env: { ASYNC_PROMPT_GOOGLE_CLOUD_CHILD_FIXTURE: '1', CLOUDSDK_CONFIG: folder },
///   });
/// }
/// ```
fn run_child_test(folder: &Path) -> std::process::Output {
    // What:
    // `std::env::current_exe()` returns the path of this test binary.
    // `Command::new(...)` describes a child process started from that binary.
    // Why:
    // The child runs the same test file's child function with its own environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawnCommand(currentExe);
    // ```
    let test_binary = std::env::current_exe().expect("find test binary");
    let mut command: Command = Command::new(test_binary);
    command
        .arg("--exact")
        .arg("child_process_environment_case")
        .arg("--nocapture")
        .env_clear()
        .env(CHILD_MARKER, "1")
        .env("CLOUDSDK_CONFIG", folder);
    // What:
    // `.output()` runs the child to completion and captures its streams.
    // Why:
    // The parent checks the child's exit status without printing any fixture address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = child.output();
    // ```
    return command.output().expect("run child test");
}

/// What:
/// Starts the child test with a disposable environment pointing at a fixture folder.
/// Why:
/// This checks `read_google_cloud_account_and_region` and the process-environment reader end to end
/// without changing this test process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the process entry point reads the disposable environment', () => {
///   const child = spawnSync(process.execPath, [__filename, '--exact', 'child_process_environment_case']);
///   expect(child.status).toBe(0);
/// });
/// ```
#[test]
fn process_environment_entry_point_reads_the_disposable_environment() {
    // What:
    // The fixture folder holds a configuration file and `active_config`.
    // Why:
    // The child reads only this folder through `CLOUDSDK_CONFIG`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('process_environment_entry_point');
    // ```
    let folder = google_cloud_fixtures::scratch("process_environment_entry_point");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text(CHILD_ACCOUNT, CHILD_REGION),
    );
    write_active_config(folder.path(), "default");
    // What:
    // The first child run reads the matching fixture and must succeed.
    // Why:
    // It checks the process-environment entry point returns the fixture values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(runChildTest(folder.path()).status).toBe(0);
    // ```
    let matching_output: std::process::Output = run_child_test(folder.path());
    assert!(matching_output.status.success(), "child test must pass");
    // What:
    // The second child run reads a different fixture and must fail.
    // Why:
    // It is the positive control proving the child test actually ran and can report a mismatch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeConfiguration(folder.path(), 'default', configurationText('other@example.com', 'other-region'));
    // expect(runChildTest(folder.path()).status).not.toBe(0);
    // ```
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text("other@example.com", "other-region"),
    );
    let mismatching_output: std::process::Output = run_child_test(folder.path());
    assert!(
        !mismatching_output.status.success(),
        "child test must fail on another fixture"
    );
}

/// What:
/// The child arm that reads the process environment and checks the fixture's values.
/// Why:
/// It only asserts when the parent set the marker,
/// and runs harmlessly as a no-op otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('child process environment case', () => {
///   if (process.env.ASYNC_PROMPT_GOOGLE_CLOUD_CHILD_FIXTURE === undefined) return;
///   expect(readGoogleCloudAccountAndRegion()).toEqual({ account: 'child@example.com', region: 'child-region' });
/// });
/// ```
#[test]
fn child_process_environment_case() {
    // What:
    // `std::env::var(CHILD_MARKER).is_err()` is true in the ordinary test run, where the test returns early.
    // Why:
    // Only the child launched by the parent test carries the marker and checks the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.ASYNC_PROMPT_GOOGLE_CLOUD_CHILD_FIXTURE === undefined) return;
    // ```
    if std::env::var(CHILD_MARKER).is_err() {
        return;
    }
    let result: GoogleCloudAccountAndRegion = read_google_cloud_account_and_region();
    assert!(result.account.as_deref() == Some(CHILD_ACCOUNT));
    assert!(result.region.as_deref() == Some(CHILD_REGION));
}
