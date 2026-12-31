//! What:
//! A real build of a tiny workspace through the shadow,
//! with disposable homes,
//! and the name Cargo gave its build folder.
//! Why:
//! The cleanup computes Cargo's folder names itself,
//! and only the real Cargo can say whether it computes them right.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('the record names the folder Cargo made', () => { /* ... */ })
//! ```

use monochromatic_empty_home as _;

/// The built program and the scratch folder,
/// also where this build is replayed on another machine.
mod paths_of_a_replayed_build;

/// The two paths of the module above.
use paths_of_a_replayed_build::{
    built_executable,
    scratch_root,
};
/// Files and paths.
use std::path::{
    Path,
    PathBuf,
};
/// Starting a program.
use std::process::Command;

/// The folder names inside `folder`.
fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(folder).expect("read the folder") {
        names.push(
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .to_string(),
        );
    }
    return names;
}

#[test]
fn a_folder_cargo_named_is_known_after_a_real_build() {
    let scratch: tempfile::TempDir = tempfile::tempdir_in(scratch_root()).expect("scratch");
    let top: PathBuf = std::fs::canonicalize(scratch.path()).expect("canonical");
    let workspace: PathBuf = top.join("tiny");
    let cargo_home: PathBuf = top.join("cargo-home");
    let base: PathBuf = top.join("build");
    let path_folder: PathBuf = top.join("path");
    let state_home: PathBuf = top.join("state");
    for folder in [&workspace.join("src"), &cargo_home, &path_folder] {
        std::fs::create_dir_all(folder).expect("folder");
    }
    std::fs::write(
        workspace.join("Cargo.toml"),
        "[package]\nname = \"tiny\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[workspace]\n",
    )
    .expect("manifest");
    std::fs::write(workspace.join("src/lib.rs"), "").expect("source");
    // What:
    // the same setting stands in `CARGO_HOME` and in the workspace's own `.cargo` folder.
    // Why:
    // the shadow reads the one in `CARGO_HOME`.
    // Cargo prefers the configuration of every folder above the workspace to that one,
    // and this scratch folder can lie below the home of the person who runs the tests,
    // whose own setting then sent the build into their real build folder.
    // The workspace's own file is the nearest one, so Cargo prefers it to all others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of [cargoHome, join(workspace, '.cargo')]) writeFileSync(join(folder, 'config.toml'), setting);
    // ```
    let setting: String = format!(
        "[build]\nbuild-dir = \"{}/{{workspace-path-hash}}\"\n",
        base.display()
    );
    let own_configuration: PathBuf = workspace.join(".cargo");
    std::fs::create_dir_all(&own_configuration).expect("the workspace's configuration folder");
    for folder in [&cargo_home, &own_configuration] {
        std::fs::write(folder.join("config.toml"), &setting).expect("configuration");
    }
    std::os::unix::fs::symlink(built_executable(), path_folder.join("cargo"))
        .expect("the shadow as cargo");
    // `env!("CARGO")` is the toolchain's own cargo, so its folder holds `rustc` too and no rustup is asked.
    let toolchain: PathBuf = Path::new(env!("CARGO"))
        .parent()
        .expect("folder")
        .to_path_buf();
    let path: String = format!("{}:{}:/usr/bin", path_folder.display(), toolchain.display());
    let status = Command::new(path_folder.join("cargo"))
        .args(["build", "--offline"])
        .current_dir(&workspace)
        .env_clear()
        .env("PATH", &path)
        .env("HOME", &top)
        .env("CARGO_HOME", &cargo_home)
        .env("XDG_STATE_HOME", &state_home)
        .status()
        .expect("start the shadow");
    assert!(status.success(), "the build of the tiny workspace");
    let shards: Vec<String> = names_in(&base);
    assert_eq!(shards.len(), 1, "one workspace made one folder: {shards:?}");
    let keys: Vec<String> = names_in(&base.join(&shards[0]));
    assert_eq!(keys.len(), 1, "one workspace made one folder: {keys:?}");
    let record: PathBuf = state_home
        .join("cargo-shadow/lean-cargo-folder-workspaces")
        .join(format!("{}{}", shards[0], keys[0]));
    // A second line names a checkout when the scratch folder lies inside one.
    let text: String =
        std::fs::read_to_string(&record).expect("the record of the folder Cargo made");
    assert_eq!(text.lines().next(), workspace.join("Cargo.toml").to_str());
}
