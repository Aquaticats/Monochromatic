#![allow(dead_code)]
//! What:
//! Shared test fixtures for the Google Cloud reading:
//! disposable folders under the build directory,
//! made-up configuration files and a stand-in `gcloud` program.
//! Why:
//! No test may write under the system temporary directory or touch a real home,
//! and every test builds its own environment snapshot instead of changing this process's variables.

/// Import the file functions.
/// What:
/// `fs` is the standard library's file module:
/// it creates folders,
/// writes files,
/// sets permissions and removes folders.
/// Its functions return failures as values instead of throwing.
/// Why:
/// Each fixture folder and file is made and removed through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, rmSync, writeFileSync, chmodSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path that belongs to someone else;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Helpers borrow fixture folders and return new paths they made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the Unix permission constructor.
/// What:
/// `PermissionsExt` is the Unix-specific trait that adds `from_mode` and `mode` to file permissions.
/// It is under `os::unix` because Windows uses access lists instead of these bits.
/// Why:
/// A fake `gcloud` file on `PATH` must look executable to the test resolver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's chmodSync(path, 0o755) sets the same bits.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the account and region record.
/// What:
/// `GoogleCloudAccountAndRegion` holds the two optional texts the resolver returns.
/// Why:
/// Tests assert on both values together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GoogleCloudAccountAndRegion } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/account_and_region.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::account_and_region::GoogleCloudAccountAndRegion;

/// Import the environment snapshot.
/// What:
/// `GoogleCloudEnvironment` holds the variables and platform the resolver follows.
/// Why:
/// Tests build these values directly instead of setting process variables.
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
/// The snapshot stores which platform's folder and `PATH` rules apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperatingSystem } from '@monochromatic-dev/async-prompt/knowing_the_operating_system/operating_system.ts';
/// ```
use async_prompt::knowing_the_operating_system::operating_system::OperatingSystem;

/// Import the resolver under test.
/// What:
/// `resolve_google_cloud_account_and_region` takes one environment snapshot and returns the account and region.
/// Why:
/// Every fixture test calls this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGoogleCloudAccountAndRegion } from '@monochromatic-dev/async-prompt/reading_the_google_cloud_account_and_region/resolving_account_and_region.ts';
/// ```
use async_prompt::reading_the_google_cloud_account_and_region::resolving_account_and_region::resolve_google_cloud_account_and_region;

/// What:
/// The folder under the package's build directory that holds disposable test folders.
/// Why:
/// Scratch lives under the build directory,
/// never under the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SCRATCH_FOLDER = 'test-scratch';
/// ```
const TEST_SCRATCH_FOLDER: &str = "test-scratch";

/// What:
/// The permission bits for a fake executable file.
/// It is the usual `0755`:
/// readable and executable by the owner and executable by others.
/// Why:
/// Our Unix executable check asks for any execute bit,
/// and this is the ordinary shape of a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_PERMISSIONS = 0o755;
/// ```
const EXECUTABLE_PERMISSIONS: u32 = 0o755;

/// What:
/// The literal folder name `configurations` under a fixture's configuration folder.
/// It mirrors the name the production code creates paths with.
/// Why:
/// Fixtures write files where the production code looks for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIGURATIONS_FOLDER_NAME = 'configurations';
/// ```
const CONFIGURATIONS_FOLDER_NAME: &str = "configurations";

/// What:
/// The literal prefix `config_` of a configuration's file name.
/// It mirrors the name the production code creates paths with.
/// Why:
/// Fixtures write files where the production code looks for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIGURATION_FILE_PREFIX = 'config_';
/// ```
const CONFIGURATION_FILE_PREFIX: &str = "config_";

