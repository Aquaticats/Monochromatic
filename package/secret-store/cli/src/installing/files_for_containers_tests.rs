//! What:
//! The files that the installation makes for containers and builds.
//! Why:
//! They belong to the installation and go away with the uninstallation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('files for containers', () => {});
//! ```

/// What:
/// Files,
/// links and permissions.
/// Why:
/// The tests look at all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstatSync, readFileSync, readlinkSync } from 'node:fs';
/// ```
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// JSON values.
/// Why:
/// The hook file is read as Podman reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse.
/// ```
use serde_json::Value;

/// What:
/// A folder for one test that is deleted when it ends.
/// Why:
/// The installation of this computer is not touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The functions under test.
/// Why:
/// Each test writes and removes the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeFilesForContainers, writeFilesForContainers } from './files_for_containers.ts';
/// ```
use super::{
    remove_files_for_containers,
    write_files_for_containers,
};

/// What:
/// The path of the build step runtime.
/// Why:
/// `podman-shadow` looks for this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUNTIME_FOR_BUILDS } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::RUNTIME_FOR_BUILDS;

/// The runtime name is the one `podman-shadow` looks for.
#[test]
fn the_build_step_runtime_has_the_path_podman_shadow_looks_for() {
    assert_eq!(
        RUNTIME_FOR_BUILDS,
        "/usr/local/lib/secret-store/crun-for-a-step-of-a-build"
    );
}

/// The folder of the build link is taken away when nothing else is in it.
#[test]
fn the_folder_of_the_build_link_goes_when_empty() {
    let base: PathBuf = fixture("files-for-containers-link-folder");
    let hooks: PathBuf = base.join("share/secret-store/oci-hooks");
    let link_folder: PathBuf = base.join("lib/secret-store");
    let link: PathBuf = link_folder.join("crun-for-a-step-of-a-build");
    let command: PathBuf = base.join("bin/secret");
    write_files_for_containers(&hooks, &link, &command).expect("can be written");
    remove_files_for_containers(&hooks, &link).expect("can be removed");
    assert!(!link.exists());
    assert!(!link_folder.exists());
    assert!(base.join("lib").is_dir(), "the folder around it stays");
    let kept: PathBuf = base.join("lib/secret-store");
    fs::create_dir_all(&kept).expect("makes folders");
    fs::write(kept.join("another-file"), b"keep").expect("writes");
    let kept_link: PathBuf = kept.join("crun-for-a-step-of-a-build");
    write_files_for_containers(&hooks, &kept_link, &command).expect("can be written");
    remove_files_for_containers(&hooks, &kept_link).expect("can be removed");
    assert!(kept.is_dir(), "a folder with another file stays");
}

/// The hook names the command and the hidden stage,
/// the link points to the command,
/// and both go away again.
#[test]
fn the_hook_and_the_link_are_written_and_taken_away() {
    let base: PathBuf = fixture("files-for-containers");
    let hooks: PathBuf = base.join("share/secret-store/oci-hooks");
    let link: PathBuf = base.join("libexec/secret-store-for-builds");
    let command: PathBuf = base.join("bin/secret");
    write_files_for_containers(&hooks, &link, &command).expect("can be written");
    let hook_path: PathBuf = hooks.join("secret-store.json");
    let hook: Value =
        serde_json::from_slice(&fs::read(&hook_path).expect("exists")).expect("is JSON");
    assert_eq!(hook["version"], "1.0.0");
    let stages: Value = serde_json::from_str("[\"precreate\"]").expect("is JSON");
    assert_eq!(hook["stages"], stages);
    assert_eq!(hook["when"]["always"], true);
    assert_eq!(hook["hook"]["path"], command.display().to_string());
    let args: Value = serde_json::from_str("[\"secret\", \"precreate\"]").expect("is JSON");
    assert_eq!(hook["hook"]["args"], args);
    assert_eq!(
        fs::metadata(&hook_path)
            .expect("exists")
            .permissions()
            .mode()
            & 0o777,
        0o644
    );
    assert_eq!(
        fs::metadata(&hooks).expect("exists").permissions().mode() & 0o777,
        0o755
    );
    let metadata = fs::symlink_metadata(&link).expect("exists");
    assert!(metadata.file_type().is_symlink());
    assert_eq!(fs::read_link(&link).expect("is a link"), command);
    write_files_for_containers(&hooks, &link, &command).expect("can be written again");
    remove_files_for_containers(&hooks, &link).expect("can be removed");
    assert!(!Path::new(&hooks).exists());
    assert!(!Path::new(&link).exists());
    let parent: PathBuf = base.join("share/secret-store");
    assert!(!parent.exists());
}
