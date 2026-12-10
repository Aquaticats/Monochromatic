//! What:
//!  The published package holds no second copy of the tree under a `uses/` link.
//! Why:
//!  A `uses/` link is a folder-tree aid (`AGENTS.md`,
//!  rule `LYD`).
//!  `cargo package --list` follows every link and packs the files below it,
//!  so the links in `worktree_clone_mount/uses` alone add a second copy of the folders they name
//!  that the package already holds under their real paths.
//!  The crate is releasable (`package/crate-release/cli/releasable-crates.json`)
//!  and the release runs `cargo publish --dry-run`,
//!  so the cost would land on the next publish.
//!  `Cargo.toml` therefore says what stays out of the package,
//!  `exclude = ["**/uses", ...]`,
//!  and it says it with that key rather than with an `include` list,
//!  because an `include` list cannot keep cargo's walk out of a link:
//!  cargo answers "keep" for every directory before it asks the include matcher
//!  (`src/sources/path.rs`,
//!  `_list_files`,
//!  `if is_dir { return true; }` of cargo 1.102.0-nightly),
//!  so `!src/**/uses/**` in an `include` list keeps the copies out of the answer
//!  and leaves the walk to descend every link.
//!  Measured on the crate on 2026-12-10 after Round 9 wrote its 2,473 links:
//!  with that negation in `include`,
//!  no answer inside this control's 240 seconds;
//!  with `exclude = ["**/uses"]`,
//!  2,837 ms over 4,543 paths.
//!  A directory is asked of `exclude` first,
//!  so the link is never entered
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Cargo packaging facts that bear on the tree").
//!  This control reads the list cargo itself prints,
//!  so dropping the exclusion fails here rather than at a release,
//!  and its sibling reads the same list for the other half of the same claim:
//!  a package holds the crate's own sources and nothing else of this folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const listed = execFileSync('cargo', ['package', '--list', '--offline', '--locked', '--allow-dirty']);
//! expect(listed.split('\n').filter((path) => path.split('/').includes('uses'))).toEqual([]);
//! expect(listed.split('\n').filter((path) => !isASourceOrACrateRootFile(path))).toEqual([]);
//! ```

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// How long the one Cargo query of each control here is given.
/// Why 240 s:
///  before Round 9 wrote the `uses/` links,
///  three `cargo package --list --offline --locked --allow-dirty` runs of this crate took 1,201,
///  1,217 and 1,204 ms on the rented machine on 2026-12-08
/// (`cargo-bounds-measured-on-the-rented-machine-2026-12-08.log`),
///  and with the links and the `exclude` list the same query took 2,837 ms on 2026-12-10,
///  so this is more than 80 times the longest of them,
///  and it stands under the harness's own five minutes so a Cargo that never answers fails this control by name first.
const A_CARGO_RUN_IS_GIVEN_UP_AT: Duration = Duration::from_secs(240);

/// The paths cargo adds to a listing of this folder,
/// which no file of the folder holds.
/// Why they are here:
///  `Cargo.toml.orig` is the manifest cargo kept as it found it,
///  and `.cargo_vcs_info.json` is the commit it recorded,
///  so a listing that holds one of them holds what cargo added rather than what this folder keeps.
const THE_FILES_CARGO_WRITES: &[&str] = &["Cargo.toml.orig", ".cargo_vcs_info.json"];

/// The files the package keeps from the crate root.
/// Why they are here:
///  two controls read `clippy.toml` and `SPEC.md` from the crate root at run time,
/// so a packaged crate needs them in the archive,
///  and `README.md` is the readme this manifest names.
const THE_FILES_AT_THE_CRATE_ROOT: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "README.md",
    "clippy.toml",
    "SPEC.md",
];

