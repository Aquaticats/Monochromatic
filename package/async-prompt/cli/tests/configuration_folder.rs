#![cfg(unix)]

//! What:
//! Checks the configuration-folder rule of `gcloud`:
//! `CLOUDSDK_CONFIG`,
//! the non-Windows home rule,
//! and the Windows `APPDATA` and `SystemDrive` rules.
//! Why:
//! The record lists each folder source,
//! and a wrong folder would read another configuration's account and region.

use monochromatic_empty_home as _;

mod google_cloud_fixtures;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path that belongs to someone else;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The tests build expected paths and compare them with the resolver's owned result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the configuration-folder resolver.
/// What:
/// `configuration_folder` takes an environment snapshot and returns the folder to read,
/// when one is named.
/// Why:
/// These tests check the folder itself rather than resolved property values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configurationFolder } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/configuration_folder.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::configuration_folder::configuration_folder;

/// Import the environment snapshot builder.
/// What:
/// `GoogleCloudEnvironment` holds the variables and platform the folder rule reads.
/// Why:
/// Each test constructs a snapshot with made-up variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GoogleCloudEnvironment } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/environment.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::environment::GoogleCloudEnvironment;

/// What:
/// Turns the optional result into the owned path the assertions compare.
/// Why:
/// Every case here expects a folder to exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderText(folder: string | undefined): string {
///   if (folder === undefined) throw new Error('expected a folder');
///   return folder;
/// }
/// ```
fn folder_text(environment: &GoogleCloudEnvironment) -> String {
    // What:
    // `configuration_folder(environment).expect(...)` unwraps the `Option<PathBuf>` or fails the test.
    // `PathBuf::to_string_lossy()` turns the path into display text for comparison.
    // `Cow<str>` is the text wrapper that may borrow or own; `.into_owned()` copies it into a `String`.
    // Why:
    // The Windows branch builds Windows text even on Linux, so string comparison shows the separators.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String(configurationFolder(environment));
    // ```
    let folder: PathBuf = configuration_folder(environment).expect("folder is resolved");
    return folder.to_string_lossy().into_owned();
}

/// What:
/// `CLOUDSDK_CONFIG` names the folder even when a home folder is also set.
/// Why:
/// It is the first rule `gcloud` applies on every platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('CLOUDSDK_CONFIG wins over the default', () => {
///   expect(folderText({ cloudsdkConfig: '/chosen/config', home: '/home/example' })).toBe('/chosen/config');
/// });
/// ```
#[test]
fn cloudsdk_config_names_the_folder() {
    // What:
    // `google_cloud_fixtures::unix_environment()` makes the snapshot; `.cloudsdk_config` and `.home` set its two fields.
    // Why:
    // A nonempty `CLOUDSDK_CONFIG` must win over `$HOME/.config/gcloud`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = unixEnvironment();
    // environment.cloudsdkConfig = '/chosen/config';
    // environment.home = '/home/example';
    // ```
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    environment.cloudsdk_config = Some(String::from("/chosen/config"));
    environment.home = Some(String::from("/home/example"));
    assert_eq!(folder_text(&environment), "/chosen/config");
}

/// What:
/// An empty `CLOUDSDK_CONFIG` counts as unset and the home rule applies.
/// Why:
/// The record names this difference between `gcloud` and Starship.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('empty CLOUDSDK_CONFIG uses the home folder', () => {
///   const environment = { ...unixEnvironment(), cloudsdkConfig: '', home: '/home/example' };
///   expect(folderText(environment)).toBe('/home/example/.config/gcloud');
/// });
/// ```
#[test]
fn empty_cloudsdk_config_uses_the_home_folder() {
    // What:
    // The snapshot sets an empty variable and a made-up home path.
    // Why:
    // `gcloud` treats the empty value as absent and builds `$HOME/.config/gcloud`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = unixEnvironment();
    // environment.cloudsdkConfig = '';
    // environment.home = '/home/example';
    // ```
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    environment.cloudsdk_config = Some(String::new());
    environment.home = Some(String::from("/home/example"));
    assert_eq!(folder_text(&environment), "/home/example/.config/gcloud");
}

/// What:
/// Without `CLOUDSDK_CONFIG`,
/// a non-Windows folder is `$HOME/.config/gcloud`.
/// Why:
/// This is the ordinary folder on Linux and macOS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the home folder holds .config/gcloud', () => {
///   expect(folderText({ home: '/home/example' })).toBe('/home/example/.config/gcloud');
/// });
/// ```
#[test]
fn the_home_folder_holds_the_default_configuration() {
    // What:
    // The snapshot has only `HOME` set.
    // Why:
    // It is the ordinary non-Windows case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = unixEnvironment();
    // environment.home = '/home/example';
    // ```
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    environment.home = Some(String::from("/home/example"));
    // What:
    // `Path::new("/home/example").join(...)` builds the expected path with this platform's separator.
    // Why:
    // Comparing `PathBuf` with `Path` checks the joined folder without depending on display text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(configurationFolder(environment)).toEqual(join('/home/example', '.config', 'gcloud'));
    // ```
    let expected: PathBuf = Path::new("/home/example").join(".config").join("gcloud");
    assert_eq!(
        configuration_folder(&environment).expect("folder is resolved"),
        expected
    );
}