/// What:
/// One disposable folder under the package's build directory,
/// removed when dropped.
/// `PathBuf` owns the folder's path;
/// its sibling `Path` borrows one,
/// and a plain `String` would not join paths.
/// Why:
/// Each test gets its own folder and leaves nothing behind after it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DisposableFolder {
///   path: string;
///   [Symbol.dispose]() { rmSync(this.path, { recursive: true, force: true }); }
/// }
/// ```
pub struct DisposableFolder {
    /// What:
    /// The absolute path of this test's folder.
    /// `PathBuf` owns the path;
    /// `&Path` could not be owned by the struct.
    /// Why:
    /// Every fixture file is built under this folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: string;
    /// ```
    path: PathBuf,
}

/// What:
/// Makes one fresh disposable folder for a named test and removes it when dropped.
/// `DisposableFolder` owns the path and implements the cleanup.
/// Why:
/// Tests share this helper so no fixture touches a real home or leaves files behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratch(name: string): DisposableFolder
/// ```
impl DisposableFolder {
    /// What:
    /// Creates the named folder under `target/test-scratch`,
    /// replacing an old copy of the same name first.
    /// `String` owns the folder name built from the test name and this process's number;
    /// its sibling `&str` borrows a name passed in,
    /// which is not kept.
    /// Why:
    /// A rerun or two test binaries at once must not share one fixture folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(name: string) {
    ///   this.path = join(packageRoot, 'target', 'test-scratch', `${name}-${process.pid}`);
    ///   rmSync(this.path, { recursive: true, force: true });
    ///   mkdirSync(this.path, { recursive: true });
    /// }
    /// ```
    pub fn new(name: &str) -> Self {
        // What:
        // `env!("CARGO_MANIFEST_DIR")` is the package folder known at compile time,
        // and `.join` adds one path piece at a time.
        // Why:
        // The build's `target` folder is a writable place that is not the system temporary directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(packageRoot, 'target', 'test-scratch');
        // ```
        let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(TEST_SCRATCH_FOLDER);
        // What:
        // `format!("{name}-{}", std::process::id())` builds a folder name unique to this test name and process.
        // The process number comes from the operating system, not a made-up label.
        // Why:
        // Two runs or test processes cannot collide in one fixture folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folderName = `${name}-${process.pid}`;
        // ```
        let folder_name: String = format!("{name}-{}", std::process::id());
        // What:
        // `.join(folder_name)` appends the owned name to the owned root and returns an owned path.
        // Why:
        // This is the folder this test alone owns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(root, folderName);
        // ```
        let path: PathBuf = root.join(folder_name);
        if path.exists() {
            fs::remove_dir_all(&path).expect("remove old test folder");
        }
        // What:
        // `fs::create_dir_all` creates the folder and any missing parents, returning `Result<(), io::Error>`.
        // `.expect(...)` takes the unit value out or ends the test with the message on failure.
        // Why:
        // The fixture files need the folder to exist first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(path, { recursive: true });
        // ```
        fs::create_dir_all(&path).expect("make test folder");
        // What:
        // The struct literal stores the owned path in the new value.
        // Why:
        // The caller keeps this value until the test ends, when `Drop` removes the folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new DisposableFolder(path);
        // ```
        return DisposableFolder {
            path,
        };
    }

    /// What:
    /// Returns a borrowed view of this test's folder path.
    /// `&Path` borrows the path;
    /// its sibling `PathBuf` would take ownership.
    /// Why:
    /// Helpers receive only a borrowed path and never take the folder guard.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path(): string
    /// ```
    pub fn path(&self) -> &Path {
        return &self.path;
    }
}

