//! What:
//!  The minimal package-shaped tree the snapshot push copies in tests.
//! Why:
//!  The run step copies fixed crate entries from the package folder,
//!  and a disposable tree keeps those copies small and deterministic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await mkdir(join(packageRoot, crate, name), { recursive: true });
//! ```

/// Import filesystem creation and file writing.
/// What:
///     `create_dir_all` makes each crate folder and `write` makes each empty
///     manifest or source marker file.
/// Why:
///     The snapshot copy expects every table entry to stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    create_dir_all,
    write,
};

/// Import path types.
/// What:
///     `Path` borrows the disposable package root and `PathBuf` owns each
///     entry path.
/// Why:
///     The tree builder joins the package root with each crate and entry name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The directories the minimal package-shaped snapshot tree holds per crate.
/// Why:
///  The shared snapshot copy expects those exact crate entries to exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SNAPSHOT_TREE = [ ... ];
/// ```
const SNAPSHOT_DIRECTORIES: [(&str, &[&str]); 12] = [
    (
        "git-policy/cli",
        &[
            ".config",
            "e2e",
            "layout-allow-list",
            "layout-placement",
            "src",
        ],
    ),
    ("disposable-test-folders/core-rust", &["src"]),
    ("jsonc-edit/core-rust", &["src", "fixtures"]),
    ("catalog-specifier/core-rust", &["src", "fixtures"]),
    ("dependent-version-bump-check/core-rust", &["src"]),
    ("parallel-work-within-a-budget/core-rust", &["src"]),
    ("starting-and-watching-programs/core-rust", &["src"]),
    ("fix-packages-after-copying-a-folder/core-rust", &["src"]),
    ("forbidden-strings/cli", &["src", "data"]),
    ("forbidden-strings/core", &["src"]),
    ("linter/monochromatic-lint", &["src"]),
    ("zfs/request-to-openzfs-kernel-device", &["src"]),
];

/// What:
///  The files the minimal package-shaped snapshot tree holds per crate.
/// Why:
///  The shared snapshot copy expects those exact crate files to exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SNAPSHOT_FILES = [ ... ];
/// ```
const SNAPSHOT_FILES: [(&str, &[&str]); 12] = [
    (
        "git-policy/cli",
        &[
            "Cargo.toml",
            "Cargo.lock",
            "README.md",
            "SPEC.md",
            "clippy.toml",
        ],
    ),
    (
        "disposable-test-folders/core-rust",
        &["Cargo.toml", "Cargo.lock", "README.md"],
    ),
    ("jsonc-edit/core-rust", &["Cargo.toml", "Cargo.lock"]),
    ("catalog-specifier/core-rust", &["Cargo.toml", "Cargo.lock"]),
    (
        "dependent-version-bump-check/core-rust",
        &["Cargo.toml", "Cargo.lock"],
    ),
    (
        "parallel-work-within-a-budget/core-rust",
        &["Cargo.toml", "Cargo.lock"],
    ),
    (
        "starting-and-watching-programs/core-rust",
        &["Cargo.toml", "Cargo.lock"],
    ),
    (
        "fix-packages-after-copying-a-folder/core-rust",
        &["Cargo.toml", "Cargo.lock"],
    ),
    (
        "forbidden-strings/cli",
        &["Cargo.toml", "Cargo.lock", "build.rs"],
    ),
    ("forbidden-strings/core", &["Cargo.toml", "Cargo.lock"]),
    ("linter/monochromatic-lint", &["Cargo.toml", "Cargo.lock"]),
    (
        "zfs/request-to-openzfs-kernel-device",
        &["Cargo.toml", "Cargo.lock"],
    ),
];

/// What:
///  Make the empty package-shaped tree the shared snapshot copy expects.
/// Why:
///  The snapshot copy's entry table is fixed,
///  and every entry must exist for the run case to reach its commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [crate, names] of SNAPSHOT_TREE) for (const name of names) mkdirSync(join(packageRoot, crate, name), { recursive: true });
/// ```
pub(super) fn create_minimal_package_root(package_root: &Path) {
    for (crate_name, directory_names) in SNAPSHOT_DIRECTORIES {
        for directory_name in directory_names {
            let folder: PathBuf = package_root.join(crate_name).join(directory_name);
            create_dir_all(folder.as_path()).expect("the minimal snapshot folder is made");
        }
    }
    for (crate_name, file_names) in SNAPSHOT_FILES {
        for file_name in file_names {
            let file: PathBuf = package_root.join(crate_name).join(file_name);
            write(file.as_path(), b"").expect("the minimal snapshot file is written");
        }
    }
}
