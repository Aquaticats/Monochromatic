//! What:
//!     Answers `mvm scan-a-branch` from a listing the caller handed,
//! or hands the call over to today's TypeScript program when the listing must come from a provider.
//! Why:
//!     The scan answers without starting Node whenever a listing file is given,
//!     with today's printed lines and exit statuses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-main.ts
//! ```

/// Import the set that remembers which places were printed.
/// What:
///     `HashSet` answers whether a value was put in before in the same time however many it holds.
///     Its sibling `Vec` would be read from its start for every question.
/// Why:
///     A branch with very many findings is joined in one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Set.
/// ```
use std::collections::HashSet;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's working folder and environment.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The folder Git reads run in and the environment Git starts with come from the caller,
/// not from this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the error kind that names a folder read as a file.
/// What:
///     `ErrorKind::IsADirectory` is the standard library's name for reading a folder as a file.
///     Its siblings are `NotFound`,
/// `PermissionDenied` and `NotADirectory`.
/// Why:
///     Today's listing refusal quotes Node's own error text,
/// which differs by error kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's fs errors carry `code` such as 'ENOENT' and `message`.
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned filesystem path types.
/// What:
///     `PathBuf` owns one filesystem path and `Path` borrows one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The caller's working folder is borrowed and the listing path is joined under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the crate's finding,
/// class,
/// place and report readers.
/// What:
///     `added_lines_in`,
/// `new_file_names_in` and `commit_message_lines_in` cut the branch's Git answers into placed pieces,
///     `findings_in` and `format_finding` name and print the refusing places,
///     `class_report_of`,
/// `count_of_class` and `read_report_of` print the counts,
///     and `Finding`,
/// `RefusingClass`,
/// `ScanLocation`,
/// `ScannedText` and `TreeLabelPlace` are their value types.
///     Their siblings are the crate's line classifiers,
/// which this module reaches only through `findings_in`.
/// Why:
///     The Rust scan finds the same places and prints the same words as today's TypeScript scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addedLinesIn, ... } from '@monochromatic-dev/machine-traces-in-text/ts';
/// import { findingsIn, formatFinding } from './branch-scan.ts';
/// import { classReportOf, countOfClass, readReportOf } from './branch-scan-report.ts';
/// ```
use monochromatic_machine_traces_in_text::{
    Finding,
    RefusingClass,
    ScanLocation,
    ScannedText,
    TreeLabelPlace,
    added_lines_in,
    class_report_of,
    commit_message_lines_in,
    count_of_class,
    findings_in,
    format_finding,
    new_file_names_in,
    read_report_of,
};

/// Import this crate's Git reads.
/// What:
///     `folder_git_reads_run_in` finds the checkout top,
/// `git_what_the_branch_adds` runs the three reads of what a branch adds,
///     and `places_holding_live_names` asks which lines of the tree hold a live label.
///     Their sibling is every other module of this binary.
/// Why:
///     The scan's answer rests on those four reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderGitReadsRunIn } from './folder-git-reads-run-in.ts';
/// import { gitWhatTheBranchAdds } from './branch-scan-what-a-branch-adds.ts';
/// import { placesHoldingLiveNames } from './branch-scan-tree.ts';
/// ```
use crate::answering_commands::scan_a_branch_git_reads::{
    folder_git_reads_run_in,
    git_what_the_branch_adds,
    places_holding_live_names,
};

/// Import the scan's own parser and usage text.
/// What:
///     `parse` reads the command's words into options,
///     `ScanOptions` holds what it read,
///     and `USAGE` is the page help prints.
///     Their siblings are the scan's answer and its counts.
/// Why:
///     A wrong word and help are decided before the scan reads a repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseBranchScanArguments, USAGE } from './branch-scan-main.ts';
/// ```
use crate::answering_commands::scan_a_branch_arguments::{
    ScanOptions,
    USAGE,
    parse,
};

