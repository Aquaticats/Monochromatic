#![cfg(unix)]

//! What:
//! Checks how the active `gcloud` configuration is chosen:
//! `CLOUDSDK_ACTIVE_CONFIG_NAME`,
//! `active_config`,
//! the default configuration and a legacy `properties` migration.
//! Why:
//! The record lists each case where Starship differed from `gcloud`,
//! from an empty variable to a trailing newline,
//! an invalid name,
//! `NONE` and a legacy file.

use monochromatic_empty_home as _;

mod google_cloud_fixtures;

/// Import the owned path type.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Its sibling `Path` borrows a path without owning it.
/// Why:
/// Tests build fixture file paths under each disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the account and region record.
/// What:
/// `GoogleCloudAccountAndRegion` holds the two optional texts assertions check.
/// Why:
/// Each case checks both properties together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GoogleCloudAccountAndRegion } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/account_and_region.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::account_and_region::GoogleCloudAccountAndRegion;

/// Import the active-configuration name validator.
/// What:
/// `is_valid_configuration_name` says whether a name fits gcloud's pattern,
/// allowing `NONE` and one trailing newline.
/// Why:
/// Its edge cases are checked directly beside the end-to-end cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isValidConfigurationName } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/active_configuration.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::active_configuration::is_valid_configuration_name;

/// Import the environment snapshot type.
/// What:
/// `GoogleCloudEnvironment` holds the variables the resolver reads.
/// Why:
/// Each fixture builds its own snapshot without changing process variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GoogleCloudEnvironment } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/environment.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::environment::GoogleCloudEnvironment;

/// What:
/// The header `gcloud` writes into a legacy `properties` file after migrating it,
/// copied from the installed Cloud SDK's `named_configs.py:649-653`.
/// Why:
/// A legacy file starting with this header is ignored by the migration rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEGACY_DEPRECATION_PREFIX =
///   '# This properties file has been superseded by named configurations.\n# Editing it will have no effect.\n\n';
/// ```
const LEGACY_DEPRECATION_PREFIX: &str = "# This properties file has been superseded by named configurations.\n# Editing it will have no effect.\n\n";

/// What:
/// The legacy fixture root's account,
/// made up under `example.com`.
/// Why:
/// The fixture address stays inside the reserved example domain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEGACY_ACCOUNT = 'legacy@example.com';
/// ```
const LEGACY_ACCOUNT: &str = "legacy@example.com";

/// What:
/// The legacy fixture root's region.
/// Why:
/// A legacy file needs both properties to show migration read both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEGACY_REGION = 'legacy-region';
/// ```
const LEGACY_REGION: &str = "legacy-region";

/// What:
/// The default configuration's account,
/// made up under `example.com`.
/// Why:
/// It stands for the configuration `gcloud` falls back to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_ACCOUNT = 'default@example.com';
/// ```
const DEFAULT_ACCOUNT: &str = "default@example.com";

/// What:
/// The default configuration's region.
/// Why:
/// It pairs with the default account in a fixture file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_REGION = 'default-region';
/// ```
const DEFAULT_REGION: &str = "default-region";

