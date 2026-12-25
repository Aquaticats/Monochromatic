#![allow(dead_code)]
//! What:
//! Shared fixtures for the tests of the C,
//! Gradle,
//! Terraform and package version readers:
//! disposable folders under the build folder,
//! stand-in commands in a fixture's own folder,
//! and environment snapshots that never read this process's real variables.
//! Why:
//! No test may read the real toolchains or home folder,
//! and no test may write under `/tmp`.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// The mode given to every stand-in command,
/// so the fixture does not lean on the process umask.
const STAND_IN_PROGRAM_MODE: u32 = 0o755;

/// A counter keeping two fixtures made in the same nanosecond apart.
static FIXTURE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// The scratch root beside the build output,
/// never the system temporary directory.
pub fn scratch_root() -> PathBuf {
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-scratch");
    fs::create_dir_all(&root).expect("make scratch root");
    return root;
}

/// One disposable scratch folder with its own stand-in program folder.
pub struct ScratchFolder {
    path: PathBuf,
    bin: PathBuf,
}

impl ScratchFolder {
    /// Makes a fresh scratch folder with an empty `bin` folder for stand-in commands.
    pub fn new() -> ScratchFolder {
        let counter: u64 = FIXTURE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let time_number: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let name: String = format!("run-{}-{time_number}-{counter}", std::process::id());
        let path: PathBuf = scratch_root().join(name);
        let bin: PathBuf = path.join("bin");
        fs::create_dir_all(&bin).expect("make fixture bin folder");
        return ScratchFolder {
            path,
            bin,
        };
    }

    /// The root of this disposable folder.
    pub fn path(&self) -> &Path {
        return &self.path;
    }

    /// The folder the stand-in commands live in.
    pub fn bin(&self) -> &Path {
        return &self.bin;
    }

    /// Makes a folder below the scratch root and returns its path.
    pub fn dir(
        &self,
        relative: &str,
    ) -> PathBuf {
        let folder: PathBuf = self.path.join(relative);
        fs::create_dir_all(&folder).expect("make test folder");
        return folder;
    }

    /// Writes a text file,
    /// making its parent folders first.
    pub fn write_file(
        &self,
        relative: &str,
        content: &str,
    ) -> PathBuf {
        let path: PathBuf = self.path.join(relative);
        write_file(&path, content);
        return path;
    }

    /// Writes an executable stand-in command named `name` in the fixture's `bin` folder.
    pub fn write_stand_in(
        &self,
        name: &str,
        body: &str,
    ) -> PathBuf {
        let path: PathBuf = self.bin.join(name);
        write_file(&path, &format!("#!/bin/sh\n{body}"));
        fs::set_permissions(&path, fs::Permissions::from_mode(STAND_IN_PROGRAM_MODE))
            .expect("mark stand-in executable");
        return path;
    }

    /// Builds an environment snapshot whose `PATH` is only this fixture's `bin` folder.
    pub fn machine_with_bin(&self) -> MachineThePromptRunsOn {
        let path_text: String = self.bin.to_string_lossy().to_string();
        return machine_with_variables(&[("PATH", path_text.as_str())]);
    }

    /// Builds an environment snapshot whose `PATH` is only this fixture's `bin` folder plus extra variables.
    pub fn machine_with_bin_and(
        &self,
        extra: &[(&str, &str)],
    ) -> MachineThePromptRunsOn {
        let path_text: String = self.bin.to_string_lossy().to_string();
        let mut variables: Vec<(&str, &str)> = vec![("PATH", path_text.as_str())];
        variables.extend_from_slice(extra);
        return machine_with_variables(&variables);
    }
}

impl Drop for ScratchFolder {
    /// Removes the disposable folder when the test ends.
    fn drop(&mut self) {
        if let Err(_error) = fs::remove_dir_all(&self.path) {
            // A failed cleanup leaves only a folder under the build folder.
        }
    }
}

/// Builds a machine view with the scratch root and the given variables.
pub fn machine_with_variables(variables: &[(&str, &str)]) -> MachineThePromptRunsOn {
    let mut environment: BTreeMap<OsString, OsString> = BTreeMap::new();
    for (name, value) in variables {
        environment.insert(OsString::from(*name), OsString::from(*value));
    }
    return MachineThePromptRunsOn {
        root: scratch_root(),
        environment,
    };
}

/// Writes a text file,
/// making its parent folders first.
pub fn write_file(
    path: &Path,
    content: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("make parent folder");
    }
    fs::write(path, content).expect("write test file");
}

/// Writes bytes as a file,
/// making its parent folders first.
pub fn write_bytes(
    path: &Path,
    content: &[u8],
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("make parent folder");
    }
    fs::write(path, content).expect("write test bytes");
}

/// A cancellation switch and a time limit a test's reader call uses.
pub fn fresh_cancellation(timeout_millis: u64) -> (ChildCancellation, Duration) {
    return (
        ChildCancellation::new(),
        Duration::from_millis(timeout_millis),
    );
}
