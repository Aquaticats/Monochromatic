//! What:
//!  Materializes the disposable repository-shaped mirror for concurrent image cases.
//! Why:
//!  Snapshot copying,
//!  Containerfile hashing and lock lookup need real files in a disposable tree,
//!  while sample Rust and manifest bytes stay in `.fixture` files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // materializeFixtureTree(root); copy inputs; create bin symlinks and standin dir;
//! ```

/// Import filesystem helpers for tree creation.
use std::fs;
/// Import Unix symlink creation for the stand-in program names.
use std::os::unix::fs::symlink;
/// Import path types for fixture and disposable roots.
use std::path::{
    Path,
    PathBuf,
};
/// Import the owning temporary directory guard.
use tempfile::TempDir;

/// The committed fixture directory of the concurrent image group.
///
/// What:
///  points at `fixtures/concurrent-image` below the crate manifest directory.
/// Why:
///  nextest can run from any working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, '../fixtures/concurrent-image')
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/concurrent-image");
}

/// Create one disposable case root under the package target directory.
///
/// What:
///  creates the shared test parent and one unique child prefix;
///  its sibling `tempfile::tempdir()` would use `/tmp`,
///  which this repository forbids.
/// Why:
///  every captured case runs in an isolated folder that drops after the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(packageTarget, 'concurrent-image-tests', prefix));
/// ```
pub fn create_case_root(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("concurrent-image-tests");
    fs::create_dir_all(base.as_path()).expect("concurrent image scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("case root is created under the package target");
}

/// Copy a directory tree iteratively into `target`.
///
/// What:
///  copies every regular file and creates directories,
///  stripping one trailing `.fixture` suffix from file names;
///  its sibling recursive walk could grow the stack on a deep tree.
/// Why:
///  sample Rust and manifest files keep their bytes under `.fixture` names in the corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cp(source, target, { recursive: true });
/// ```
fn copy_fixture_tree(
    source: &Path,
    target: &Path,
) {
    let mut pending: Vec<(PathBuf, PathBuf)> = vec![(source.to_path_buf(), target.to_path_buf())];
    while let Some((from_directory, to_directory)) = pending.pop() {
        fs::create_dir_all(to_directory.as_path()).expect("fixture directory is created");
        let entries =
            fs::read_dir(from_directory.as_path()).expect("fixture directory is readable");
        for entry_result in entries {
            let entry = entry_result.expect("fixture entry is readable");
            let from_path: PathBuf = entry.path();
            let original_name: String = entry.file_name().to_string_lossy().into_owned();
            let target_name: String = match original_name.strip_suffix(".fixture") {
                Some(stripped) => String::from(stripped),
                None => original_name,
            };
            let to_path: PathBuf = to_directory.join(target_name);
            let metadata: fs::Metadata =
                fs::symlink_metadata(from_path.as_path()).expect("fixture metadata is readable");
            if metadata.file_type().is_dir() {
                pending.push((from_path, to_path));
            } else {
                fs::copy(from_path.as_path(), to_path.as_path())
                    .expect("fixture file is copied to the mirror");
            }
        }
    }
}

/// Copy one named input fixture file into its mirror path.
///
/// What:
///  copies bytes from `fixtures/concurrent-image/inputs/<source>` to `<root>/<destination>`,
///  creating parent directories.
/// Why:
///  the captured Containerfiles,
///  locks and download program must keep their captured bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyFileSync(join(inputs, source), join(root, destination));
/// ```
fn copy_input(
    root: &Path,
    source: &str,
    destination: &str,
) {
    let from_path: PathBuf = fixture_root().join("inputs").join(source);
    let to_path: PathBuf = root.join(destination);
    if let Some(parent) = to_path.parent() {
        fs::create_dir_all(parent).expect("input parent directory is created");
    }
    fs::copy(from_path.as_path(), to_path.as_path())
        .expect("input fixture is copied to the mirror");
}

/// Materialize the repository-shaped mirror one case runs against.
///
/// What:
///  copies the workspace fixture tree and captured input files,
///  creates the scratch base and temporary directories,
///  creates a placeholder resolver path and links `node`,
///  `podman` and `cargo` to the native stand-in binary.
/// Why:
///  the real runner and its stand-in programs see a checkout layout without host state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // copy workspace fixture tree; copy inputs; mkdir dirs; symlink node, podman, cargo to standin
/// ```
pub fn materialize_mirror(root: &Path) {
    copy_fixture_tree(fixture_root().join("workspace").as_path(), root);
    crate::recorded_wrapper_crates::declare_recorded_crates(&root.join("package"));
    copy_input(root, "chromapm.lock.json", "chromapm.lock.json");
    copy_input(
        root,
        "browserslist-data.lock.json",
        "browserslist-data.lock.json",
    );
    copy_input(
        root,
        "native-test-base/browserslist-data-download.py",
        "package/git-policy/cli/native-test-base/browserslist-data-download.py",
    );
    copy_input(
        root,
        "native-test-base.Containerfile",
        "package/git-policy/cli/native-test-base.Containerfile",
    );
    copy_input(
        root,
        "e2e/concurrent-commits.Containerfile",
        "package/git-policy/cli/e2e/concurrent-commits.Containerfile",
    );
    let directories: [&str; 8] = [
        "bin",
        "home",
        "runtime",
        "tmp",
        "standin",
        "package/caught-value/core",
        "package/git-policy/cli/node_modules/.monochromatic",
        "package/test-harness/core-matrix/src/bin",
    ];
    for directory in directories {
        fs::create_dir_all(root.join(directory)).expect("mirror directory is created");
    }
    fs::write(
        root.join("package/test-harness/core-matrix/src/bin/cachyos-image.ts"),
        "// fixture resolver\n",
    )
    .expect("resolver placeholder is written");
    let stand_in_path: PathBuf =
        PathBuf::from(env!("CARGO_BIN_EXE_concurrent_image_program_stand_in"));
    for name in ["node", "podman", "cargo"] {
        symlink(stand_in_path.as_path(), root.join("bin").join(name))
            .expect("stand-in program link is created");
    }
}

/// Write the scripted stand-in responses for one case.
///
/// What:
///  serializes `input.standInResponses` into `standin/responses.json`.
/// Why:
///  the native stand-in reads its role queues from that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(standinDir, 'responses.json'), JSON.stringify(responses));
/// ```
pub fn write_responses(
    root: &Path,
    responses: &serde_json::Value,
) {
    let encoded: Vec<u8> =
        serde_json::to_vec(responses).expect("stand-in responses serialize as JSON");
    fs::write(root.join("standin/responses.json"), encoded)
        .expect("stand-in response file is written");
}
