#![cfg(unix)]

//! What:
//! Checks how the installation-wide `properties` file is found:
//! through an executable `gcloud` on `PATH`,
//! its resolved links,
//! and the `.install` marker in its ancestor folders.
//! Why:
//! `gcloud` loads `$SDK_ROOT/properties` before the active configuration file,
//! and the record names that file as a source Starship did not read.

use monochromatic_empty_home as _;

mod google_cloud_fixtures;

/// Import the owned path type and borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Helpers borrow fixture folders and return the SDK root they made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the Unix symbolic link creator.
/// What:
/// `symlink` creates a symbolic link at one path pointing at another.
/// It is under `os::unix` because Windows has a different link API.
/// Why:
/// A `/usr/bin/gcloud` installation is usually a symbolic link,
/// and the finder must follow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the environment snapshot type.
/// What:
/// `GoogleCloudEnvironment` holds `PATH` and the platform the finder reads.
/// Why:
/// Each test builds its own snapshot instead of changing process variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GoogleCloudEnvironment } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/environment.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::environment::GoogleCloudEnvironment;

/// Import the operating system choice.
/// What:
/// `OperatingSystem` names the two platform rules.
/// Why:
/// The snapshot stores which platform's `PATH` separator applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperatingSystem } from '@monochromatic-dev/async-prompt/knowing_the_operating_system/operating_system.ts';
/// ```
use async_prompt::knowing_the_operating_system::operating_system::OperatingSystem;

/// Import the SDK-root lookup functions.
/// What:
/// `installation_properties_path` finds the installation file through `PATH`;
/// `sdk_root_of_gcloud_program` finds the root above one program path.
/// Why:
/// The tests exercise both the whole lookup and its edge branches directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   installationPropertiesPath,
///   sdkRootOfGcloudProgram,
/// } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/sdk_root.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::sdk_root::{
    installation_properties_path,
    sdk_root_of_gcloud_program,
};

/// What:
/// Writes an SDK root with its `.install` marker and a `gcloud` program in `bin`.
/// `PathBuf` owns the returned SDK root;
/// its sibling `&Path` would borrow the local folder.
/// Why:
/// Tests need a real tree whose ancestor holds the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeSdkRoot(folder: string): string {
///   const root = join(folder, 'sdk');
///   writeFile(join(root, '.install', 'placeholder'), '');
///   writeStandInGcloudProgram(join(root, 'bin', 'gcloud'));
///   return root;
/// }
/// ```
fn write_sdk_root(folder: &Path) -> PathBuf {
    // What:
    // `folder.join("sdk")` is the made-up SDK root path.
    // Why:
    // The marker and bin folder live under this one fixture folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(folder, 'sdk');
    // ```
    let root: PathBuf = folder.join("sdk");
    google_cloud_fixtures::write_file(&root.join(".install").join("placeholder"), "");
    google_cloud_fixtures::write_stand_in_gcloud_program(&root.join("bin").join("gcloud"));
    return root;
}

/// What:
/// A stand-in SDK root's `properties` path is found through the `gcloud` program on `PATH`.
/// Why:
/// This is the ordinary Linux installation shape `/usr/bin/gcloud -> /opt/.../bin/gcloud`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('PATH finds the installation properties through gcloud', () => {
///   const folder = scratch('...');
///   const root = writeSdkRoot(folder.path());
///   const environment = unixEnvironment();
///   environment.searchPath = join(root, 'bin');
///   expect(installationPropertiesPath(environment)).toBe(join(root, 'properties'));
/// });
/// ```
#[test]
fn path_finds_the_installation_properties_through_gcloud() {
    // What:
    // The fixture's SDK root gets a marker and a stand-in program; `PATH` is its `bin` folder.
    // Why:
    // Walking from `bin/gcloud` up one folder reaches the `.install` marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('installation_properties_from_path');
    // ```
    let folder = google_cloud_fixtures::scratch("installation_properties_from_path");
    let root: PathBuf = write_sdk_root(folder.path());
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    environment.search_path = Some(google_cloud_fixtures::path_text(&root.join("bin")));
    let found: Option<PathBuf> = installation_properties_path(&environment);
    assert_eq!(found, Some(root.join("properties")));
}