/// What:
/// Builds an environment that reads one fixture configuration folder.
/// `GoogleCloudEnvironment` owns the snapshot;
/// its configuration folder points at the fixture.
/// Why:
/// Every end-to-end case here changes only the folder's files and one variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function environmentFor(folder: string): GoogleCloudEnvironment {
///   const environment = unixEnvironment();
///   environment.cloudsdkConfig = folder;
///   return environment;
/// }
/// ```
fn environment_for(folder: &std::path::Path) -> GoogleCloudEnvironment {
    // What:
    // `google_cloud_fixtures::unix_environment()` makes the snapshot and `use_configuration_folder` sets `CLOUDSDK_CONFIG`.
    // Why:
    // The fixture folder replaces the real home configuration.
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
/// Most cases select a configuration through this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeActiveConfig(folder: string, contents: string): void {
///   writeFile(join(folder, 'active_config'), contents);
/// }
/// ```
fn write_active_config(
    folder: &std::path::Path,
    contents: &str,
) {
    // What:
    // `.join("active_config")` builds the file path and `write_file` writes the exact contents.
    // Why:
    // The resolver reads the whole file as the configuration name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(folder, 'active_config'), contents);
    // ```
    let active_config_path: PathBuf = folder.join("active_config");
    google_cloud_fixtures::write_file(&active_config_path, contents);
}

/// What:
/// The record's fixture where `CLOUDSDK_ACTIVE_CONFIG_NAME=other` selects the second configuration.
/// Why:
/// Both `gcloud` and Starship agreed here,
/// and the prompt must read the named configuration's values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the environment names the active configuration', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'default', configurationText('file@example.com', 'file-region'));
///   writeConfiguration(folder.path(), 'other', configurationText('other@example.com', 'other-region'));
///   writeActiveConfig(folder.path(), 'default');
///   const environment = environmentFor(folder.path());
///   environment.cloudsdkActiveConfigName = 'other';
///   expect(resolve(environment)).toEqual({ account: 'other@example.com', region: 'other-region' });
/// });
/// ```
#[test]
fn the_environment_names_the_active_configuration() {
    // What:
    // `google_cloud_fixtures::scratch(...)` makes a disposable folder, then the two configuration files and `active_config` are written.
    // Why:
    // The chosen name must override the file's `default`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('environment_names_active_configuration');
    // ```
    let folder = google_cloud_fixtures::scratch("environment_names_active_configuration");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text("file@example.com", "file-region"),
    );
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "other",
        &google_cloud_fixtures::configuration_text("other@example.com", "other-region"),
    );
    write_active_config(folder.path(), "default");
    let mut environment: GoogleCloudEnvironment = environment_for(folder.path());
    environment.cloudsdk_active_config_name = Some(String::from("other"));
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some("other@example.com"));
    assert_eq!(result.region.as_deref(), Some("other-region"));
}

/// What:
/// An empty `CLOUDSDK_ACTIVE_CONFIG_NAME` falls back to `active_config`.
/// Why:
/// The record names this difference:
/// `gcloud` treats the empty value as absent,
/// while Starship looked for `config_`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('empty active configuration variable falls back to the file', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'other', configurationText('other@example.com', 'other-region'));
///   writeActiveConfig(folder.path(), 'other');
///   const environment = environmentFor(folder.path());
///   environment.cloudsdkActiveConfigName = '';
///   expect(resolve(environment).account).toBe('other@example.com');
/// });
/// ```
#[test]
fn empty_active_configuration_variable_falls_back_to_the_file() {
    // What:
    // The fixture names `other` in `active_config` and sets the variable to an empty text.
    // Why:
    // The empty text must not select a configuration by itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('empty_active_configuration_variable');
    // ```
    let folder = google_cloud_fixtures::scratch("empty_active_configuration_variable");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "other",
        &google_cloud_fixtures::configuration_text("other@example.com", "other-region"),
    );
    write_active_config(folder.path(), "other");
    let mut environment: GoogleCloudEnvironment = environment_for(folder.path());
    environment.cloudsdk_active_config_name = Some(String::new());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some("other@example.com"));
    assert_eq!(result.region.as_deref(), Some("other-region"));
}

/// What:
/// A valid `active_config` name with a trailing newline keeps the newline in the file name.
/// Why:
/// The record names this difference:
/// `gcloud` reads the whole file,
/// so `other\n` does not read `config_other`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('trailing newline stays in the configuration name', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'other', configurationText('newline@example.com', 'newline-region'));
///   writeActiveConfig(folder.path(), 'other\n');
///   expect(resolve(environmentFor(folder.path()))).toEqual({ account: undefined, region: undefined });
/// });
/// ```
#[test]
fn trailing_newline_stays_in_the_configuration_name() {
    // What:
    // The fixture writes `config_other` and an `active_config` holding `other` plus a newline.
    // Why:
    // `gcloud` looks for `config_other\n`, which does not exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('trailing_newline_configuration_name');
    // ```
    let folder = google_cloud_fixtures::scratch("trailing_newline_configuration_name");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "other",
        &google_cloud_fixtures::configuration_text("newline@example.com", "newline-region"),
    );
    write_active_config(folder.path(), "other\n");
    let environment: GoogleCloudEnvironment = environment_for(folder.path());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account, None);
    assert_eq!(result.region, None);
}

