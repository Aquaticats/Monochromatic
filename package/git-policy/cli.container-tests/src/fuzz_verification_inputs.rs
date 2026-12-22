//! What:
//!  The verification-reader crates the fuzz sidecar compiles and the entries each needs.
//! Why:
//!  The fuzz package links the container-test,
//!  end-to-end and mutation libraries,
//!  so its build and planted-control snapshots need those crates beside the wrapper crates.
//!  Ordinary wrapper snapshots do not compile the fuzz sidecar and keep their own entry list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
//! // const verificationCrates = [ ... ];
//! ```

/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  The entry builders join the package root,
///  crate folder and entry name into owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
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
/// What:
///  `wrapper_snapshot_entries` lists every wrapper crate entry a shared snapshot copies.
/// Why:
///  A fuzz snapshot starts with those ordinary entries and appends only the verification crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
/// ```
use crate::fuzz_options_snapshot::wrapper_snapshot_entries;

/// What:
///  `VERIFICATION_CRATES` lists the path crates the fuzz sidecar links beyond the wrapper snapshot.
/// Why:
///  The fuzz manifest's direct and indirect verification dependencies must reach both fuzz copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verificationCrates = [
///   'git-policy/cli.container-tests',
///   'git-policy/cli.e2e',
///   'git-policy/cli.mutation',
///   'mutation-test/cli-cargo-mutants',
/// ] as const;
/// ```
pub const VERIFICATION_CRATES: &[&str] = &[
    "git-policy/cli.container-tests",
    "git-policy/cli.e2e",
    "git-policy/cli.mutation",
    "mutation-test/cli-cargo-mutants",
];

/// What:
///  `VERIFICATION_CRATE_ENTRIES` is the ordered table of entries needed to build the verification crates.
/// Why:
///  Each crate needs its manifest,
///  lock and sources,
///  and the end-to-end library embeds one fixture catalog at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verificationCrateEntryNames = {
///   'git-policy/cli.container-tests': ['Cargo.toml', 'Cargo.lock', 'src'],
///   'git-policy/cli.e2e': ['Cargo.toml', 'Cargo.lock', 'src', 'fixtures/concurrent-commit-suite/current-service/catalog.json'],
///   'git-policy/cli.mutation': ['Cargo.toml', 'Cargo.lock', 'src'],
///   'mutation-test/cli-cargo-mutants': ['Cargo.toml', 'Cargo.lock', 'src'],
/// } as const;
/// ```
pub const VERIFICATION_CRATE_ENTRIES: &[CrateSnapshotEntries] = &[
    CrateSnapshotEntries {
        crate_folder: "git-policy/cli.container-tests",
        names: &["Cargo.toml", "Cargo.lock", "src"],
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
    // What: `entries` collects the ordered source and destination pairs.
    // Why:  The copy and fixture comparison consume this exact order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: SnapshotEntry[] = [];
    // ```
    let mut entries: Vec<SnapshotEntry> = Vec::<SnapshotEntry>::new();
    for crate_entries in VERIFICATION_CRATE_ENTRIES {
        for name in crate_entries.names {
            // What: `from` is the entry path below the host package root.
            // Why:  The verification crates are siblings of the wrapper crate under `package`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const from = resolve(packageRoot, crate, name);
            // ```
            let from: PathBuf = package_root
                .join(crate_entries.crate_folder)
                .join(name);
            // What: `to` keeps the repository layout below `context/package`.
            // Why:  Relative path dependencies in the copied manifests must resolve.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const to = join(context, 'package', crate, name);
            // ```
            let to: PathBuf = context
                .join("package")
                .join(crate_entries.crate_folder)
                .join(name);
            // What: Push the typed source and destination pair.
            // Why:  The copy caller reads both fields in table order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // entries.push({ from, to });
            // ```
            entries.push(SnapshotEntry {
                from,
                to,
            });
        }
    }
    // What: Return every verification entry in table order.
    // Why:  The combined snapshot keeps the verification entries after the wrapper entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entries;
    // ```
    return entries;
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