/// What:
/// A non-Windows system with no home or an empty one has no configuration folder.
/// Why:
/// The home rule has nothing to build from,
/// so the resolver reports no values instead of guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no home means no folder', () => {
///   expect(configurationFolder(unixEnvironment())).toBeUndefined();
///   expect(configurationFolder({ ...unixEnvironment(), home: '' })).toBeUndefined();
/// });
/// ```
#[test]
fn missing_or_empty_home_gives_no_folder() {
    // What:
    // Two snapshots: one with `HOME` absent and one with `HOME` empty.
    // Why:
    // Both leave the non-Windows rule without a home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absent = unixEnvironment();
    // const empty = { ...unixEnvironment(), home: '' };
    // ```
    let absent: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    let mut empty_home: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    empty_home.home = Some(String::new());
    // What:
    // `is_none()` is true when the optional folder came back absent.
    // Why:
    // Both cases must yield no folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(configurationFolder(absent)).toBeUndefined();
    // expect(configurationFolder(emptyHome)).toBeUndefined();
    // ```
    assert!(configuration_folder(&absent).is_none());
    assert!(configuration_folder(&empty_home).is_none());
}

/// What:
/// On Windows a nonempty `APPDATA` holds the folder under `APPDATA\gcloud`.
/// Why:
/// The record names the Starship difference:
/// Starship still read `~/.config/gcloud` there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('APPDATA holds gcloud on Windows', () => {
///   expect(folderText({ operatingSystem: 'windows', appdata: 'C:\\Users\\example\\AppData\\Roaming' }))
///     .toBe('C:\\Users\\example\\AppData\\Roaming\\gcloud');
/// });
/// ```
#[test]
fn windows_appdata_holds_the_folder() {
    // What:
    // `google_cloud_fixtures::windows_environment()` sets the platform; `appdata` is set to a made-up folder.
    // Why:
    // A nonempty `APPDATA` takes precedence over `SystemDrive`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = windowsEnvironment();
    // environment.appdata = 'C:\\Users\\example\\AppData\\Roaming';
    // ```
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::windows_environment();
    environment.appdata = Some(String::from("C:\\Users\\example\\AppData\\Roaming"));
    assert_eq!(
        folder_text(&environment),
        "C:\\Users\\example\\AppData\\Roaming\\gcloud"
    );
}

/// What:
/// On Windows a trailing separator on `APPDATA` is not doubled.
/// Why:
/// Python's path join treats a trailing separator as the boundary before `gcloud`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('APPDATA with trailing slash joins cleanly', () => {
///   expect(folderText({ operatingSystem: 'windows', appdata: 'D:\\Example\\' }))
///     .toBe('D:\\Example\\gcloud');
/// });
/// ```
#[test]
fn windows_appdata_with_trailing_separator_joins_cleanly() {
    // What:
    // The snapshot's `APPDATA` ends with a backslash and names a made-up drive.
    // Why:
    // The join helper trims trailing separators before adding its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = windowsEnvironment();
    // environment.appdata = 'D:\\Example\\';
    // ```
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::windows_environment();
    environment.appdata = Some(String::from("D:\\Example\\"));
    assert_eq!(folder_text(&environment), "D:\\Example\\gcloud");
}

/// What:
/// On Windows without `APPDATA`,
/// `SystemDrive\gcloud` is the folder.
/// Why:
/// The record names `%SystemDrive%\gcloud` when `APPDATA` is unset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('SystemDrive is used when APPDATA is unset or empty', () => {
///   expect(folderText({ operatingSystem: 'windows', systemDrive: 'D:' })).toBe('D:\\gcloud');
///   expect(folderText({ operatingSystem: 'windows', appdata: '', systemDrive: 'D:' })).toBe('D:\\gcloud');
/// });
/// ```
#[test]
fn windows_system_drive_holds_the_folder() {
    // What:
    // One snapshot has `APPDATA` absent and `SystemDrive` set; the other has empty `APPDATA` and the same drive.
    // Why:
    // Both forms fall through to `SystemDrive`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absent = windowsEnvironment();
    // absent.systemDrive = 'D:';
    // const empty = windowsEnvironment();
    // empty.appdata = '';
    // empty.systemDrive = 'D:';
    // ```
    let mut absent_appdata: GoogleCloudEnvironment = google_cloud_fixtures::windows_environment();
    absent_appdata.system_drive = Some(String::from("D:"));
    let mut empty_appdata: GoogleCloudEnvironment = google_cloud_fixtures::windows_environment();
    empty_appdata.appdata = Some(String::new());
    empty_appdata.system_drive = Some(String::from("D:"));
    assert_eq!(folder_text(&absent_appdata), "D:\\gcloud");
    assert_eq!(folder_text(&empty_appdata), "D:\\gcloud");
}

/// What:
/// On Windows without `APPDATA` or `SystemDrive`,
/// the drive defaults to `C:`.
/// Why:
/// The installed Cloud SDK's source uses `C:` when `SystemDrive` is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('Windows defaults SystemDrive to C:', () => {
///   expect(folderText(windowsEnvironment())).toBe('C:\\gcloud');
/// });
/// ```
#[test]
fn windows_missing_system_drive_defaults_to_c() {
    // What:
    // The snapshot has the Windows platform and every variable absent.
    // Why:
    // It exercises the constant default drive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = windowsEnvironment();
    // ```
    let environment: GoogleCloudEnvironment = google_cloud_fixtures::windows_environment();
    assert_eq!(folder_text(&environment), "C:\\gcloud");
}