/// What a scan exits with when it found nothing of a refusing class.
/// What:
///     This is today's `CLEAN_EXIT_STATUS` from `package/mvm/cli/src/branch-scan-exit-status.ts`.
///     Its siblings are {@link FINDINGS_EXIT_STATUS} and {@link REFUSAL_EXIT_STATUS}.
/// Why:
///     The caller tells a clean branch from a finding and from a failed read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLEAN_EXIT_STATUS = 0;
/// ```
const CLEAN_EXIT_STATUS: i32 = 0;

/// What a scan exits with when it found something of a refusing class.
/// What:
///     This is today's `FINDINGS_EXIT_STATUS`.
///     Its siblings are {@link CLEAN_EXIT_STATUS} and {@link REFUSAL_EXIT_STATUS}.
/// Why:
///     A finding is a status of its own so a round's script can tell it from a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FINDINGS_EXIT_STATUS = 1;
/// ```
const FINDINGS_EXIT_STATUS: i32 = 1;

/// What a scan exits with when it could not read the branch it was asked about.
/// What:
///     This is today's `REFUSAL_EXIT_STATUS`.
///     Its siblings are {@link CLEAN_EXIT_STATUS} and {@link FINDINGS_EXIT_STATUS}.
/// Why:
///     A failed scan never reads as a clean branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSAL_EXIT_STATUS = 2;
/// ```
const REFUSAL_EXIT_STATUS: i32 = 2;

/// What a line of a handed listing that is a note starts with.
/// What:
///     This is today's `LISTING_COMMENT_PREFIX` from `package/mvm/cli/src/branch-scan-live-listing.ts`.
///     Its sibling is every other character a name may start with.
/// Why:
///     A listing a person wrote with a note still reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LISTING_COMMENT_PREFIX = '#';
/// ```
const LISTING_COMMENT_PREFIX: char = '#';

/// Every class a scan refuses,
/// in the order the report counts them.
/// What:
///     This is today's `REFUSING_CLASSES` order from `package/mvm/cli/src/branch-scan.ts`.
///     Its sibling is each class's own name.
/// Why:
///     The report lines name the classes in this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSING_CLASSES = ['live-machine-label', 'address', 'machine-identifier', 'project-or-account', 'key', 'kept-listing'] as const;
/// ```
const REFUSING_CLASSES: [RefusingClass; 6] = [
    RefusingClass::LiveMachineLabel,
    RefusingClass::Address,
    RefusingClass::MachineIdentifier,
    RefusingClass::ProjectOrAccount,
    RefusingClass::Key,
    RefusingClass::KeptListing,
];

/// What one `scan-a-branch` call asks this program to do.
/// What:
///     `HandOver` asks `main` to start today's TypeScript program,
///     and `Answered` carries the lines and status the Rust program prints.
///     Their siblings are the `Answer` variants of the general command line,
/// which `main` handles beside these.
/// Why:
///     Only a call that needs a provider's listing must reach Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScanAnswer = { kind: 'handOver' } | { kind: 'answered'; stdout: string; stderr: string; status: number };
/// ```
pub(crate) enum ScanAnswer {
    /// A call whose listing must come from a provider.
    HandOver,
    /// A call this program answered itself.
    Answered {
        /// What:
        ///     `stdout` owns every finding line,
        ///     newline included.
        ///     Its sibling is the error stream's text.
        /// Why:
        ///     `main` writes it on standard output.
        stdout: String,
        /// What:
        ///     `stderr` owns every count and refusal line,
        ///     newline included.
        ///     Its sibling is the standard output's text.
        /// Why:
        ///     `main` writes it on standard error.
        stderr: String,
        /// What:
        ///     `status` is the scan's exit status.
        ///     Its sibling is each other command's exit status.
        /// Why:
        ///     `main` ends the process with it.
        status: i32,
    },
}