/// What:
/// Removes the disposable folder when the test ends,
/// including on a failed assertion.
/// Why:
/// Every fixture folder is cleaned up without a manual `drop` in each test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The destructor runs rmSync(this.path, { recursive: true, force: true }) automatically.
/// ```
impl Drop for DisposableFolder {
    /// What:
    /// Removes the folder and everything under it,
    /// ignoring an already-missing folder.
    /// Why:
    /// Cleanup must not panic while another failure is already unwinding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drop(): void { rmSync(this.path, { recursive: true, force: true }); }
    /// ```
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// What:
/// Makes one empty disposable folder for a named test.
/// `DisposableFolder` owns and removes it.
/// Why:
/// Tests call one short helper instead of repeating the folder setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratch(name: string): DisposableFolder {
///   return new DisposableFolder(name);
/// }
/// ```
pub fn scratch(name: &str) -> DisposableFolder {
    return DisposableFolder::new(name);
}

/// What:
/// Writes one file,
/// creating its parent folders first.
/// Why:
/// Configuration fixtures need nested folders such as `configurations` and `bin` without separate setup calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFile(path: string, contents: string): void
/// ```
pub fn write_file(
    path: &Path,
    contents: &str,
) {
    // What:
    // `.parent()` returns the folder part of the path as `Option<&Path>`.
    // `if let Some(parent)` tests it while borrowing; the match arm's `fs::create_dir_all` makes every missing folder.
    // Why:
    // A configuration file sits inside folders that may not exist yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(path), { recursive: true });
    // ```
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("make parent folders");
    }
    // What:
    // `fs::write` writes the borrowed text as the file's whole contents, returning `Result<(), io::Error>`.
    // `.expect(...)` ends the test with this message if writing fails.
    // Why:
    // Each fixture file holds exactly the text the test states.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path, contents);
    // ```
    fs::write(path, contents).expect("write fixture file");
}

/// What:
/// Gives the path of a named configuration's properties file under a fixture configuration folder.
/// `PathBuf` owns the built path;
/// its sibling `&Path` could not own the new pieces.
/// Why:
/// Tests write and expect the same `configurations/config_<name>` path the production code reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configurationFilePath(folder: string, name: string): string {
///   return join(folder, 'configurations', `config_${name}`);
/// }
/// ```
pub fn configuration_file_path(
    folder: &Path,
    name: &str,
) -> PathBuf {
    // What:
    // `format!("{CONFIGURATION_FILE_PREFIX}{name}")` builds the owned file name `config_<name>`.
    // Why:
    // It is appended under the fixture's `configurations` folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileName = `config_${name}`;
    // ```
    let file_name: String = format!("{CONFIGURATION_FILE_PREFIX}{name}");
    return folder.join(CONFIGURATIONS_FOLDER_NAME).join(file_name);
}

/// What:
/// Writes a named configuration's properties file in a fixture configuration folder and returns its path.
/// `PathBuf` owns the returned path;
/// `&Path` would borrow the temporary join expression.
/// Why:
/// Many tests need one configuration file with stated account and region text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeConfiguration(folder: string, name: string, contents: string): string {
///   const path = configurationFilePath(folder, name);
///   writeFile(path, contents);
///   return path;
/// }
/// ```
pub fn write_configuration(
    folder: &Path,
    name: &str,
    contents: &str,
) -> PathBuf {
    // What:
    // `configuration_file_path(folder, name)` builds the owned path for this named configuration.
    // Why:
    // The same path is written and returned for the test to use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = configurationFilePath(folder, name);
    // ```
    let path: PathBuf = configuration_file_path(folder, name);
    write_file(&path, contents);
    return path;
}

/// What:
/// Makes an environment snapshot for this Unix machine with every variable unset.
/// `GoogleCloudEnvironment` owns the snapshot;
/// its default has `OperatingSystem::Unix` and no values.
/// Why:
/// Each test starts from a known empty environment and adds only the values it exercises.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unixEnvironment(): GoogleCloudEnvironment {
///   return { operatingSystem: 'unix' };
/// }
/// ```
pub fn unix_environment() -> GoogleCloudEnvironment {
    return GoogleCloudEnvironment::default();
}

/// What:
/// Makes an environment snapshot whose platform is Windows with every variable unset.
/// `GoogleCloudEnvironment` owns the snapshot;
/// its sibling `unix_environment()` sets the other platform.
/// Why:
/// The Windows folder rule is tested as data on this Linux machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsEnvironment(): GoogleCloudEnvironment {
///   return { operatingSystem: 'windows' };
/// }
/// ```
pub fn windows_environment() -> GoogleCloudEnvironment {
    // What:
    // `GoogleCloudEnvironment::default()` starts with all fields unset and the Unix platform.
    // The `..` struct-update syntax copies every other field from that default
    // while the listed `operating_system` field takes the Windows variant.
    // Why:
    // Only the platform field differs for this snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { ...defaultEnvironment(), operatingSystem: 'windows' };
    // ```
    return GoogleCloudEnvironment {
        operating_system: OperatingSystem::Windows,
        ..GoogleCloudEnvironment::default()
    };
}