/// What:
///  Whether one listed path is a source of the package or a file of the crate root or its licence folder.
/// Why:
///  `exclude` says what stays out,
///  so every path it does not name is packaged:
///  this is the half of the claim that says the folder's development files stay out.
fn is_a_source_or_a_crate_root_file(path: &str) -> bool {
    if THE_FILES_AT_THE_CRATE_ROOT.contains(&path) || THE_FILES_CARGO_WRITES.contains(&path) {
        return true;
    }
    // What:     `path.strip_prefix("LICENSES/")` asks for this path with the licence folder's name taken off
    //           its front. `Option<&str>` is the answer: `Some` with the rest of the path when it began with
    //           that folder, and `None` when it did not. `match` is how Rust reads the two cases apart
    //           without unwrapping. A `&str` is a borrowed slice of bytes, the sibling of the owned `String`.
    // Why:      Only the licence folder holds texts the release ships, and only a `.txt` standing directly in
    //           it: a subfolder of it and any other file are no licence text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = path.startsWith('LICENSES/') ? path.slice('LICENSES/'.length) : undefined;
    // const isLicenceText = rest !== undefined && !rest.includes('/') && rest.endsWith('.txt');
    // ```
    let licence_tail: bool = match path.strip_prefix("LICENSES/") {
        Some(name) => !name.contains('/') && name.ends_with(".txt"),
        None => false,
    };
    if licence_tail {
        return true;
    }
    return path.starts_with("src/");
}

/// The listed package paths that lie under a folder named `uses`,
/// which is where a `uses/` link's target lands in the archive.
fn uses_entries(listing: &str) -> Vec<String> {
    return listing
        .lines()
        .filter(|line| {
            return line.split('/').any(|segment| return segment == "uses");
        })
        .map(String::from)
        .collect();
}

