//! Materialize the minimal package tree the snapshot copy reads.

use crate::capture::{
    SAMPLE_MANIFEST_FIXTURE,
    SAMPLE_RUST_FIXTURE,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Create the minimal package tree the snapshot copy reads.
pub fn materialize_package_root(case_root: &Path) -> PathBuf {
    let package: PathBuf = case_root.join("package");
    let crates: [&str; 12] = [
        "disposable-test-folders/core-rust",
        "git-policy/cli",
        "jsonc-edit/core-rust",
        "dependent-version-bump-check/core-rust",
        "parallel-work-within-a-budget/core-rust",
        "starting-and-watching-programs/core-rust",
        "fix-packages-after-copying-a-folder/core-rust",
        "catalog-specifier/core-rust",
        "forbidden-strings/cli",
        "forbidden-strings/core",
        "linter/monochromatic-lint",
        "zfs/request-to-openzfs-kernel-device",
    ];
    let directories: [&str; 7] = [
        "src",
        "e2e",
        "fixtures",
        "data",
        "layout-allow-list",
        "layout-placement",
        ".config",
    ];
    let files: [&str; 6] = [
        "Cargo.toml",
        "Cargo.lock",
        "README.md",
        "SPEC.md",
        "clippy.toml",
        "build.rs",
    ];
    fs::create_dir_all(package.as_path()).expect("sample package root is made");
    for crate_name in crates {
        let crate_folder: PathBuf = package.join(crate_name);
        for directory in directories {
            fs::create_dir_all(crate_folder.join(directory))
                .expect("sample package directory is made");
        }
        for file in files {
            let content: &str = if file == "Cargo.toml" {
                SAMPLE_MANIFEST_FIXTURE
            } else {
                "sample\n"
            };
            fs::write(crate_folder.join(file).as_path(), content.as_bytes())
                .expect("sample package file is written");
        }
        fs::write(
            crate_folder.join("src").join("sample_library.rs").as_path(),
            SAMPLE_RUST_FIXTURE.as_bytes(),
        )
        .expect("sample Rust source is written");
    }
    return package;
}