/// What one answered scan prints and the status it ends with.
/// What:
///     `ScanOutcome` holds the two streams' text and the exit status.
///     Its sibling is {@link ScanAnswer},
/// which also allows a hand-over.
/// Why:
///     The run answers these three together and `main` prints them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScanOutcome = { stdout: string; stderr: string; status: number };
/// ```
struct ScanOutcome {
    /// What:
    /// every finding line.
    /// Why:
    /// findings print on standard output.
    stdout: String,
    /// What:
    /// every count line.
    /// Why:
    /// the report prints on standard error.
    stderr: String,
    /// What:
    /// the exit status.
    /// Why:
    /// a finding,
    /// a clean branch and a refusal each end differently.
    status: i32,
}

/// What:
///     `pub(crate) fn answer(who: &WhoAsked, words: &[String]) -> ScanAnswer`
///     reads one `scan-a-branch` command line and answers it or asks for a hand-over.
/// Why:
///     `command_line_answer` reaches the scan here without starting Node for a handed listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer(words: string[]): ScanAnswer
/// ```
pub(crate) fn answer(
    who: &WhoAsked,
    words: &[String],
) -> ScanAnswer {
    let options: ScanOptions = match parse(words) {
        Ok(parsed) => parsed,
        Err(message) => return refusal(message),
    };
    if options.help {
        // What: `format!("{USAGE}\n")` adds the newline today's `console.log` prints after the usage.
        // Why:  the help line ends with a newline on standard output.
        return ScanAnswer::Answered {
            stdout: format!("{USAGE}\n"),
            stderr: String::new(),
            status: CLEAN_EXIT_STATUS,
        };
    }
    // What: `as_deref()` borrows the listing path as text without taking it out of the options.
    // Why:  the options' other fields are read by the run beside it.
    let Some(live_listing_path) = options.live_listing.as_deref() else {
        return ScanAnswer::HandOver;
    };
    return match run_scan(who, &options, live_listing_path) {
        Ok(outcome) => ScanAnswer::Answered {
            stdout: outcome.stdout,
            stderr: outcome.stderr,
            status: outcome.status,
        },
        Err(message) => refusal(message),
    };
}

/// What:
///     `fn refusal(message: String) -> ScanAnswer` builds one refusal line with today's prefix and status.
/// Why:
///     Every failure of the scan prints `mvm: ` and the message,
///     and exits with status two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(message: string): ScanAnswer { return { kind: 'answered', stdout: '', stderr: `mvm: ${message}\n`, status: REFUSAL_EXIT_STATUS }; }
/// ```
fn refusal(message: String) -> ScanAnswer {
    return ScanAnswer::Answered {
        stdout: String::new(),
        stderr: format!("mvm: {message}\n"),
        status: REFUSAL_EXIT_STATUS,
    };
}