/// What:
/// `NONE` in `active_config` or the environment has no configuration properties file.
/// Why:
/// The record names `NONE` as the reserved configuration that agrees with gcloud on absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('NONE has no configuration properties', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'NONE', configurationText('none@example.com', 'none-region'));
///   writeActiveConfig(folder.path(), 'NONE');
///   expect(resolve(environmentFor(folder.path())).account).toBeUndefined();
///   const environment = environmentFor(folder.path());
///   environment.cloudsdkActiveConfigName = 'NONE';
///   expect(resolve(environment).region).toBeUndefined();
/// });
/// ```
#[test]
fn none_configuration_has_no_properties_file() {
    // What:
    // A stray `config_NONE` file is written to show the reserved name ignores it;
    // both the file and the environment name are tested.
    // Why:
    // `gcloud`'s `_FileForConfig` returns no path for `NONE`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('none_configuration');
    // ```
    let folder = google_cloud_fixtures::scratch("none_configuration");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "NONE",
        &google_cloud_fixtures::configuration_text("none@example.com", "none-region"),
    );
    write_active_config(folder.path(), "NONE");
    let from_file: GoogleCloudEnvironment = environment_for(folder.path());
    let from_file_result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&from_file);
    assert_eq!(from_file_result.account, None);
    assert_eq!(from_file_result.region, None);
    let mut from_environment: GoogleCloudEnvironment = environment_for(folder.path());
    from_environment.cloudsdk_active_config_name = Some(String::from("NONE"));
    let from_environment_result: GoogleCloudAccountAndRegion =
        google_cloud_fixtures::resolve(&from_environment);
    assert_eq!(from_environment_result.account, None);
    assert_eq!(from_environment_result.region, None);
}

/// What:
/// An invalid name in `active_config` is not used to read a configuration file.
/// Why:
/// The record names this difference:
/// `gcloud` validates the file and falls back to default,
/// while Starship used the first line verbatim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an invalid active_config name is not read verbatim', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'Bad_Name', configurationText('bad@example.com', 'bad-region'));
///   writeActiveConfig(folder.path(), 'Bad_Name');
///   expect(resolve(environmentFor(folder.path()))).toEqual({ account: undefined, region: undefined });
/// });
/// ```
#[test]
fn invalid_active_configuration_file_name_is_not_read() {
    // What:
    // The fixture writes a file with the invalid name's spelling and puts that spelling in `active_config`.
    // Why:
    // The invalid name is refused and the default configuration is empty in this fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('invalid_active_config_file_name');
    // ```
    let folder = google_cloud_fixtures::scratch("invalid_active_config_file_name");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "Bad_Name",
        &google_cloud_fixtures::configuration_text("bad@example.com", "bad-region"),
    );
    write_active_config(folder.path(), "Bad_Name");
    let environment: GoogleCloudEnvironment = environment_for(folder.path());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account, None);
    assert_eq!(result.region, None);
}

