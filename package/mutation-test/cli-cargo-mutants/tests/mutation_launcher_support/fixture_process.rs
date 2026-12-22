//! What:
//!  Disposable fixture trees and native stand-in installation for launcher tests.
//! Why:
//!  Tests run the real launcher executable with a private folder and copied native stand-ins,
//!  never the system temporary directory,
//!  real Podman or real systemd.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const root = await mkdtemp(join(packageRoot, 'target/test-fixtures/launcher-'));
//! ```

/// Import JSON values for fixture setup objects.
use serde_json::Value;
/// Import sorted maps for the fake image registry.
use std::collections::BTreeMap;
/// Import filesystem operations for fixture trees.
use std::fs;
/// Import Unix permission bits for executable stand-ins.
use std::os::unix::fs::PermissionsExt;
/// Import path types for fixture locations.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory owner.
use tempfile::TempDir;

/// What:
///  Create one disposable fixture directory under the package build directory.
/// Why:
///  Tests never use the system temporary directory and drop removes the whole tree.
pub fn disposable_root(prefix: &str) -> TempDir {
    // What: Build the shared fixture base under the package build directory.
    // Why: Fixture caches live in the build directory rather than /tmp.
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    // What: Create one fresh directory under that base.
    // Why: Concurrent tests get separate roots and cleanup is owned by the guard.
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("disposable fixture directory");
}

/// What:
///  Install the native stand-ins and empty fixture folders below one root.
/// Why:
///  The launcher invokes `podman` and `systemd-run` by name from its PATH.
pub fn install_stand_ins(root: &Path) -> std::io::Result<()> {
    // What: Create the bin, home, work and fake fixture folders.
    // Why: Every case uses the same fixed folder layout under its root.
    fs::create_dir_all(root.join("bin"))?;
    fs::create_dir_all(root.join("home"))?;
    fs::create_dir_all(root.join("work"))?;
    fs::create_dir_all(root.join("fake"))?;
    // What: Read the compiled native stand-in binary path.
    // Why: Copying it under both role names avoids Node or shell fixture programs.
    let helper: PathBuf = PathBuf::from(env!("CARGO_BIN_EXE_mutation_launcher_fixture"));
    // What: Copy the helper as the Podman stand-in.
    // Why: The launcher's image calls find this program first on PATH.
    let podman_path: PathBuf = root.join("bin").join("podman");
    fs::copy(helper.as_path(), podman_path.as_path())?;
    fs::set_permissions(podman_path.as_path(), fs::Permissions::from_mode(0o700))?;
    // What: Copy the helper as the systemd-run stand-in.
    // Why: The launcher's unit starts find this program first on PATH.
    let systemd_run_path: PathBuf = root.join("bin").join("systemd-run");
    fs::copy(helper.as_path(), systemd_run_path.as_path())?;
    fs::set_permissions(
        systemd_run_path.as_path(),
        fs::Permissions::from_mode(0o700),
    )?;
    return Ok(());
}

/// What:
///  Write the fake image registry from a fixture images object.
/// Why:
///  Podman inspections read this registry and tag calls update it.
pub fn write_images(
    root: &Path,
    images: &Value,
) -> std::io::Result<()> {
    // What: Read every reference and image ID into sorted order.
    // Why: BTreeMap serialization matches the captured compact sorted registry.
    let entries = images.as_object().expect("fixture images are an object");
    let mut registry: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    for (reference, image) in entries {
        registry.insert(
            String::from(reference.as_str()),
            String::from(image.as_str().expect("image ID is text")),
        );
    }
    // What: Serialize the registry as compact JSON.
    // Why: The stand-in reads the same compact object format the capture used.
    let text: String = serde_json::to_string(&registry).expect("image registry serializes");
    // What: Write the registry into the fake fixture folder.
    // Why: The Podman stand-in reads `images.json` from `FAKE_DIR`.
    return fs::write(root.join("fake").join("images.json"), text.as_bytes());
}

/// What:
///  Materialize fixture setup files and pre-created directories under one root.
/// Why:
///  Directory failure cases place a file where a directory would be created.
pub fn materialize_setup(
    root: &Path,
    input: &Value,
) -> std::io::Result<()> {
    // What: Read each setup file relative to the fixture root.
    // Why: Parent folders are created before the file content is written.
    if let Some(files) = input.get("files").and_then(Value::as_object) {
        for (relative, content) in files {
            // What: Build the target path under the disposable root.
            // Why: Fixture file paths are relative to that root.
            let target: PathBuf = root.join(relative.as_str());
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            // What: Write the captured file content bytes.
            // Why: Cases use a file where recursive mkdir expects a directory.
            let text: &str = content.as_str().expect("fixture file content is text");
            fs::write(target.as_path(), text.as_bytes())?;
        }
    }
    // What: Create every pre-existing directory named by the input.
    // Why: Existing log and temporary directories must stay directories after launch.
    if let Some(directories) = input.get("directories").and_then(Value::as_array) {
        for directory in directories {
            let relative: &str = directory.as_str().expect("fixture directory is text");
            fs::create_dir_all(root.join(relative))?;
        }
    }
    return Ok(());
}

/// What:
///  Describe a path as `directory`,
///  `file` or `missing`.
/// Why:
///  Fixture rows compare whether the launcher created log and temporary directories.
pub fn path_kind(path: &Path) -> &'static str {
    // What: Ask for metadata and classify the entry type.
    // Why: A missing path and a regular file must stay distinct from a directory.
    return match fs::metadata(path) {
        Ok(metadata) => {
            if metadata.is_dir() {
                "directory"
            } else {
                "file"
            }
        }
        Err(_) => "missing",
    };
}
