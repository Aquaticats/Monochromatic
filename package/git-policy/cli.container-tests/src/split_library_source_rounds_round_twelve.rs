//! What:
//!  Round twelve of the crate split:
//!  the program's ledger of unbounded test waits and any second ledger a lifted package holds.
//! Why:
//!  The ledger stays one folder in the program,
//!  the guard's presence makes an empty ledger a reading,
//!  and a ledger folder in a lifted package is counted too.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-round-twelve.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundTwelve } from './the-crate-split-rounds-left-round-twelve.ts';
//! ```

/// Import the lifted source reader.
use crate::split_library_source_rounds_lifted_sources::read_lifted_library_sources;
/// Import the shared reading records and readers.
use crate::split_placement_inputs::{
    CrateSources,
    ReadReading,
    ReadingContext,
    RoundReading,
    SplitPlacementInputsError,
    UNBOUNDED_WAIT_LEDGER_FOLDER,
    WAIT_GUARD,
    read_text,
};
/// Import the shared line and path helpers.
use crate::split_syntax_in_code_lines::{
    entry_lines,
    last_segment_of,
    name_in_tree,
};
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// The suffix a ledger file's name ends with.
///
/// What:
///     `.txt`,
///     the ending every unbounded-wait ledger file carries;
///     its sibling `.rs` would name a Rust source of the crate.
/// Why:
///     only a file ending with this text in a ledger folder counts as a ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledgerFileSuffix = '.txt';
/// ```
const LEDGER_FILE_SUFFIX: &str = ".txt";
/// The sentence every round twelve line ends with.
///
/// What:
///     the closing sentence of each round twelve line,
///     naming the one thing the round does not check;
///     its sibling a per-finding sentence would repeat the same words.
/// Why:
///     every line the round reports says what else is unread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unreadRoundTwelve = `it does not read whether the guard's scan reaches the lifted packages' sources`;
/// ```
const UNREAD_ROUND_TWELVE: &str =
    "it does not read whether the guard's scan reaches the lifted packages' sources";

/// What:
///  One program ledger file as round twelve reads it.
/// Why:
///  Done means every ledger file holds no entry and the guard stands.
struct LedgerReading {
    /// The ledger file's name.
    name: String,
    /// The entries its lines hold.
    entries: Vec<String>,
}

/// What:
///  One ledger file of one lifted package,
///  named as a reader opens it from the repository root.
/// Why:
///  A ledger file a lift wrote into its package is a wait the program ledger does not name.
struct PackageLedgerReading {
    /// The library whose package holds the ledger folder.
    library: String,
    /// The ledger file's tree-relative name.
    file: String,
    /// The entries its lines hold.
    entries: Vec<String>,
}

/// The last segment of one file's parent folder.
///
/// What:
///     takes the file's parent folder and answers its last path segment,
///     empty when the path has no parent;
///     its sibling the file's own last segment would answer the file's name.
/// Why:
///     the ledger check asks which folder a file stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderNamedOf(path: string): string { return lastSegmentOf(path.dirname(path)); }
/// ```
fn folder_named_of(path: &Path) -> String {
    // The folder the file stands in.
    let parent: &Path = path.parent().unwrap_or_else(|| return Path::new(""));
    return last_segment_of(parent);
}

/// Whether one file stands directly in a folder with the ledger folder's name.
///
/// What:
///     compares the last segment of the file's parent folder with the shared ledger folder name;
///     its sibling a substring check would count a nested ledger folder.
/// Why:
///     only a file directly in a ledger folder is a ledger file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isInLedgerFolder(path: string): boolean { return folderNamedOf(path) === UNBOUNDED_WAIT_LEDGER_FOLDER; }
/// ```
fn is_in_ledger_folder(path: &Path) -> bool {
    return folder_named_of(path) == UNBOUNDED_WAIT_LEDGER_FOLDER;
}

/// Whether a file's name ends with the ledger suffix.
///
/// What:
///     tests the whole path text for the ledger file ending;
///     its sibling a check on the file name alone would answer the same only for flat paths.
/// Why:
///     a lifted package's ledger folder may hold other files the reading skips.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isALedgerFile(path: string): boolean { return path.endsWith(LEDGER_FILE_SUFFIX); }
/// ```
fn is_a_ledger_file(path: &Path) -> bool {
    return path
        .to_string_lossy()
        .ends_with(LEDGER_FILE_SUFFIX);
}

/// The program crate's ledger files,
/// in the source walk's order.
///
/// What:
///     keeps every file of the crate's sources that stands directly in a ledger folder;
///     its sibling a suffix filter here would drop a file the program ledger holds under another ending.
/// Why:
///     round twelve reads every program ledger file for its entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ledgerFilesIn(sources: CrateSources): string[] { return sources.files.filter(isInLedgerFolder); }
/// ```
fn ledger_files_in(sources: &CrateSources) -> Vec<PathBuf> {
    // The ledger files found so far.
    let mut found: Vec<PathBuf> = Vec::new();
    for file in &sources.files {
        if is_in_ledger_folder(file) {
            found.push(file.clone());
        }
    }
    return found;
}

