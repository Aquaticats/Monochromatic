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

// The fixture links workspace packages beside a copied generator path with Unix symlinks.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

mod support;

use monochromatic_machine_image_recipe::{
    Recipe,
    System,
    read_recipe,
};
use std::fs;
use std::os::unix::fs::symlink;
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
///     Links one workspace package where Node looks for a bare module name.
/// Why:
///     A checkout without `node_modules` still resolves the three packages the generator imports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkPackage(dev: string, name: string, packageFolder: string) { symlinkSync(packageFolder, join(dev, name)); }
/// ```
fn link_package(
    dev_folder: &Path,
    name: &str,
    package_folder: &Path,
) {
    symlink(package_folder, dev_folder.join(name)).expect("link a workspace package for Node");
}

/// What:
///     Makes a generator folder whose bare imports find the repository's workspace packages.
/// Why:
///     The test runs the real generator from a clean checkout without installing packages,
///     and Node strips types only outside a `node_modules` path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generatorScript(repository: string, workspace: string): string { ... }
/// ```
fn generator_script(
    repository: &Path,
    workspace: &Path,
) -> PathBuf {
    let generator = workspace.join("generator");
    let dev_folder = generator.join("node_modules").join("@monochromatic-dev");
    let generator_src = generator.join("src");
    fs::create_dir_all(dev_folder.as_path()).expect("make the generator module folder");
    fs::create_dir_all(generator_src.as_path()).expect("make the generator source folder");
    fs::write(
        generator.join("package.json").as_path(),
        b"{\"type\": \"module\"}\n",
    )
    .expect("write the generator package type");
    let source = repository
        .join("package")
        .join("mvm")
        .join("dev-tools-recipe")
        .join("src");
    let entries = fs::read_dir(source.as_path()).expect("list the generator source");
    for entry_result in entries {
        let entry = entry_result.expect("read a generator source entry");
        let file_type = entry.file_type().expect("read a generator source type");
        if file_type.is_file() {
            fs::copy(entry.path(), generator_src.join(entry.file_name()))
                .expect("copy one generator source file");
        }
    }
    link_package(
        dev_folder.as_path(),
        "shell-argument-core",
        repository
            .join("package")
            .join("shell-argument")
            .join("core")
            .as_path(),
    );
    link_package(
        dev_folder.as_path(),
        "mvm-machine-traces",
        repository
            .join("package")
            .join("mvm")
            .join("machine-traces")
            .as_path(),
    );
    link_package(
        dev_folder.as_path(),
        "caught-value-core",
        repository
            .join("package")
            .join("caught-value")
            .join("core")
            .as_path(),
    );
    return generator_src.join("write-recipe.ts");
}

/// What:
///     Runs the repository's recipe generator into one folder.
/// Why:
///     The test must read the bytes the generator writes,
///     not a hand-written copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generateInto(script: string, repository: string, out: string) { spawnSync('node', [script, '--root', repository, '--out', out]); }
/// ```
fn generate_into(
    script: &Path,
    repository: &Path,
    out: &Path,
) {
    let output = Command::new("node")
        .arg(script.as_os_str())
        .arg("--root")
        .arg(repository.as_os_str())
        .arg("--out")
        .arg(out.as_os_str())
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
    let workspace: TempDir = scratch();
    let script = generator_script(repository.as_path(), workspace.path());
    let first: TempDir = scratch();
    let second: TempDir = scratch();
    generate_into(script.as_path(), repository.as_path(), first.path());
    generate_into(script.as_path(), repository.as_path(), second.path());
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