/// What:
///     `fn run_scan(who: &WhoAsked, options: &ScanOptions, live_listing_path: &str) -> Result<ScanOutcome, String>`
///     reads the listing and the branch of who asked and builds the lines and status the scan prints.
/// Why:
///     The whole scan runs here with no provider to control,
/// read from the caller's folder and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runBranchScan({ argv, cwd, dependencies }): Promise<number>
/// ```
fn run_scan(
    who: &WhoAsked,
    options: &ScanOptions,
    live_listing_path: &str,
) -> Result<ScanOutcome, String> {
    // What: the caller's working folder, when the request names one.
    // Why:  the listing path and the branch's Git reads resolve against it.
    let working_folder: Option<&Path> = who.working_folder();
    // What: the listing path joined under the caller's folder when it is relative.
    // Why:  a relative listing is the caller's relative path, not the server's.
    let listing_path: PathBuf = match Path::new(live_listing_path).is_absolute() {
        // An absolute listing path stands on its own.
        true => PathBuf::from(live_listing_path),
        // A relative listing path resolves against the caller's folder when one is known.
        false => match working_folder {
            // The caller's folder holds the relative listing.
            Some(folder) => folder.join(live_listing_path),
            // Without a known folder the path stands as written.
            None => PathBuf::from(live_listing_path),
        },
    };
    // What: `?` unwraps an `Ok` answer and returns an `Err` early.
    // Why:  a refusal message stops the scan with today's status two.
    let live_names: Vec<String> =
        names_in_a_handed_listing(live_listing_path, listing_path.as_path())?;
    // What: the caller's folder, or a refusal when the request names none.
    // Why:  the checkout top is found from the caller's folder.
    let Some(folder) = working_folder else {
        return Err(String::from(
            "the working folder of this call is unknown, so the branch's Git reads cannot run",
        ));
    };
    let cwd: PathBuf = folder.to_path_buf();
    // What: the checkout top every Git read names with `-C`.
    // Why:  this repository's Git wrapper allows a read only at the top of the checkout.
    let repo: PathBuf = folder_git_reads_run_in(cwd.as_path());
    // What: the checkout top as text for Git's argument list and for the refusal's command line.
    // Why:  `Command::arg` takes a path, but the Git read helpers name the argument as text.
    let repo_text: String = repo.to_string_lossy().into_owned();
    // The same early return for the branch's Git answers.
    let branch = git_what_the_branch_adds(
        who,
        options.base.as_str(),
        options.head.as_str(),
        repo_text.as_str(),
    )?;
    // What: every piece of the branch's text, in today's order: added lines, new file names, message lines.
    // Why:  a finding of each kind stands at its place, and the report counts each kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const additions = [...addedLinesIn({ diff }), ...newFileNamesIn({ names }), ...commitMessageLinesIn({ log })];
    // ```
    let mut additions: Vec<ScannedText> = added_lines_in(branch.diff.as_str());
    additions.extend(new_file_names_in(branch.names.as_str()));
    additions.extend(commit_message_lines_in(branch.log.as_str()));
    let tree_places: Vec<TreeLabelPlace> = places_holding_live_names(
        who,
        live_names.as_slice(),
        repo_text.as_str(),
        options.head.as_str(),
    )?;
    let findings: Vec<Finding> = findings_with_tree_places(
        additions.as_slice(),
        live_names.as_slice(),
        tree_places.as_slice(),
    );
    // What: the standard output's text, one printed finding line per finding.
    // Why:  each finding prints on its own line.
    let mut stdout: String = String::new();
    for finding in findings.iter() {
        stdout.push_str(format_finding(finding, live_names.as_slice()).as_str());
        stdout.push('\n');
    }
    let mut stderr: String = String::new();
    stderr.push_str(
        read_report_of(
            additions.as_slice(),
            options.base.as_str(),
            options.head.as_str(),
        )
        .as_str(),
    );
    stderr.push('\n');
    let alive_count: String = counted(live_names.len(), "machines", "machine");
    stderr.push_str(format!("branch-scan: {alive_count} alive in the listing it read\n").as_str());
    for class in REFUSING_CLASSES {
        if count_of_class(class, findings.as_slice()) == 0 {
            continue;
        }
        stderr.push_str(class_report_of(class, findings.as_slice()).as_str());
        stderr.push('\n');
    }
    if findings.is_empty() {
        stderr.push_str("branch-scan: nothing of a refusing class\n");
        return Ok(ScanOutcome {
            stdout,
            stderr,
            status: CLEAN_EXIT_STATUS,
        });
    }
    let finding_count: String = counted(findings.len(), "findings", "finding");
    stderr.push_str(format!("branch-scan: {finding_count}\n").as_str());
    return Ok(ScanOutcome {
        stdout,
        stderr,
        status: FINDINGS_EXIT_STATUS,
    });
}