/// What:
/// Turns a fixture path into owned text for an environment field.
/// `String` owns the path text;
/// its sibling `&str` would not outlive the environment snapshot.
/// Why:
/// The environment snapshot stores variables as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: string): string {
///   return path;
/// }
/// ```
pub fn path_text(path: &Path) -> String {
    return path.to_str().expect("fixture path is text").to_string();
}

/// What:
/// Points an environment snapshot's `CLOUDSDK_CONFIG` at a fixture folder.
/// Why:
/// Most fixture tests keep their configuration folder away from a real home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useConfigurationFolder(environment: GoogleCloudEnvironment, folder: string): void {
///   environment.cloudsdkConfig = folder;
/// }
/// ```
pub fn use_configuration_folder(
    environment: &mut GoogleCloudEnvironment,
    folder: &Path,
) {
    environment.cloudsdk_config = Some(path_text(folder));
}

/// What:
/// Makes a fixture file executable.
/// Why:
/// The installed-program lookup accepts only an executable `gcloud` on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeExecutable(path: string): void {
///   chmodSync(path, 0o755);
/// }
/// ```
pub fn make_executable(path: &Path) {
    // What:
    // `fs::Permissions::from_mode(EXECUTABLE_PERMISSIONS)` builds a permission value from Unix mode bits.
    // `fs::set_permissions(path, permissions)` applies it and returns `Result<(), io::Error>`.
    // `.expect(...)` ends the test if the change fails.
    // Why:
    // The production executable check reads these bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(path, 0o755);
    // ```
    fs::set_permissions(path, fs::Permissions::from_mode(EXECUTABLE_PERMISSIONS))
        .expect("make fixture executable");
}

/// What:
/// Writes a stand-in `gcloud` file at a path and marks it executable.
/// The file holds a placeholder byte and is never run;
/// tests only read its metadata.
/// Why:
/// The installation lookup finds the properties file through an executable named `gcloud` on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStandInGcloudProgram(path: string): void {
///   writeFile(path, '');
///   chmodSync(path, 0o755);
/// }
/// ```
pub fn write_stand_in_gcloud_program(path: &Path) {
    write_file(path, "");
    make_executable(path);
}

/// What:
/// Resolves the account and region for one fixture environment.
/// `GoogleCloudAccountAndRegion` owns the returned values.
/// Why:
/// Tests assert on the resolver's full result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolve(environment: GoogleCloudEnvironment): GoogleCloudAccountAndRegion {
///   return resolveGoogleCloudAccountAndRegion(environment);
/// }
/// ```
pub fn resolve(environment: &GoogleCloudEnvironment) -> GoogleCloudAccountAndRegion {
    return resolve_google_cloud_account_and_region(environment);
}

/// What:
/// The contents of a configuration file that sets one account and one region.
/// `String` owns the built text;
/// its sibling `&str` could not be formatted from two inputs.
/// Why:
/// Most record cases start from a file with both properties set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configurationText(account: string, region: string): string {
///   return `[core]\naccount = ${account}\n[compute]\nregion = ${region}\n`;
/// }
/// ```
pub fn configuration_text(
    account: &str,
    region: &str,
) -> String {
    // What:
    // `format!` fills the two borrowed texts into one owned section-and-key text.
    // Why:
    // `gcloud` properties files place `account` in `[core]` and `region` in `[compute]`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `[core]\naccount = ${account}\n[compute]\nregion = ${region}\n`;
    // ```
    return format!("[core]\naccount = {account}\n[compute]\nregion = {region}\n");
}