/// The ledger files the lifted packages hold,
/// each read.
///
/// What:
///     reads every lifted library's sources,
///     keeps its files that stand in a ledger folder and end with the ledger suffix,
///     and reads each for its entry lines;
///     its sibling the program ledger alone would miss a wait a lifted package holds.
/// Why:
///     a ledger file a lift wrote into its package is a wait the program ledger does not name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function packageLedgersOf(context: ReadingContext): Promise<PackageLedgerReading[]>
/// ```
fn package_ledgers_of(
    context: &ReadingContext
) -> Result<Vec<PackageLedgerReading>, SplitPlacementInputsError> {
    // Every lifted library's own sources.
    let libraries = read_lifted_library_sources(context)?;
    // The ledger file paths with the library each belongs to.
    let mut ledger_paths: Vec<(String, PathBuf)> = Vec::new();
    for one in &libraries {
        for file in &one.files {
            if is_in_ledger_folder(file) && is_a_ledger_file(file) {
                ledger_paths.push((one.library.clone(), file.clone()));
            }
        }
    }
    // Each ledger file read for its entries.
    let mut read: Vec<PackageLedgerReading> = Vec::new();
    for (library, file) in ledger_paths {
        let text: String = read_text(&file)?;
        read.push(PackageLedgerReading {
            library,
            file: name_in_tree(&context.root, &file),
            entries: entry_lines(text.as_str()),
        });
    }
    return Ok(read);
}

/// What:
///  Round twelve,
///  `refactor/git-policy-cli-split-test-waits-<folder>`:
///  debt ledger item 7.
/// Why:
///  Done means the program ledger and every package ledger hold no entry and the guard stands in the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = await roundTwelve({ ...context, sources });
/// ```
pub fn round_twelve(
    context: &ReadingContext,
    sources: &CrateSources,
) -> Result<RoundReading, SplitPlacementInputsError> {
    // Every file standing directly in the ledger folder.
    let found: Vec<PathBuf> = ledger_files_in(sources);
    // The `.txt` ledger files among them.
    let ledgers: Vec<PathBuf> = found
        .iter()
        .filter(|file| return is_a_ledger_file(file))
        .cloned()
        .collect();
    // The guard standing anywhere under the crate's sources.
    let guard: Option<&PathBuf> = sources
        .files
        .iter()
        .find(|file| return last_segment_of(file) == WAIT_GUARD);
    // The ledger folder's own path.
    let folder: Option<&Path> = found.first().and_then(|file| return file.parent());
    let Some(ledger_folder) = folder else {
        let reason: String = format!(
            "no folder named {UNBOUNDED_WAIT_LEDGER_FOLDER} stands under the crate's sources"
        );
        return Ok(RoundReading {
            number: 12,
            round: "split-test-waits-<folder>".to_string(),
            done: false,
            read: ReadReading {
                count: sources.files.len(),
                noun: "files".to_string(),
            },
            reason: reason.clone(),
            tool_failure: Some(format!(
                "{reason}, so the waits this round closes cannot be counted"
            )),
        });
    };
    // The entries of each program ledger file.
    let mut held: Vec<LedgerReading> = Vec::new();
    for ledger in &ledgers {
        let text: String = read_text(ledger)?;
        held.push(LedgerReading {
            name: last_segment_of(ledger),
            entries: entry_lines(text.as_str()),
        });
    }
    // The program ledger files that still hold an entry.
    let holding: Vec<&LedgerReading> = held
        .iter()
        .filter(|one| return !one.entries.is_empty())
        .collect();
    // The lifted packages' own ledger files.
    let package_ledgers = package_ledgers_of(context)?;
    // Those of them that still hold an entry.
    let packages_holding: Vec<&PackageLedgerReading> = package_ledgers
        .iter()
        .filter(|one| return !one.entries.is_empty())
        .collect();
    // How many waits the program ledger and package ledgers still name.
    let mut entries: usize = 0;
    for one in &holding {
        entries += one.entries.len();
    }
    let mut package_entries: usize = 0;
    for one in &package_ledgers {
        package_entries += one.entries.len();
    }
    // Each holding program ledger file with its own count.
    let mut counts: Vec<String> = Vec::new();
    for one in &holding {
        counts.push(format!("{} {}", one.name, one.entries.len()));
    }
    // The ledger folder named from the repository root.
    let named: String = name_in_tree(&context.root, ledger_folder);
    // One clause per holding package ledger file.
    let mut packages_said: Vec<String> = Vec::new();
    for one in &packages_holding {
        packages_said.push(format!(
            "{} waits are given no bound in a ledger file of {}, {}",
            one.entries.len(),
            one.library,
            one.file
        ));
    }
    // What the program's own ledger says.
    let own: String = if entries > 0 {
        format!(
            "{entries} waits are given no bound in {named}: {}",
            counts.join(", ")
        )
    } else if guard.is_none() {
        "the ledger is empty and no guard reads it".to_string()
    } else {
        "the ledger of unbounded waits is empty and its guard stands".to_string()
    };
    // Every clause of the printed reason.
    let mut clauses: Vec<String> = vec![own];
    clauses.extend(packages_said);
    clauses.push(UNREAD_ROUND_TWELVE.to_string());
    return Ok(RoundReading {
        number: 12,
        round: "split-test-waits-<folder>".to_string(),
        done: (entries + package_entries) == 0 && guard.is_some(),
        read: ReadReading {
            count: sources.files.len(),
            noun: "files".to_string(),
        },
        reason: clauses.join("; "),
        tool_failure: None,
    });
}
