//! What:
//!  The one list of crate sources every container snapshot of the native wrapper copies.
//! Why:
//!  A new path dependency of the wrapper must reach every verification image,
//!  so the wrapper and each linked path crate are listed once beside the entries each needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { subjectCrate, pathCrates, wrapperCrates, wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
//! ```

/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  The entry builder joins the package root,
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
///  `SnapshotEntry` is the destination and source pair the input copy consumes.
/// Why:
///  The snapshot list and the copy function share one typed entry record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SnapshotEntry } from './fuzz-inputs.rs';
/// ```
use crate::fuzz_options_inputs::SnapshotEntry;

/// What:
///  `SUBJECT_CRATE` is the wrapper crate folder below the package directory.
/// Why:
///  Every snapshot starts from the wrapper itself and follows its linked crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const subjectCrate = 'git-policy/cli';
/// ```
pub const SUBJECT_CRATE: &str = "git-policy/cli";

/// What:
///  `PATH_CRATES` lists the path crates the wrapper links,
///  as folders below `package`.
/// Why:
///  Every container snapshot copies the same transitive linked crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathCrates = [
///   'disposable-test-folders/core-rust',
///   'jsonc-edit/core-rust',
///   ...
/// ] as const;
/// ```
pub const PATH_CRATES: &[&str] = &[
    "disposable-test-folders/core-rust",
    "jsonc-edit/core-rust",
    "catalog-specifier/core-rust",
    "dependent-version-bump-check/core-rust",
    "parallel-work-within-a-budget/core-rust",
    "starting-and-watching-programs/core-rust",
    "fix-packages-after-copying-a-folder/core-rust",
    "forbidden-strings/cli",
    "forbidden-strings/core",
    "linter/monochromatic-lint",
    "zfs/request-to-openzfs-kernel-device",
];

/// What:
///  `WRAPPER_CRATES` is the subject crate followed by every linked path crate.
/// Why:
///  A snapshot copies the wrapper and each crate it links in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapperCrates: readonly string[] = [subjectCrate, ...pathCrates];
/// ```
pub const WRAPPER_CRATES: &[&str] = &[
    SUBJECT_CRATE,
    "disposable-test-folders/core-rust",
    "jsonc-edit/core-rust",
    "catalog-specifier/core-rust",
    "dependent-version-bump-check/core-rust",
    "parallel-work-within-a-budget/core-rust",
    "starting-and-watching-programs/core-rust",
    "fix-packages-after-copying-a-folder/core-rust",
    "forbidden-strings/cli",
    "forbidden-strings/core",
    "linter/monochromatic-lint",
    "zfs/request-to-openzfs-kernel-device",
];

/// What:
///  `CrateSnapshotEntries` pairs one crate folder with the entry names its snapshot reads.
/// Why:
///  A crate's library build needs its manifest,
///  lock and source,
///  and some crates also need test data such as fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateSnapshotEntries = { readonly crate: string; readonly names: readonly string[] };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CrateSnapshotEntries {
    /// Crate folder below the package directory.
    pub crate_folder: &'static str,
    /// Entry names copied from that crate folder.
    pub names: &'static [&'static str],
}

/// What:
///  `CRATE_ENTRIES` is the ordered table of every wrapper crate's copied entries.
/// Why:
///  `wrapper_snapshot_entries` turns this table into ordered source and destination pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateEntryNames = {
///   'git-policy/cli': ['.config', 'Cargo.toml', ...],
///   ...
/// } as const;
/// ```
pub const CRATE_ENTRIES: &[CrateSnapshotEntries] = &[
    CrateSnapshotEntries {
        crate_folder: "git-policy/cli",
        names: &[
            ".config",
            "Cargo.toml",
            "Cargo.lock",
            "README.md",
            "SPEC.md",
            "clippy.toml",
            "e2e",
            "layout-allow-list",
            "layout-placement",
            "src",
        ],
    },
    CrateSnapshotEntries {
        crate_folder: "disposable-test-folders/core-rust",
        names: &["Cargo.toml", "Cargo.lock", "README.md", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "jsonc-edit/core-rust",
        names: &["Cargo.toml", "Cargo.lock", "src", "fixtures"],
    },
    CrateSnapshotEntries {
        crate_folder: "catalog-specifier/core-rust",
        names: &["Cargo.toml", "Cargo.lock", "src", "fixtures"],
    },
    CrateSnapshotEntries {
        crate_folder: "dependent-version-bump-check/core-rust",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "parallel-work-within-a-budget/core-rust",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "starting-and-watching-programs/core-rust",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "fix-packages-after-copying-a-folder/core-rust",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "forbidden-strings/cli",
        names: &["Cargo.toml", "Cargo.lock", "build.rs", "src", "data"],
    },
    CrateSnapshotEntries {
        crate_folder: "forbidden-strings/core",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "linter/monochromatic-lint",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "zfs/request-to-openzfs-kernel-device",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
];

/// What:
///  `wrapper_snapshot_entries` builds one source and destination pair for every table entry.
/// Why:
///  Both the repository layout and each crate's entry list must match inside the build context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapperSnapshotEntries({ context }): SnapshotEntry[] {
///   return wrapperCrates.flatMap((crate) => namesByCrate.get(crate).map((name) => ({
///     from: resolve(packageRoot, crate, name),
///     to: join(context, 'package', crate, name),
///   })));
/// }
/// ```
pub fn wrapper_snapshot_entries(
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
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            // What: `from` is the entry path below the host package root.
            // Why:  The copy reads each crate entry from the checkout or disposable tree.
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
            entries.push(SnapshotEntry {
                from,
                to,
            });
        }
    }
    return entries;
}