/// What:
/// An invalid configuration name in the environment reads no configuration file.
/// Why:
/// The design says a configuration name `gcloud` would refuse shows nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an invalid environment configuration name shows nothing', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'Bad_Name', configurationText('bad@example.com', 'bad-region'));
///   const environment = environmentFor(folder.path());
///   environment.cloudsdkActiveConfigName = 'Bad_Name';
///   expect(resolve(environment)).toEqual({ account: undefined, region: undefined });
/// });
/// ```
#[test]
fn invalid_environment_configuration_name_shows_nothing() {
    // What:
    // The fixture writes `config_Bad_Name` and names it only through the environment.
    // Why:
    // A name outside the pattern is refused instead of building a path from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('invalid_environment_config_name');
    // ```
    let folder = google_cloud_fixtures::scratch("invalid_environment_config_name");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "Bad_Name",
        &google_cloud_fixtures::configuration_text("bad@example.com", "bad-region"),
    );
    let mut environment: GoogleCloudEnvironment = environment_for(folder.path());
    environment.cloudsdk_active_config_name = Some(String::from("Bad_Name"));
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account, None);
    assert_eq!(result.region, None);
}

/// What:
/// A name with a lowercase letter,
/// digits and a hyphen is accepted.
/// Why:
/// The pattern `[-a-z0-9]*` allows those characters after the first lowercase letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a hyphenated and numbered configuration name is read', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'other-2', configurationText('other2@example.com', 'other2-region'));
///   writeActiveConfig(folder.path(), 'other-2');
///   expect(resolve(environmentFor(folder.path())).account).toBe('other2@example.com');
/// });
/// ```
#[test]
fn hyphenated_and_numbered_configuration_name_is_accepted() {
    // What:
    // The fixture names `other-2` and writes that configuration file.
    // Why:
    // It exercises the allowed digits and hyphen characters in the pattern.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('hyphenated_configuration_name');
    // ```
    let folder = google_cloud_fixtures::scratch("hyphenated_configuration_name");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "other-2",
        &google_cloud_fixtures::configuration_text("other2@example.com", "other2-region"),
    );
    write_active_config(folder.path(), "other-2");
    let environment: GoogleCloudEnvironment = environment_for(folder.path());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some("other2@example.com"));
    assert_eq!(result.region.as_deref(), Some("other2-region"));
}

/// What:
/// A missing `active_config` uses the `default` configuration file.
/// Why:
/// The record's fixture names `default` with no `config_default` as showing nothing;
/// with the file present it shows its values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('missing active_config uses the default configuration file', () => {
///   const folder = scratch('...');
///   writeConfiguration(folder.path(), 'default', configurationText('default@example.com', 'default-region'));
///   expect(resolve(environmentFor(folder.path())).account).toBe('default@example.com');
/// });
/// ```
#[test]
fn missing_active_configuration_file_uses_default_configuration() {
    // What:
    // Only `config_default` is written, with no `active_config` file.
    // Why:
    // `gcloud` creates and uses `default` when no configuration is named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('missing_active_config_default');
    // ```
    let folder = google_cloud_fixtures::scratch("missing_active_config_default");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text(DEFAULT_ACCOUNT, DEFAULT_REGION),
    );
    let environment: GoogleCloudEnvironment = environment_for(folder.path());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some(DEFAULT_ACCOUNT));
    assert_eq!(result.region.as_deref(), Some(DEFAULT_REGION));
}

/// What:
/// A missing `active_config` and a missing `config_default` show nothing.
/// Why:
/// The record's fixture had `active_config` naming `default` with no file and gcloud reported no value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('default without a file shows nothing', () => {
///   const folder = scratch('...');
///   writeActiveConfig(folder.path(), 'default');
///   expect(resolve(environmentFor(folder.path()))).toEqual({ account: undefined, region: undefined });
/// });
/// ```
#[test]
fn default_configuration_without_a_file_shows_nothing() {
    // What:
    // The fixture writes only `active_config` holding `default`.
    // Why:
    // There are no values to report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('default_without_file');
    // ```
    let folder = google_cloud_fixtures::scratch("default_without_file");
    write_active_config(folder.path(), "default");
    let environment: GoogleCloudEnvironment = environment_for(folder.path());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account, None);
    assert_eq!(result.region, None);
}