/// What:
/// A symbolic link named `gcloud` on `PATH` resolves to the SDK's program and its root.
/// Why:
/// `/usr/bin/gcloud` is usually a link;
/// `gcloud` follows links before searching upward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a symlinked gcloud finds its SDK root', () => {
///   const folder = scratch('...');
///   const root = writeSdkRoot(folder.path());
///   const linkFolder = join(folder.path(), 'links');
///   mkdirSync(linkFolder, { recursive: true });
///   symlinkSync(join(root, 'bin', 'gcloud'), join(linkFolder, 'gcloud'));
///   const environment = unixEnvironment();
///   environment.searchPath = linkFolder;
///   expect(installationPropertiesPath(environment)).toBe(join(root, 'properties'));
/// });
/// ```
#[test]
fn a_symlinked_gcloud_finds_its_sdk_root() {
    // What:
    // The fixture makes a link folder and a `gcloud` link pointing at the SDK program.
    // Why:
    // Canonicalizing the candidate must follow the link before walking up for `.install`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('symlinked_gcloud_root');
    // ```
    let folder = google_cloud_fixtures::scratch("symlinked_gcloud_root");
    let root: PathBuf = write_sdk_root(folder.path());
    let link_folder: PathBuf = folder.path().join("links");
    google_cloud_fixtures::write_file(&link_folder.join("placeholder"), "");
    let link_path: PathBuf = link_folder.join("gcloud");
    symlink(root.join("bin").join("gcloud"), &link_path).expect("make gcloud symlink");
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    environment.search_path = Some(google_cloud_fixtures::path_text(&link_folder));
    let found: Option<PathBuf> = installation_properties_path(&environment);
    assert_eq!(found, Some(root.join("properties")));
}

/// What:
/// A `gcloud` executable whose ancestry has no `.install` marker is skipped for a later `PATH` entry.
/// Why:
/// A wrapper named `gcloud` can stand earlier on `PATH`;
/// the real SDK further along still supplies properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an executable gcloud without a marker is skipped', () => {
///   const folder = scratch('...');
///   const wrapperFolder = join(folder.path(), 'wrapper');
///   writeStandInGcloudProgram(join(wrapperFolder, 'gcloud'));
///   const root = writeSdkRoot(folder.path());
///   const environment = unixEnvironment();
///   environment.searchPath = `${wrapperFolder}:${join(root, 'bin')}`;
///   expect(installationPropertiesPath(environment)).toBe(join(root, 'properties'));
/// });
/// ```
#[test]
fn executable_without_a_marker_is_skipped_for_a_later_path_entry() {
    // What:
    // The fixture puts a lone executable `gcloud` in one folder and the SDK program in a second.
    // Why:
    // The first candidate finds no `.install` above it, so the loop continues to the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('gcloud_without_marker_skipped');
    // ```
    let folder = google_cloud_fixtures::scratch("gcloud_without_marker_skipped");
    let wrapper_folder: PathBuf = folder.path().join("wrapper");
    google_cloud_fixtures::write_stand_in_gcloud_program(&wrapper_folder.join("gcloud"));
    let root: PathBuf = write_sdk_root(folder.path());
    let search_path: String = format!(
        "{}:{}",
        google_cloud_fixtures::path_text(&wrapper_folder),
        google_cloud_fixtures::path_text(&root.join("bin"))
    );
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    environment.search_path = Some(search_path);
    let found: Option<PathBuf> = installation_properties_path(&environment);
    assert_eq!(found, Some(root.join("properties")));
}

/// What:
/// Empty `PATH` entries,
/// missing programs,
/// non-executable files and folders named `gcloud` are skipped.
/// Why:
/// Each is not an executable program the shell would run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('non-programs on PATH are skipped', () => {
///   const folder = scratch('...');
///   const notExecutableFolder = join(folder.path(), 'not-executable');
///   writeFile(join(notExecutableFolder, 'gcloud'), '');
///   const directoryFolder = join(folder.path(), 'directory');
///   mkdirSync(join(directoryFolder, 'gcloud'), { recursive: true });
///   const emptyFolder = join(folder.path(), 'empty');
///   mkdirSync(emptyFolder, { recursive: true });
///   const root = writeSdkRoot(folder.path());
///   const environment = unixEnvironment();
///   environment.searchPath = `:${notExecutableFolder}:${directoryFolder}:${emptyFolder}:${join(root, 'bin')}`;
///   expect(installationPropertiesPath(environment)).toBe(join(root, 'properties'));
/// });
/// ```
#[test]
fn non_programs_on_path_are_skipped() {
    // What:
    // The fixture builds four entries before the real root:
    // a leading empty entry, a plain file, a folder named `gcloud` and an empty folder.
    // Why:
    // Each fails one executable-file check and the loop moves on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('non_programs_on_path');
    // ```
    let folder = google_cloud_fixtures::scratch("non_programs_on_path");
    let not_executable_folder: PathBuf = folder.path().join("not-executable");
    google_cloud_fixtures::write_file(&not_executable_folder.join("gcloud"), "");
    let directory_folder: PathBuf = folder.path().join("directory");
    google_cloud_fixtures::write_file(&directory_folder.join("gcloud").join("placeholder"), "");
    let empty_folder: PathBuf = folder.path().join("empty");
    google_cloud_fixtures::write_file(&empty_folder.join("placeholder-holder").join("file"), "");
    let root: PathBuf = write_sdk_root(folder.path());
    let search_path: String = format!(
        ":{}:{}:{}:{}",
        google_cloud_fixtures::path_text(&not_executable_folder),
        google_cloud_fixtures::path_text(&directory_folder),
        google_cloud_fixtures::path_text(&empty_folder),
        google_cloud_fixtures::path_text(&root.join("bin"))
    );
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    environment.search_path = Some(search_path);
    let found: Option<PathBuf> = installation_properties_path(&environment);
    assert_eq!(found, Some(root.join("properties")));
}

