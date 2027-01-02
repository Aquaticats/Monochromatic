//! What:
//!     Reads the folder the repository's own recipe generator writes.
//! Why:
//!     The planned hand-in is this folder,
//!     so the reader and digest must take it as it is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // generated-folder.unit.test.ts
//! it('reads the generated monochromatic-dev-tools folder', async () => { ... });
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

mod support;

use monochromatic_machine_image_recipe::{
    Recipe,
    System,
    read_recipe,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use support::scratch;
use tempfile::TempDir;

/// What:
///     The repository root above this crate.
/// Why:
///     The generator and its lock are read from the checkout's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repoRoot = resolve(import.meta.dirname, '../../..');
/// ```
fn repository_root() -> PathBuf {
    let manifest_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    return manifest_folder
        .join("..")
        .join("..")
        .join("..")
        .canonicalize()
        .expect("the repository root resolves");
}

/// What:
///     Runs the repository's recipe generator into one folder.
/// Why:
///     The test must read the bytes the generator writes,
///     not a hand-written copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generateInto(out: string) { spawnSync('node', ['package/mvm/dev-tools-recipe/src/write-recipe.ts', '--out', out]); }
/// ```
fn generate_into(
    repository: &Path,
    out: &Path,
) {
    let script = repository
        .join("package")
        .join("mvm")
        .join("dev-tools-recipe")
        .join("src")
        .join("write-recipe.ts");
    let output = Command::new("node")
        .arg(script.as_os_str())
        .arg("--out")
        .arg(out.as_os_str())
        .current_dir(repository)
        .output()
        .expect("Node starts the recipe generator");
    assert!(
        output.status.success(),
        "the generator failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// What:
///     Reads the generated folder for Ubuntu and Windows and compares two runs.
/// Why:
///     The generated folder is the recipe this repository hands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads the generated folder and digests two runs alike', () => { ... });
/// ```
#[test]
fn reads_the_generated_folder_and_digests_two_runs_alike() {
    let repository = repository_root();
    let first: TempDir = scratch();
    let second: TempDir = scratch();
    generate_into(repository.as_path(), first.path());
    generate_into(repository.as_path(), second.path());
    let ubuntu: Recipe = read_recipe(first.path(), "monochromatic-dev-tools", Some("ubuntu"))
        .expect("the generated folder is a valid recipe");
    assert_eq!(ubuntu.system, System::Ubuntu);
    assert_eq!(ubuntu.base, "ubuntu");
    assert_eq!(ubuntu.script, "linux.sh");
    let mut paths: Vec<&str> = Vec::new();
    for file in &ubuntu.files {
        paths.push(file.path.as_str());
        assert!(
            !file.bytes.is_empty(),
            "generated file {} is empty",
            file.path
        );
    }
    paths.sort_unstable();
    assert_eq!(paths, vec!["linux.sh", "recipe.json", "windows.ps1"]);
    let again = read_recipe(second.path(), "monochromatic-dev-tools", Some("ubuntu"))
        .expect("the second generated folder is a valid recipe");
    assert_eq!(ubuntu.digest, again.digest);
    let windows = read_recipe(first.path(), "monochromatic-dev-tools", Some("windows"))
        .expect("the generated folder has a Windows target");
    assert_eq!(windows.system, System::Windows);
    assert_eq!(windows.base, "windows");
    assert_eq!(windows.script, "windows.ps1");
    assert_ne!(ubuntu.digest, windows.digest);
}