/// What:
/// An existing empty `active_config` uses `default` without migrating the legacy file.
/// Why:
/// The installed Cloud SDK only migrates when `active_config` does not exist;
/// an empty file exists,
/// so `config_default` is read instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('empty active_config reads default without legacy migration', () => {
///   const folder = scratch('...');
///   writeActiveConfig(folder.path(), '');
///   writeConfiguration(folder.path(), 'default', configurationText('default@example.com', 'default-region'));
///   writeFile(join(folder.path(), 'properties'), configurationText('legacy@example.com', 'legacy-region'));
///   expect(resolve(environmentFor(folder.path())).account).toBe('default@example.com');
/// });
/// ```
#[test]
fn empty_active_configuration_file_uses_default_without_legacy_migration() {
    // What:
    // The fixture has an empty `active_config`, a `config_default` and a legacy `properties` file.
    // Why:
    // Reading the default file rather than the legacy file pins the existing-file path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('empty_active_config_with_legacy');
    // ```
    let folder = google_cloud_fixtures::scratch("empty_active_config_with_legacy");
    write_active_config(folder.path(), "");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text(DEFAULT_ACCOUNT, DEFAULT_REGION),
    );
    let legacy_path: PathBuf = folder.path().join("properties");
    google_cloud_fixtures::write_file(
        &legacy_path,
        &google_cloud_fixtures::configuration_text(LEGACY_ACCOUNT, LEGACY_REGION),
    );
    let environment: GoogleCloudEnvironment = environment_for(folder.path());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some(DEFAULT_ACCOUNT));
    assert_eq!(result.region.as_deref(), Some(DEFAULT_REGION));
}

/// What:
/// An unreadable `active_config` reports no configuration values.
/// Why:
/// The resolver does not mistake a read failure for a missing file and fall back to another configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an unreadable active_config shows nothing', () => {
///   const folder = scratch('...');
///   mkdirSync(join(folder.path(), 'active_config'), { recursive: true });
///   writeConfiguration(folder.path(), 'default', configurationText('default@example.com', 'default-region'));
///   expect(resolve(environmentFor(folder.path()))).toEqual({ account: undefined, region: undefined });
/// });
/// ```
#[test]
fn unreadable_active_configuration_file_shows_nothing() {
    // What:
    // A folder named `active_config` makes `fs::read_to_string` fail with a kind other than `NotFound`.
    // Why:
    // The error branch must contribute no configuration properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('unreadable_active_config');
    // ```
    let folder = google_cloud_fixtures::scratch("unreadable_active_config");
    let active_config_directory: PathBuf = folder.path().join("active_config");
    std::fs::create_dir_all(&active_config_directory).expect("make active_config directory");
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text(DEFAULT_ACCOUNT, DEFAULT_REGION),
    );
    let environment: GoogleCloudEnvironment = environment_for(folder.path());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account, None);
    assert_eq!(result.region, None);
}

/// What:
/// With no named configuration,
/// a legacy `properties` file supplies the default configuration's values.
/// Why:
/// The record names this difference:
/// `gcloud` migrates the legacy file,
/// while Starship never read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('legacy properties are read as the default configuration', () => {
///   const folder = scratch('...');
///   writeFile(join(folder.path(), 'properties'), configurationText('legacy@example.com', 'legacy-region'));
///   writeConfiguration(folder.path(), 'default', configurationText('default@example.com', 'default-region'));
///   expect(resolve(environmentFor(folder.path())).account).toBe('legacy@example.com');
/// });
/// ```
#[test]
fn legacy_properties_supply_the_default_configuration() {
    // What:
    // The fixture has no `active_config`, a legacy `properties` file and a `config_default` with other values.
    // Why:
    // `gcloud` writes the legacy contents into `config_default` before reading it, so legacy values win.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('legacy_properties_migration');
    // ```
    let folder = google_cloud_fixtures::scratch("legacy_properties_migration");
    let legacy_path: PathBuf = folder.path().join("properties");
    google_cloud_fixtures::write_file(
        &legacy_path,
        &google_cloud_fixtures::configuration_text(LEGACY_ACCOUNT, LEGACY_REGION),
    );
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text(DEFAULT_ACCOUNT, DEFAULT_REGION),
    );
    let environment: GoogleCloudEnvironment = environment_for(folder.path());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some(LEGACY_ACCOUNT));
    assert_eq!(result.region.as_deref(), Some(LEGACY_REGION));
}

