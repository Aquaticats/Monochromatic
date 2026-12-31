//! What:
//!  The verification-reader crates the fuzz sidecar compiles and the entries each needs.
//! Why:
//!  The fuzz package links the container-test,
//!  end-to-end and mutation libraries,
//!  and the container-test library's empty-home test harness,
//!  so its build and planted-control snapshots need those crates beside the wrapper crates.
//!  Ordinary wrapper snapshots do not compile the fuzz sidecar and keep their own entry list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
//! // const verificationCrates = [ ... ];
//! ```

/// What:
///  `SnapshotEntry` is the source and destination pair the input copy consumes.
/// Why:
///  Fuzz snapshots combine these verification entries with wrapper entries into one typed list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SnapshotEntry = { readonly from: string; readonly to: string };
/// ```
use crate::fuzz_options_inputs::SnapshotEntry;
/// What:
///  `CrateSnapshotEntries` pairs one crate folder with the entry names its snapshot copies.
/// Why:
///  Verification crates use the same table shape as the wrapper snapshot table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateSnapshotEntries = { readonly crate: string; readonly names: readonly string[] };
/// ```
use crate::fuzz_options_snapshot::CrateSnapshotEntries;
/// Import the builder of pairs for a table.
/// What:
///  `snapshot_entries_of` turns a table of crates and names into source and destination pairs.
/// Why:
///  The verification crates have a fixed table of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { snapshotEntriesOf } from './fuzz_options_snapshot';
/// ```
use crate::fuzz_options_snapshot::snapshot_entries_of;
/// Import the builder of the wrapper's pairs.
/// What:
///  `wrapper_snapshot_entries` lists what the wrapper and the crates it needs copy.
/// Why:
///  A fuzz image builds on the same sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperSnapshotEntries } from './fuzz_options_snapshot';
/// ```
use crate::fuzz_options_snapshot::wrapper_snapshot_entries;
/// What:
///  `Path` is a borrowed filesystem path (its sibling `PathBuf` owns one).
/// Why:
///  The entry builders only read the package root and context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///  `VERIFICATION_CRATES` lists the path crates the fuzz sidecar links beyond the wrapper snapshot.
/// Why:
///  The fuzz manifest's direct and indirect verification dependencies must reach both fuzz copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verificationCrates = [
///   'fs-path/core-rust',
///   'git-policy/cli.container-tests',
///   'git-policy/cli.e2e',
///   'git-policy/cli.mutation',
///   'mutation-test/cli-cargo-mutants',
///   'test-harness/empty-home-rust',
/// ] as const;
/// ```
pub const VERIFICATION_CRATES: &[&str] = &[
    "fs-path/core-rust",
    "git-policy/cli.container-tests",
    "git-policy/cli.e2e",
    "git-policy/cli.mutation",
    "mutation-test/cli-cargo-mutants",
    "test-harness/empty-home-rust",
];

/// What:
///  `VERIFICATION_CRATE_ENTRIES` is the ordered table of entries needed to build the verification crates.
/// Why:
///  Each crate needs its manifest,
///  lock and sources,
///  and the files its sources embed at compile time from outside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verificationCrateEntryNames = {
///   'fs-path/core-rust': ['Cargo.toml', 'Cargo.lock', 'src'],
///   'git-policy/cli.container-tests': ['Cargo.toml', 'Cargo.lock', 'src', 'red-only-on-a-bare-machine.txt'],
///   'git-policy/cli.e2e': ['Cargo.toml', 'Cargo.lock', 'src', 'fixtures/concurrent-commit-suite/current-service/catalog.json'],
///   'git-policy/cli.mutation': ['Cargo.toml', 'Cargo.lock', 'src'],
///   'mutation-test/cli-cargo-mutants': ['Cargo.toml', 'Cargo.lock', 'src'],
///   'test-harness/empty-home-rust': ['Cargo.toml', 'Cargo.lock', 'src'],
/// } as const;
/// ```
pub const VERIFICATION_CRATE_ENTRIES: &[CrateSnapshotEntries] = &[
    CrateSnapshotEntries {
        crate_folder: "fs-path/core-rust",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "git-policy/cli.container-tests",
        names: &[
            "Cargo.toml",
            "Cargo.lock",
            "src",
            "red-only-on-a-bare-machine.txt",
        ],
    },
    CrateSnapshotEntries {
        crate_folder: "git-policy/cli.e2e",
        names: &[
            "Cargo.toml",
            "Cargo.lock",
            "src",
            "fixtures/concurrent-commit-suite/current-service/catalog.json",
        ],
    },
    CrateSnapshotEntries {
        crate_folder: "git-policy/cli.mutation",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "mutation-test/cli-cargo-mutants",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "test-harness/empty-home-rust",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
];

/// What:
///  `verification_snapshot_entries` builds one source and destination pair for every verification crate entry.
/// Why:
///  Fuzz snapshots need the verification reader crates at the same package-relative paths as the wrapper crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verificationSnapshotEntries({ packageRoot, context }): SnapshotEntry[] { ... }
/// ```
pub fn verification_snapshot_entries(
    package_root: &Path,
    context: &Path,
) -> Vec<SnapshotEntry> {
    return snapshot_entries_of(VERIFICATION_CRATE_ENTRIES, package_root, context);
}

/// What:
///  `fuzz_snapshot_entries` combines the ordinary wrapper snapshot with the verification crates.
/// Why:
///  Fuzz build and planted-control copies need both tables while ordinary wrapper snapshots stay unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fuzzSnapshotEntries({ packageRoot, context }): SnapshotEntry[] {
///   return [...wrapperSnapshotEntries({ context }), ...verificationSnapshotEntries({ packageRoot, context })];
/// }
/// ```
pub fn fuzz_snapshot_entries(
    package_root: &Path,
    context: &Path,
) -> Vec<SnapshotEntry> {
    // What: `entries` starts with the shared wrapper crate entries.
    // Why:  Ordinary snapshot order stays first so both copies keep the captured wrapper layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = wrapperSnapshotEntries({ context });
    // ```
    let mut entries: Vec<SnapshotEntry> = wrapper_snapshot_entries(package_root, context);
    // What: Append every verification crate entry after the wrapper crates.
    // Why:  The fuzz sidecar's own Cargo dependencies resolve beside the wrapper crates in one snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push(...verificationSnapshotEntries({ packageRoot, context }));
    // ```
    entries.extend(verification_snapshot_entries(package_root, context));
    // What: Return the combined ordered entries.
    // Why:  Callers pass one list to the existing copy routine without changing its contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entries;
    // ```
    return entries;
}
