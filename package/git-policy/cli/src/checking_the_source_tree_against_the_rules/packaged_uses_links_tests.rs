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
//!  `Cargo.toml`'s `include` list therefore negates `src/**/uses/**`,
//!  the pattern the ZFS binding crate carries since step 1 of the worktree plan.
//!  This control reads the list cargo itself prints,
//!  so removing that negation fails here rather than at a release.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const listed = execFileSync('cargo', ['package', '--list', '--offline', '--locked', '--allow-dirty']);
//! expect(listed.split('\n').filter((path) => path.split('/').includes('uses'))).toEqual([]);
//! ```

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// How long the one Cargo query of this control is given.
/// Why 240 s:
///  measured on the rented machine on 2026-12-08,
/// three `cargo package --list --offline --locked --allow-dirty` runs of this crate took 1,201,
/// 1,217 and 1,204 ms (`cargo-bounds-measured-on-the-rented-machine-2026-12-08.log`),
///  so this is more than 190 times the longest of them,
///  and it stands under the harness's own five minutes so a Cargo that never answers fails this control by name first.
const A_CARGO_RUN_IS_GIVEN_UP_AT: Duration = Duration::from_secs(240);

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
///  so the control fails on the package cargo would build rather than on this module's reading of `include`.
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
        "cargo would publish {} copies below a `uses/` link ({:?}); keep `!src/**/uses/**` in Cargo.toml's include list",
        found.len(),
        found.first()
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