/// What:
/// A legacy `properties` file already carrying the deprecation header is not migrated again.
/// Why:
/// `gcloud` ignores a legacy file starting with its deprecation header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('deprecated legacy properties are ignored', () => {
///   const folder = scratch('...');
///   writeFile(join(folder.path(), 'properties'), LEGACY_DEPRECATION_PREFIX + configurationText('legacy@example.com', 'legacy-region'));
///   writeConfiguration(folder.path(), 'default', configurationText('default@example.com', 'default-region'));
///   expect(resolve(environmentFor(folder.path())).account).toBe('default@example.com');
/// });
/// ```
#[test]
fn deprecated_legacy_properties_are_ignored() {
    // What:
    // The fixture prefixes the legacy file with the exact deprecation header.
    // Why:
    // The default configuration file's values must be reported instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('deprecated_legacy_properties');
    // ```
    let folder = google_cloud_fixtures::scratch("deprecated_legacy_properties");
    let legacy_path: PathBuf = folder.path().join("properties");
    let legacy_contents: String = format!(
        "{LEGACY_DEPRECATION_PREFIX}{}",
        google_cloud_fixtures::configuration_text(LEGACY_ACCOUNT, LEGACY_REGION)
    );
    google_cloud_fixtures::write_file(&legacy_path, &legacy_contents);
    google_cloud_fixtures::write_configuration(
        folder.path(),
        "default",
        &google_cloud_fixtures::configuration_text(DEFAULT_ACCOUNT, DEFAULT_REGION),
    );
    let environment: GoogleCloudEnvironment = environment_for(folder.path());
    let result: GoogleCloudAccountAndRegion = google_cloud_fixtures::resolve(&environment);
    assert_eq!(result.account.as_deref(), Some(DEFAULT_ACCOUNT));
    assert_eq!(result.region.as_deref(), Some(DEFAULT_REGION));
}

/// What:
/// The name validator accepts gcloud's pattern examples and rejects every other form.
/// Why:
/// The branches of the pattern check are easiest to cover here beside the file-driven cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('configuration name validation matches gcloud', () => {
///   expect(isValidConfigurationName('NONE')).toBe(true);
///   expect(isValidConfigurationName('default')).toBe(true);
///   expect(isValidConfigurationName('other-2')).toBe(true);
///   expect(isValidConfigurationName('other\n')).toBe(true);
///   expect(isValidConfigurationName('')).toBe(false);
///   expect(isValidConfigurationName('\n')).toBe(false);
///   expect(isValidConfigurationName('Bad')).toBe(false);
///   expect(isValidConfigurationName('bad_name')).toBe(false);
///   expect(isValidConfigurationName('other\n\n')).toBe(false);
/// });
/// ```
#[test]
fn configuration_name_validation_matches_gcloud() {
    // What:
    // Each call checks one name shape:
    // reserved, ordinary, hyphen-and-digit, trailing newline, empty, newline-only,
    // uppercase first, underscore and two trailing newlines.
    // Why:
    // Those cover each acceptance and rejection branch of the validator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(isValidConfigurationName('NONE')).toBe(true);
    // ```
    assert!(is_valid_configuration_name("NONE"));
    assert!(is_valid_configuration_name("default"));
    assert!(is_valid_configuration_name("other-2"));
    assert!(is_valid_configuration_name("other\n"));
    assert!(!is_valid_configuration_name(""));
    assert!(!is_valid_configuration_name("\n"));
    assert!(!is_valid_configuration_name("Bad"));
    assert!(!is_valid_configuration_name("bad_name"));
    assert!(!is_valid_configuration_name("other\n\n"));
}