/// What:
/// A Windows snapshot splits `PATH` on semicolons.
/// Why:
/// The two platforms use different path-list separators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('Windows PATH splits on semicolons', () => {
///   const folder = scratch('...');
///   const root = writeSdkRoot(folder.path());
///   const environment = windowsEnvironment();
///   environment.searchPath = `${join(folder.path(), 'empty')};${join(root, 'bin')}`;
///   expect(installationPropertiesPath(environment)).toBe(join(root, 'properties'));
/// });
/// ```
#[test]
fn windows_path_splits_on_semicolons() {
    // What:
    // The snapshot sets the Windows platform and a semicolon between an empty folder and the SDK bin folder.
    // Why:
    // This exercises the semicolon branch of the separator choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('windows_path_separator');
    // ```
    let folder = google_cloud_fixtures::scratch("windows_path_separator");
    let root: PathBuf = write_sdk_root(folder.path());
    let empty_folder: PathBuf = folder.path().join("empty");
    google_cloud_fixtures::write_file(&empty_folder.join("placeholder-holder").join("file"), "");
    let search_path: String = format!(
        "{};{}",
        google_cloud_fixtures::path_text(&empty_folder),
        google_cloud_fixtures::path_text(&root.join("bin"))
    );
    let mut environment: GoogleCloudEnvironment = google_cloud_fixtures::windows_environment();
    environment.operating_system = OperatingSystem::Windows;
    environment.search_path = Some(search_path);
    let found: Option<PathBuf> = installation_properties_path(&environment);
    assert_eq!(found, Some(root.join("properties")));
}

/// What:
/// No `PATH`,
/// or a `PATH` with no usable `gcloud`,
/// finds no installation properties.
/// Why:
/// The installation file is optional;
/// without the program the prompt shows nothing from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('missing PATH or gcloud gives no installation properties', () => {
///   expect(installationPropertiesPath(unixEnvironment())).toBeUndefined();
///   const folder = scratch('...');
///   const environment = unixEnvironment();
///   environment.searchPath = folder.path();
///   expect(installationPropertiesPath(environment)).toBeUndefined();
/// });
/// ```
#[test]
fn missing_path_or_gcloud_gives_no_installation_properties() {
    // What:
    // One snapshot has `PATH` absent; another points at an empty fixture folder.
    // Why:
    // Both paths through the loop's end return `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absent = unixEnvironment();
    // const folder = scratch('no_gcloud_on_path');
    // ```
    let absent: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    assert_eq!(installation_properties_path(&absent), None);
    let folder = google_cloud_fixtures::scratch("no_gcloud_on_path");
    let mut empty_path: GoogleCloudEnvironment = google_cloud_fixtures::unix_environment();
    empty_path.search_path = Some(google_cloud_fixtures::path_text(folder.path()));
    assert_eq!(installation_properties_path(&empty_path), None);
}

/// What:
/// The SDK-root finder handles a marker in the program's own folder,
/// a missing path and a path with no parent.
/// Why:
/// These are the direct branches of the upward walk and path resolution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('sdkRootOfGcloudProgram walks upward and handles missing paths', () => {
///   const folder = scratch('...');
///   const root = folder.path();
///   writeFile(join(root, '.install', 'placeholder'), '');
///   writeStandInGcloudProgram(join(root, 'gcloud'));
///   expect(sdkRootOfGcloudProgram(join(root, 'gcloud'))).toBe(root);
///   expect(sdkRootOfGcloudProgram(join(root, 'missing'))).toBeUndefined();
///   expect(sdkRootOfGcloudProgram(Path('/'))).toBeUndefined();
/// });
/// ```
#[test]
fn sdk_root_finder_handles_own_folder_and_missing_paths() {
    // What:
    // The fixture puts `.install` and the program in one folder;
    // then the test asks about a missing path and the filesystem root.
    // Why:
    // The first finds the marker in the starting folder,
    // the second fails canonicalization, and the root has no parent folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = scratch('sdk_root_finder_edges');
    // ```
    let folder = google_cloud_fixtures::scratch("sdk_root_finder_edges");
    google_cloud_fixtures::write_file(&folder.path().join(".install").join("placeholder"), "");
    google_cloud_fixtures::write_stand_in_gcloud_program(&folder.path().join("gcloud"));
    let direct_program: PathBuf = folder.path().join("gcloud");
    assert_eq!(
        sdk_root_of_gcloud_program(&direct_program),
        Some(folder.path().to_path_buf())
    );
    let missing: PathBuf = folder.path().join("missing");
    assert_eq!(sdk_root_of_gcloud_program(&missing), None);
    assert_eq!(sdk_root_of_gcloud_program(Path::new("/")), None);
}