/// What:
///     `fn findings_with_tree_places(additions: &[ScannedText], live_names: &[String], tree_places: &[TreeLabelPlace]) -> Vec<Finding>`
///     joins the diff's findings with the tree's places and keeps each place and class once.
/// Why:
///     An added line is a line of the tree too,
///     so a label in it is found twice and a person mends it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsWithTreePlaces({ additions, liveNames, treePlaces }): Finding[]
/// ```
fn findings_with_tree_places(
    additions: &[ScannedText],
    live_names: &[String],
    tree_places: &[TreeLabelPlace],
) -> Vec<Finding> {
    let mut found: Vec<Finding> = findings_in(additions, live_names);
    for place in tree_places {
        found.push(Finding {
            class: RefusingClass::LiveMachineLabel,
            location: ScanLocation::TreeLine {
                path: place.path.clone(),
                line: place.line,
            },
        });
    }
    // What: an empty set of the places found so far.
    // Why:  a place found before is left out without reading the whole list again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = new Set<string>();
    // ```
    let mut seen: HashSet<String> = HashSet::new();
    let mut findings: Vec<Finding> = Vec::new();
    for finding in found {
        // What: the class and place as one key, such as `address\tdoc/evidence.txt:2`.
        // Why:  the same place and class must print once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = `${finding.class}\t${placeOf(finding)}`;
        // ```
        let key: String = format!(
            "{}\t{}",
            finding.class.as_str(),
            place_key(&finding.location)
        );
        if seen.insert(key) {
            findings.push(finding);
        }
    }
    return findings;
}

/// What:
///     `fn place_key(location: &ScanLocation) -> String` spells a location the way the deduplication compares it.
/// Why:
///     An added line and a tree line at the same place share one key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeKey(location): string
/// ```
fn place_key(location: &ScanLocation) -> String {
    return match location {
        ScanLocation::CommitMessageLine {
            commit,
            line,
        } => format!("commit:{commit}:{line}"),
        ScanLocation::NewFileName {
            path,
        } => format!("{path}:0"),
        ScanLocation::AddedLine {
            path,
            line,
        } => format!("{path}:{line}"),
        ScanLocation::TreeLine {
            path,
            line,
        } => format!("{path}:{line}"),
    };
}

/// What:
///     `fn names_in_a_handed_listing(reported_path: &str, path: &Path) -> Result<Vec<String>, String>` reads the labels one per line.
/// Why:
///     A listing file holds a label per line with notes starting with `#` and blank lines skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function namesInAHandedListing({ path }): Promise<string[]>
/// ```
fn names_in_a_handed_listing(
    reported_path: &str,
    path: &Path,
) -> Result<Vec<String>, String> {
    let text: String = match std::fs::read_to_string(path) {
        Ok(read) => read,
        Err(error) => {
            return Err(format!(
                "no listing could be read at {reported_path}: {}",
                listing_read_error_text(reported_path, &error)
            ));
        }
    };
    let mut names: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let name: &str = line.trim();
        if name.is_empty() {
            continue;
        }
        if name.starts_with(LISTING_COMMENT_PREFIX) {
            continue;
        }
        names.push(name.to_owned());
    }
    return Ok(names);
}

/// What:
///     `fn listing_read_error_text(path: &str, error: &std::io::Error) -> String`
///     spells a read failure the way Node's `readFile` reports it.
/// Why:
///     Today's refusal quotes the operating system's error through Node,
/// and a reader compares the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `${error.message}` from caughtValueText(error)
/// ```
fn listing_read_error_text(
    path: &str,
    error: &std::io::Error,
) -> String {
    return match error.kind() {
        ErrorKind::NotFound => {
            format!("ENOENT: no such file or directory, open '{path}'")
        }
        ErrorKind::PermissionDenied => format!("EACCES: permission denied, open '{path}'"),
        ErrorKind::NotADirectory => format!("ENOTDIR: not a directory, open '{path}'"),
        ErrorKind::IsADirectory => String::from("EISDIR: illegal operation on a directory, read"),
        _ => error.to_string(),
    };
}

/// What:
///     `fn counted(count: usize, many: &str, one: &str) -> String` joins a count with the word it takes.
/// Why:
///     The report prints `1 machine` and `2 machines` from the same count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function counted({ count, many, one }): string
/// ```
fn counted(
    count: usize,
    many: &str,
    one: &str,
) -> String {
    let word: &str = if count == 1 { one } else { many };
    return format!("{count} {word}");
}
