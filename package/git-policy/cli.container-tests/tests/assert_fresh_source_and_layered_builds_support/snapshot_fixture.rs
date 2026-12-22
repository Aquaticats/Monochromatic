//! What:
//!  Materializes a minimal repository tree the gate source snapshot can copy,
//!  runs the Rust source snapshot copy and checks the planning data resolves from the crate three parents up.
//! Why:
//!  the planning file lands below `image-root`,
//!  which the Containerfile copies to `/work`,
//!  so a `source_guard` check running in `image-root/package/git-policy/cli` reaches it through `../../../`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const crate = join(context, imageRootDirectory, 'package', 'git-policy/cli');
//! // expect(resolve(crate, '..', '..', '..', planningDataName)).toBe(join(context, imageRootDirectory, planningDataName));
//! ```

/// Import the disposable scratch owner.
///
/// What:
///     `CargoScratch` owns the disposable folder tree;
///     its sibling `cargo_environment` builds Cargo variables this control does not need.
/// Why:
///     the snapshot control needs one folder under the build directory removed when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await using scratch = await mkdtempDisposable(...);
/// ```
use super::cargo_scratch::CargoScratch;

/// Import the wrapper entry table and image root constant.
///
/// What:
///     `CRATE_ENTRIES` lists every crate entry the wrapper snapshot copies;
///     `IMAGE_ROOT_DIRECTORY` is the stage directory mirroring `/work`;
///     `SUBJECT_CRATE` names the tested crate directory.
/// Why:
///     the disposable tree must hold every entry the snapshot expects to copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { crateEntryNames, imageRootDirectory } from './native-wrapper-snapshot.ts';
/// ```
use git_policy_cli_container_tests::container_image_containerfile::{
    IMAGE_ROOT_DIRECTORY,
    SUBJECT_CRATE,
};
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;

/// Import the settings file name the source snapshot copies.
///
/// What:
///     `CURRENT_SETTINGS_FILE` is the repository settings name the lookup returns when present;
///     its sibling `EARLIER_SETTINGS_FILE` is only used when the current name is absent.
/// Why:
///     the snapshot copies whichever settings name the repository root holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { CURRENT_SETTINGS_FILE } from './native-test-settings-file.ts';
/// ```
use git_policy_cli_container_tests::container_image_settings_file::CURRENT_SETTINGS_FILE;

/// Import the ported source snapshot copy and planning data path.
///
/// What:
///     `copy_source_snapshot` copies the wrapper tree plus clippy,
///     settings and planning data;
///     `PLANNING_DATA_NAME` is the planning file's repository-relative path.
/// Why:
///     this control calls the Rust port rather than reimplementing snapshot copying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { copySourceSnapshot } from './native-test-snapshot.ts';
/// ```
use git_policy_cli_container_tests::source_snapshot_test_tree::{
    copy_source_snapshot,
    PLANNING_DATA_NAME,
};

/// Import file system calls for the fixture files.
///
/// What:
///     `fs::create_dir_all` and `fs::write` build the minimal fixture tree;
///     its sibling `fs::copy` would copy committed files.
/// Why:
///     the minimal fixture tree and root files are written fresh in each control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await mkdir(path, { recursive: true }); await writeFile(path, text);
/// ```
use std::fs;

/// Import path types.
///
/// What:
///     `Path` borrows fixture paths and `PathBuf` owns joined paths;
///     their sibling `String` would lose path joining.
/// Why:
///     crate directories and the planning data path are joined from the scratch root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const copiedToWork = join(context, imageRootDirectory, planningDataName);
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `DIRECTORY_ENTRIES` names wrapper crate entries that are directories rather than files.
/// Why:
///  each entry in the snapshot table must exist with the right kind for the recursive copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directoryNames = ['.config', 'e2e', 'layout-allow-list', 'src', 'fixtures', 'data'];
/// ```
const DIRECTORY_ENTRIES: &[&str] = &[
    ".config",
    "e2e",
    "layout-allow-list",
    "layout-placement",
    "src",
    "fixtures",
    "data",
];

/// What:
///  `write_fixture_file` creates parent folders and writes one small fixture file.
/// Why:
///  the snapshot copy reads every expected entry and fails when one is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeFixtureFile(path, text) { await mkdir(dirname(path), { recursive: true }); await writeFile(path, text); }
/// ```
fn write_fixture_file(
    path: &Path,
    text: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("snapshot fixture file parent exists");
    }
    fs::write(path, text).expect("snapshot fixture file is written");
}

