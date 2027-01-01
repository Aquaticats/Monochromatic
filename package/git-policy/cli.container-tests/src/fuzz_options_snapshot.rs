//! What:
//!  Which crate sources every container snapshot of the native wrapper copies.
//! Why:
//!  A new path dependency of the wrapper must reach every verification image,
//!  so the crates are read from the manifests and one rule says which entries of each are copied.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
//! ```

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

/// Import the wrapper's crate and the reading of the manifests.
/// What:
///  `wrapper_crates_of` lists the wrapper and every crate it needs,
///  and `SUBJECT_CRATE` is the wrapper's own folder.
/// Why:
///  The snapshot copies the crates the manifests name,
///  so no list here has to follow a new dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { subjectCrate, wrapperCratesOf } from './crates-read-from-the-manifests';
/// ```
pub use crate::crates_read_from_the_manifests::{
    SUBJECT_CRATE,
    wrapper_crates_of,
};

/// What:
///  The entries Cargo cannot do without in any crate.
///  `[&str; 3]` is an array of exactly three texts (its sibling `Vec<&str>` can grow).
/// Why:
///  A crate that lacks one of them fails the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const required = ['Cargo.toml', 'Cargo.lock', 'src'] as const;
/// ```
const REQUIRED_ENTRY_NAMES: [&str; 3] = ["Cargo.toml", "Cargo.lock", "src"];

/// What:
///  The entries a crate's build or its tests read by a path inside the crate,
///  copied where the crate has them.
/// Why:
///  Everything else in a crate folder
///  (`target`,
///  `node_modules`,
///  `doc`,
///  `tests`,
///  `perf`) is left out:
///  the containers build a dependency's library only,
///  and the size of the context is time on a rented machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whereThere = ['build.rs', 'data', 'fixtures'] as const;
/// ```
const ENTRY_NAMES_COPIED_WHERE_THERE: [&str; 3] = ["build.rs", "data", "fixtures"];

/// What:
///  The named exceptions:
///  a crate folder with what it needs beyond the rule.
///  `&[(&str, &[&str])]` is a list of pairs of a text and a list of texts.
/// Why:
///  The wrapper's tests are compiled and run in the container and read these;
///  `disposable-test-folders` has had its README copied since the list was written by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exceptions: ReadonlyArray<readonly [string, readonly string[]]> = [...];
/// ```
const EXCEPTIONS: &[(&str, &[&str])] = &[
    (
        SUBJECT_CRATE,
        &[
            ".config",
            "README.md",
            "SPEC.md",
            "clippy.toml",
            "e2e",
            "layout-allow-list",
            "layout-placement",
        ],
    ),
    ("disposable-test-folders/core-rust", &["README.md"]),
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
///  `CRATE_ENTRIES` is the table as it was last kept by hand.
///  The snapshot does not read it.
/// Why:
///  Recorded fixtures and the made-up package trees of this package's and `cli.e2e`'s tests are built from it,
///  and a new dependency of the wrapper needs no row here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordedCrateEntries = [{ crateFolder: 'git-policy/cli', names: ['.config', ...] }, ...] as const;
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
        crate_folder: "cargo-build-folder-copy/core-rust",
        names: &["Cargo.toml", "Cargo.lock", "src"],
    },
    CrateSnapshotEntries {
        crate_folder: "quoting-a-word-for-every-shell/core-rust",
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
///  The names copied from one crate folder:
///  the required ones,
///  the ones there on disk,
///  and the crate's named exceptions.
///  `Vec<&'static str>` is a list of texts baked into the program
///  (`'static` says they live as long as it runs).
/// Why:
///  One rule serves every crate,
///  so a crate that turns up tomorrow needs no row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryNamesOf(packageRoot: string, crateFolder: string): string[]
/// ```
fn entry_names_of(
    package_root: &Path,
    crate_folder: &str,
) -> Vec<&'static str> {
    // What: `to_vec` copies the fixed array into a list that can grow.
    // Why:  Names are appended to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = [...required];
    // ```
    let mut names: Vec<&'static str> = REQUIRED_ENTRY_NAMES.to_vec();
    for name in ENTRY_NAMES_COPIED_WHERE_THERE {
        // What: `exists` asks the disk whether the path is there.
        // Why:  The copy fails on a source that is not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (existsSync(join(packageRoot, crateFolder, name))) names.push(name);
        // ```
        if package_root.join(crate_folder).join(name).exists() {
            names.push(name);
        }
    }
    // What: `for (folder, extra) in` unpacks each pair; `*folder` reads the text behind the reference.
    // Why:  Only the pair for this crate applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [folder, extra] of exceptions) if (folder === crateFolder) names.push(...extra);
    // ```
    for (folder, extra) in EXCEPTIONS {
        if *folder == crate_folder {
            // What: `extend_from_slice` appends every member of the list.
            // Why:  The exceptions add to the rule and take nothing away.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // names.push(...extra);
            // ```
            names.extend_from_slice(extra);
        }
    }
    return names;
}

/// What:
///  The pair that copies one entry of one crate,
///  keeping the repository layout below `context/package`.
/// Why:
///  Relative path dependencies in the copied manifests must resolve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entryOf = (crate, name) => ({ from: join(packageRoot, crate, name), to: join(context, 'package', crate, name) });
/// ```
fn entry_of(
    package_root: &Path,
    context: &Path,
    crate_folder: &str,
    name: &str,
) -> SnapshotEntry {
    // What: `join` appends one path part and answers with an owned `PathBuf`.
    // Why:  The copy reads each entry from the checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const from = join(packageRoot, crateFolder, name);
    // ```
    let from: PathBuf = package_root.join(crate_folder).join(name);
    let to: PathBuf = context.join("package").join(crate_folder).join(name);
    // What: A struct literal; the field names match the variables.
    // Why:  The copy function takes this pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { from, to };
    // ```
    return SnapshotEntry {
        from,
        to,
    };
}

/// What:
///  The pairs for a table a caller hands in,
///  in the table's order.
///  `&[CrateSnapshotEntries]` borrows a list of rows.
/// Why:
///  The verification crates have a fixed table,
///  and a test replaying a recorded run hands in the record's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotEntriesOf(table, packageRoot, context): SnapshotEntry[]
/// ```
pub fn snapshot_entries_of(
    table: &[CrateSnapshotEntries],
    package_root: &Path,
    context: &Path,
) -> Vec<SnapshotEntry> {
    // What: `Vec::new()` is an empty growable list.
    // Why:  Each row appends to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: SnapshotEntry[] = [];
    // ```
    let mut entries: Vec<SnapshotEntry> = Vec::new();
    for row in table {
        for name in row.names {
            entries.push(entry_of(package_root, context, row.crate_folder, name));
        }
    }
    return entries;
}

/// What:
///  The pairs for the wrapper and every crate its manifests reach.
///  `&Path` borrows the `package` folder and the build context.
/// Why:
///  Every container snapshot of the wrapper is made from this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapperSnapshotEntries(packageRoot: string, context: string): SnapshotEntry[]
/// ```
pub fn wrapper_snapshot_entries(
    package_root: &Path,
    context: &Path,
) -> Vec<SnapshotEntry> {
    let mut entries: Vec<SnapshotEntry> = Vec::new();
    for crate_folder in wrapper_crates_of(package_root) {
        for name in entry_names_of(package_root, &crate_folder) {
            entries.push(entry_of(package_root, context, &crate_folder, name));
        }
    }
    return entries;
}