/// What:
///  Every path `cargo package --list` prints for this crate,
///  which is what `cargo publish` would upload.
/// Why:
///   The list is cargo's own answer,
///  so the control fails on the package cargo would build rather than on this module's reading of `exclude`.
fn package_listing() -> Vec<String> {
    let manifest: std::path::PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let mut command: Command = Command::new("cargo");
    command
        .args([
            "package",
            "--list",
            "--offline",
            "--locked",
            "--allow-dirty",
            "--manifest-path",
        ])
        .arg(&manifest);
    // The list is cargo's own answer, waited for within `A_CARGO_RUN_IS_GIVEN_UP_AT`, so a Cargo that never answers fails
    //  this control by name instead of holding the suite.
    let output: std::process::Output = output_of_within_bound(&mut command, A_CARGO_RUN_IS_GIVEN_UP_AT)
        .expect("cargo runs within the bound this control gives it: the package list is the answer this control judges");
    assert!(
        output.status.success(),
        "cargo package --list failed for {}: {}",
        manifest.display(),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8(output.stdout)
        .expect("cargo prints UTF-8 paths")
        .lines()
        .map(String::from)
        .collect();
}

/// What:
///  The package cargo would publish holds no path under a `uses` folder,
///  and the list it was read from holds the crate's own sources.
/// Why:
///  A link packed below its name duplicates every source below the folder it names,
///  and an empty list would pass the first assertion without proving cargo answered.
#[test]
fn the_package_carries_no_copy_of_the_tree_under_a_uses_link() {
    let listed: Vec<String> = package_listing();
    assert!(
        listed.iter().any(|path| {
            return path == "src/lib.rs";
        }),
        "positive control: the list holds the crate's own sources, and it holds {} paths",
        listed.len()
    );
    let found: Vec<String> = uses_entries(listed.join("\n").as_str());
    assert!(
        found.is_empty(),
        "cargo would publish {} copies below a `uses/` link ({:?}); keep `**/uses` in Cargo.toml's exclude list",
        found.len(),
        found.first()
    );
}

/// What:
///  The package cargo would publish holds the crate's own sources and the crate root's files,
///  and nothing else of this folder.
/// Why:
///  the manifest says what stays out rather than what stays in,
///  so a folder of the TypeScript tooling,
///  of the package's documents or of a test's fixtures is published unless a pattern names it:
///  this control is what makes such a folder a red control.
#[test]
fn the_package_holds_only_the_crate_s_own_sources_and_the_crate_root() {
    let listed: Vec<String> = package_listing();
    assert!(
        listed.iter().any(|path| {
            return path == "src/lib.rs";
        }),
        "positive control: the list holds the crate's own sources, and it holds {} paths",
        listed.len()
    );
    let mut unexpected: Vec<&String> = Vec::new();
    for path in listed.iter() {
        // One listed path, borrowed from the answer cargo printed, which the reading takes as its bytes.
        if is_a_source_or_a_crate_root_file(path) {
            continue;
        }
        unexpected.push(path);
    }
    assert!(
        unexpected.is_empty(),
        "cargo would publish {} path(s) that are neither a source nor a file of the crate root ({:?}); name each in Cargo.toml's exclude list, or keep the folder out of the package",
        unexpected.len(),
        unexpected.first()
    );
}

/// A planted list holding a link's copy is read as one,
/// so the control above is able to fail.
#[test]
fn a_listed_path_under_a_uses_folder_is_found() {
    let planted: &str = "Cargo.toml\nsrc/lib.rs\nsrc/worktree_clone_mount/uses/waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/debug_and_warning_lines_on_standard_error.rs\nsrc/worktree_clone_mount/uses/linux_file_and_disk_calls/file_operations_that_never_follow_a_link/file_operations_that_never_follow_a_link.rs\n";
    assert_eq!(
        uses_entries(planted),
        vec![
            String::from(
                "src/worktree_clone_mount/uses/waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/debug_and_warning_lines_on_standard_error.rs"
            ),
            String::from(
                "src/worktree_clone_mount/uses/linux_file_and_disk_calls/file_operations_that_never_follow_a_link/file_operations_that_never_follow_a_link.rs"
            ),
        ]
    );
}

/// A planted list of real sources holds nothing under a `uses` folder,
/// including a file whose own name carries the word.
#[test]
fn a_listed_path_outside_a_uses_folder_is_not_found() {
    let planted: &str = "Cargo.toml\nsrc/lib.rs\nsrc/checking_the_source_tree_against_the_rules/packaged_uses_links_tests.rs\n";
    assert!(
        uses_entries(planted).is_empty(),
        "{}",
        uses_entries(planted).join("\n")
    );
}

/// A planted list holding the crate's sources and its root files is read as such,
/// and one holding a development folder of this package is not,
/// so the control above is able to fail.
#[test]
fn a_planted_development_folder_is_not_a_source_of_the_package() {
    let planted: &[&str] = &[
        "Cargo.toml",
        "Cargo.lock",
        "Cargo.toml.orig",
        ".cargo_vcs_info.json",
        "README.md",
        "clippy.toml",
        "SPEC.md",
        "LICENSES/GPL-3.0-or-later.txt",
        "LICENSES/LGPL-3.0-or-later.txt",
        "src/lib.rs",
        "src/lock/index_lock_restart_manager.ps1",
    ];
    for &path in planted {
        // One planted path of a package that holds only sources and the crate root's files; `&path` takes the
        // borrowed `&str` out of the list rather than the list's own reference to it.
        assert!(
            is_a_source_or_a_crate_root_file(path),
            "{path} of the planted list is read as no source of the package"
        );
    }
    let development: &[&str] = &[
        "bin/native-rented-machine.ts",
        "doc/how-to-write-this-packages-code-and-tests.md",
        "e2e/README.md",
        "mise.toml",
        "LICENSES/by-a-subfolder/GPL-3.0-or-later.txt",
    ];
    for &path in development {
        // One planted development path of this package, which the package may not carry, taken the same way.
        assert!(
            !is_a_source_or_a_crate_root_file(path),
            "{path} of the planted list is read as a source of the package"
        );
    }
}