/// What:
///  `materialize_snapshot_repository` writes one minimal entry for every wrapper crate path
///  plus the three repository root files the source snapshot copies.
/// Why:
///  the portable copy then runs over a disposable tree rather than this checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const crate of crateEntryNames) for (const name of crate.names) {
///   const path = join(root, 'package', crate, name);
///   if (isDirectory(name)) mkdir(path) else writeFile(path, 'fixture\n');
/// }
/// writeFile(join(root, 'clippy.toml'), '# root clippy\n');
/// writeFile(join(root, CURRENT_SETTINGS_FILE), '{}\n');
/// writeFile(join(root, PLANNING_DATA_NAME), '{ "groups": [] }\n');
/// ```
fn materialize_snapshot_repository(root: &Path) {
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            // `entry_path` is the disposable path for one copied crate entry.
            let entry_path: PathBuf = root
                .join("package")
                .join(crate_entries.crate_folder)
                .join(name);
            if DIRECTORY_ENTRIES.contains(name) {
                fs::create_dir_all(entry_path.as_path())
                    .expect("snapshot fixture directory entry exists");
                write_fixture_file(&entry_path.join("inside.txt"), "fixture\n");
            } else {
                write_fixture_file(entry_path.as_path(), "fixture\n");
            }
        }
    }
    write_fixture_file(&root.join("clippy.toml"), "# root clippy\n");
    write_fixture_file(&root.join(CURRENT_SETTINGS_FILE), "{}\n");
    write_fixture_file(&root.join(PLANNING_DATA_NAME), "{ \"groups\": [] }\n");
}

/// What:
///  `assert_source_snapshot_planning_data_resolves_three_parents_up` copies the source snapshot,
///  asserts the planning file landed under `image-root` and absent at the context root,
///  and resolves it through the three parent steps a crate check uses.
/// Why:
///  the Containerfile copies `image-root` to `/work` and each package below it,
///  so a crate at `/work/package/git-policy/cli` must find `/work/doc/planning/...` through `../../../`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(existsSync(join(context, imageRootDirectory, planningDataName))).toBe(true);
/// expect(resolve(crate, '..', '..', '..', planningDataName)).toBe(join(context, imageRootDirectory, planningDataName));
/// expect(existsSync(join(context, planningDataName))).toBe(false);
/// ```
pub fn assert_source_snapshot_planning_data_resolves_three_parents(scratch: &CargoScratch) {
    // `root` is the disposable repository-like source tree.
    let root: PathBuf = scratch.root.join("snapshot-repository");
    materialize_snapshot_repository(root.as_path());
    // `context` is the build context receiving the copied snapshot.
    let context: PathBuf = root.join("context");
    // `package_root` is the disposable tree's package folder the wrapper entries come from.
    let package_root: PathBuf = root.join("package");
    // `working_directory` is the subject crate folder root entries resolve three parents from.
    let working_directory: PathBuf = package_root.join(SUBJECT_CRATE);
    let result = copy_source_snapshot(
        package_root.as_path(),
        root.as_path(),
        working_directory.as_path(),
        context.as_path(),
    );
    assert!(result.is_ok(), "source snapshot copy fails: {result:?}");
    // `copied_to_work` is where a check under the image's `/work` resolves the planning file.
    let copied_to_work: PathBuf = context.join(IMAGE_ROOT_DIRECTORY).join(PLANNING_DATA_NAME);
    assert!(
        copied_to_work.is_file(),
        "planning data must land under image-root: {}",
        copied_to_work.display()
    );
    // `at_context_root` must stay absent because the Containerfile copies only image-root.
    let at_context_root: PathBuf = context.join(PLANNING_DATA_NAME);
    assert!(
        !at_context_root.exists(),
        "planning data must not stay at the context root: {}",
        at_context_root.display()
    );
    // `crate_directory` is the copied crate folder inside the image tree.
    let crate_directory: PathBuf = context
        .join(IMAGE_ROOT_DIRECTORY)
        .join("package")
        .join(SUBJECT_CRATE);
    // `work_root` is the image's `/work` directory, reached by three parent steps from the crate.
    let work_root: PathBuf = crate_directory
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .expect("the crate directory has three parent steps to the image root")
        .to_path_buf();
    assert_eq!(work_root, context.join(IMAGE_ROOT_DIRECTORY));
    // `resolved_from_crate` is the path a source check reads at run time.
    let resolved_from_crate: PathBuf = work_root.join(PLANNING_DATA_NAME);
    assert_eq!(resolved_from_crate, copied_to_work);
    assert!(
        resolved_from_crate.is_file(),
        "resolved planning path holds a file: {}",
        resolved_from_crate.display()
    );
}
