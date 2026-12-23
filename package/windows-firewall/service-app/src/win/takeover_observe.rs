//! What:
//!     Reading the older watch file,
//!     scanning its folders,
//!     looking up single-program signers and computing the takeover plan.
//! Why:
//!     Dry-run and apply both start from this one observation of the PC.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function prepareTakeover(currentExe: string, programFolder?: string): TakeoverPreparation
//! ```

/// What:
///     `BTreeMap` is the standard library's ordered map:
///     owned keys with a value each,
///     kept sorted by key.
///     Its siblings are `HashMap` (hashed,
///     unsorted) and `BTreeSet` (sorted unique keys with no values).
/// Why:
///     The folder scans and program observations in this module are keyed by `WindowsPath`
///     and read back by the planner,
///     so sorted keys keep the report and rule order stable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `Map`, sorted by key when read.
/// const scans = new Map<string, PresentFile[]>();
/// ```
use std::collections::BTreeMap;
/// What:
///     `Path` is the standard library's borrowed file-system path and `PathBuf` is its owned sibling,
///     as `&str` and `String` are for text.
/// Why:
///     `prepare_takeover` takes borrowed `&Path` arguments and stores the data and program folders
///     as owned `PathBuf`,
///     while the folder walk and signature reader take a borrowed `Path`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `OLD_WATCHES_FILE` is the older version's watch-list file name `watches.json`
///     from `src/takeover_files.rs`.
/// Why:
///     This module joins that name onto the service data folder to look for the older watch list
///     it must trust and parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OLD_WATCHES_FILE } from './takeover_files.ts';
/// ```
use crate::takeover_files::OLD_WATCHES_FILE;
/// What:
///     `OldWatchConfig` is the parsed version 1 watch list with its watch entries and manual metadata,
///     and `parse_old_watches` turns that file's JSON text into it.
/// Why:
///     This module parses the trusted watch text itself,
///     and uses an empty version 1 config when the file is absent,
///     which folder scanning and the planner then consume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OldWatchConfig, parseOldWatches } from './takeover_old.ts';
/// ```
use crate::takeover_old::{
    OldWatchConfig,
    parse_old_watches,
};
/// What:
///     `RuleOrigin` says whether an older Windows rule came from a folder watch,
///     a manual rule or another source,
///     and `classify_old_origin` reads that origin from one rule.
/// Why:
///     `collect_observations` reads signers only for `RuleOrigin::Manual` rules,
///     because only single-program rules need a looked-up signer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleOrigin, classifyOldOrigin } from './takeover_origin.ts';
/// ```
use crate::takeover_origin::{
    RuleOrigin,
    classify_old_origin,
};
/// What:
///     `TakeoverComputation` holds the planner's report counts,
///     new answers,
///     present rows,
///     desired rules and old-rule groups;
///     `plan_takeover` computes it from the watches,
///     old rules,
///     folder scans and observations;
///     `watch_can_be_scanned` says whether one watch has what a folder scan needs.
/// Why:
///     `prepare_takeover` runs the one pure plan after scanning folders and reading signers,
///     and keeps the computation for both the dry-run report and apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverComputation, planTakeover, watchCanBeScanned } from './takeover_plan.ts';
/// ```
use crate::takeover_plan::{
    TakeoverComputation,
    plan_takeover,
    watch_can_be_scanned,
};
/// What:
///     `ProgramObservation` is the looked-up signer and real path of one existing single program.
/// Why:
///     `collect_observations` fills a map of them by path
///     so the plan gives each single-program answer its signer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramObservation } from './takeover_programs.ts';
/// ```
use crate::takeover_programs::ProgramObservation;
/// What:
///     `TakeoverPlan` is the report record with the trust state,
///     problem lists and rule and folder counts,
///     and `refused_plan` builds one marked untrusted that carries the problems and leaves counts at zero.
/// Why:
///     The refused variant of `TakeoverPreparation` carries one boxed plan for an untrusted watch file,
///     another program's service or unparseable watch JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan, refusedPlan } from './takeover_report.ts';
/// ```
use crate::takeover_report::{
    TakeoverPlan,
    refused_plan,
};
/// What:
///     `ServiceConfiguration` holds the installed wfwc service settings:
///     service and start type,
///     binary path,
///     dependencies,
///     display name and failure policy.
/// Why:
///     `prepare_takeover` reads the old settings once into `TakeoverReady`
///     so rollback restores each of them from the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceConfiguration } from './takeover_service_settings.ts';
/// ```
use crate::takeover_service_settings::ServiceConfiguration;
/// What:
///     `check_watch_file_trust` lists every reason the older watch file and data folder
///     must not be trusted,
///     read from the owner,
///     rights and link facts of a `WatchFileTrust`.
/// Why:
///     A non-empty list refuses the plan before the watch JSON is parsed or anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkWatchFileTrust } from './takeover_trust.ts';
/// ```
use crate::takeover_trust::check_watch_file_trust;
/// What:
///     `data_folder` returns the service data folder path,
///     `%ProgramData%\wfwc` as Windows names it.
/// Why:
///     This module looks for the older watch list inside that folder
///     and stores the folder in `TakeoverReady` for the prepared files later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dataFolder } from './acl.ts';
/// ```
use crate::win::acl::data_folder;
/// What:
///     `is_elevated` tells whether this process runs with administrator rights.
/// Why:
///     An ordinary user running `takeover-plan` falls back to the readable service registry key
///     and reads the running state as false,
///     while an elevated plan propagates both errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isElevated } from './acl.ts';
/// ```
use crate::win::acl::is_elevated;
/// What:
///     `inspect_watches_trust` gathers the owner,
///     rights and link facts of the data folder and watch file,
///     and `read_trusted_watches` reads the watch file text without following links.
/// Why:
///     This module checks the trust facts before trusting the JSON,
///     then reads the text once the check passed and parses it into `OldWatchConfig`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inspectWatchesTrust, readTrustedWatches } from './takeover_check.ts';
/// ```
use crate::win::takeover_check::{
    inspect_watches_trust,
    read_trusted_watches,
};
/// What:
///     `configured_service` reads the installed wfwc service settings,
///     `program_folder_for` resolves the folder holding the service program from an override or the installed path,
///     and `service_is_running` says whether the service is started.
/// Why:
///     The preparation needs the old settings for rollback,
///     the program folder apply swaps
///     and whether the old service was running before it is stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configuredService, programFolderFor, serviceIsRunning } from './takeover_service.ts';
/// ```
use crate::win::takeover_service::{
    configured_service,
    program_folder_for,
    service_is_running,
};
/// What:
///     `PresentFile` is one known program file with its path,
///     real path and signer;
///     `Signature` is that signer:
///     signed by a company,
///     unsigned or not checked yet;
///     and `WindowsPath` is a normalized Windows path string.
/// Why:
///     Folder scans build `PresentFile` rows with `Unchecked` signers and key their scans by `WindowsPath`,
///     while `observe_program` records each of the three `Signature` states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentFile, Signature, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    PresentFile,
    Signature,
    WindowsPath,
};
/// What:
///     `plain_path_text` turns a Windows path string into the plain spelling rules compare paths with.
/// Why:
///     The found and real paths of a folder scan are stored as `WindowsPath` in that spelling,
///     so they match the paths the older rules carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plainPathText } from 'wfwc_windows_access/path_text';
/// ```
use wfwc_windows_access::path_text::plain_path_text;
/// What:
///     `FirewallRule` is the plain record of one Windows firewall rule;
///     `firewall_rules` lists every rule Windows currently holds;
///     `program_files_in_folder_report` walks one folder for `.exe` files,
///     reporting progress and asking a callback whether the search was cancelled;
///     and `signature_company` reads the named signer of one program file.
/// Why:
///     The plan classifies the exact current rules,
///     scans watched folders for programs
///     and looks up each existing single program's signer through these calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, firewallRules, programFilesInFolderReport, signatureCompany } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    firewall_rules,
    program_files_in_folder_report,
    signature_company,
};

/// What:
///     `TakeoverReady` holds the computed plan and the facts apply must store.
/// Why:
///     One preparation feeds both the dry-run report and the journal about to be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverReady = { computation: TakeoverComputation; oldWatches: OldWatchConfig;
///   oldRules: FirewallRule[]; dataFolder: string; programFolder: string;
///   oldServiceWasRunning: boolean; oldServiceConfiguration: ServiceConfiguration };
/// ```
pub(crate) struct TakeoverReady {
    /// The pure answers,
    /// present rows,
    /// desired rules and old-rule groups.
    pub computation: TakeoverComputation,
    /// The data folder holding old and new data files.
    pub data_folder: PathBuf,
    /// The install folder holding old and new program files.
    pub program_folder: PathBuf,
    /// Whether the old service was running when takeover began.
    pub old_service_was_running: bool,
    /// The old service settings to restore on rollback.
    pub old_service_configuration: ServiceConfiguration,
}

/// What:
///     `TakeoverPreparation` is the result of observing an installation before changes.
/// Why:
///     The command can say there is no older version,
///     refuse an untrusted one with its problems,
///     or confirm a ready plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverPreparation =
///   | { kind: 'no_older' } | { kind: 'refused'; plan: TakeoverPlan }
///   | { kind: 'ready'; ready: TakeoverReady };
/// ```
pub(crate) enum TakeoverPreparation {
    /// No older wfwc installation was found.
    NoOlder,
    /// The older watch list was refused untrusted or unreadable.
    Refused {
        /// The refused plan with every problem listed.
        plan: Box<TakeoverPlan>,
    },
    /// The plan is ready for dry-run display or apply.
    Ready {
        /// The observed takeover values ready to confirm.
        ready: Box<TakeoverReady>,
    },
}

/// What:
///     `scan_folder` lists one folder's programs as present rows without signatures.
/// Why:
///     Folder answers cover every program under the folder and need no signer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanFolder(root: string): PresentFile[]
/// ```
fn scan_folder(root: &str) -> Vec<PresentFile> {
    // What:
    //     `match` reads the `Result` of the folder walk: `Ok(report)` binds the report,
    //     while `Err(_)` drops the error and returns an empty list early.
    //     `Path::new(root)` lends the text as a borrowed `Path`.
    //     `|_found| {}` is a closure, a function written inline;
    //     `&|| { return false; }` borrows a second, argumentless closure that never cancels.
    // Why:
    //     An unreadable folder is treated as having no programs to report,
    //     so one bad folder does not refuse the whole takeover plan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let report: FolderWalk;
    // try {
    //   report = programFilesInFolderReport(root, (found) => {}, () => false);
    // } catch {
    //   return [];
    // }
    // ```
    let report = match program_files_in_folder_report(Path::new(root), |_found| {}, &|| {
        return false;
    }) {
        Ok(report) => report,
        Err(_) => return Vec::new(),
    };
    // What:
    //     `Vec::new()` builds an empty owned growable list
    //     (siblings: `&[T]`, a borrowed slice, and `[T; N]`, a fixed-size array);
    //     `mut` makes the binding writable so rows can be pushed.
    // Why:
    //     The scan's `PresentFile` rows are collected here until the list is returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: PresentFile[] = [];
    // ```
    let mut files: Vec<PresentFile> = Vec::new();
    // What:
    //     `for item in report.files` takes ownership of each item of the owned `Vec`,
    //     unlike JS `for...of` over an array, which lends each element.
    // Why:
    //     Each reported file is converted once into one `PresentFile` row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of report.files) {
    // ```
    for item in report.files {
        // What:
        //     `.to_string_lossy()` borrows the path text, replacing non-Unicode bytes with `U+FFFD`,
        //     `.as_ref()` reborrows that text as `&str` for `plain_path_text`,
        //     and `plain_path_text` returns an owned normalized `String`.
        // Why:
        //     Windows paths are UTF-16 and may not convert cleanly,
        //     and rule paths are compared in the plain spelling `plain_path_text` produces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found: string = plainPathText(item.foundPath.toString());
        // ```
        let found: String = plain_path_text(item.found_path.to_string_lossy().as_ref());
        // `.to_string_lossy().as_ref()` is the same conversion for the file's real path.
        let real: String = plain_path_text(item.real_path.to_string_lossy().as_ref());
        // What:
        //     `PresentFile { ... }` builds one row with the found and real paths as `WindowsPath`
        //     and the `Signature::Unchecked` variant, which marks a signer not read yet.
        //     `.as_str()` lends the owned `String` text for the `WindowsPath` copy.
        // Why:
        //     Folder answers need known programs but no signer,
        //     so the scan records every file without reading a signature.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // files.push({ path: WindowsPath(found), realPath: WindowsPath(real), signer: { kind: 'unchecked' } });
        // ```
        files.push(PresentFile {
            path: WindowsPath::new(found.as_str()),
            real_path: WindowsPath::new(real.as_str()),
            signer: Signature::Unchecked,
        });
    }
    return files;
}

/// What:
///     `observe_program` reads an existing single program's signer and real path.
/// Why:
///     A single program answer keeps its looked-up signer and absent programs stay without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function observeProgram(path: string): ProgramObservation | null
/// ```
fn observe_program(path: &str) -> Option<ProgramObservation> {
    // What:
    //     `std::fs::metadata(path)` returns `Result<Metadata, io::Error>`.
    //     `.ok()` turns it into an `Option`, dropping the error,
    //     and `?` returns `None` from this function when the option is absent,
    //     so the lines below see a `Metadata` value.
    // Why:
    //     A missing or unreadable program gets no observation,
    //     so its rule is kept without a signer instead of failing the takeover plan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = fs.statSync(path, { throwIfNoEntry: false });
    // if (metadata === undefined) return null;
    // ```
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    // What:
    //     `.unwrap_or_else(|_| { return path.to_string(); })` extracts the `Ok` text,
    //     or runs the `|_|` closure on the dropped error to produce a fallback.
    //     `.to_string()` copies the borrowed `&str` into an owned `String`.
    // Why:
    //     A program whose real path cannot be resolved is treated as its own real path,
    //     so the observation still names a program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realText: string = realPathText(path) ?? path;
    // ```
    let real_text: String = crate::win::runtime_files::real_path_text(path).unwrap_or_else(|_| {
        return path.to_string();
    });
    // What:
    //     `match signature_company(...)` reads a `Result<Option<String>, AccessError>`:
    //     `Ok(Some(company))` is a signed file and builds the `Signature::Signed { company }` variant,
    //     `Ok(None)` is a readable file with no signer and gives `Signature::Unsigned`,
    //     and `Err(_)` drops the error and gives `Signature::Unchecked`.
    // Why:
    //     The three signer states keep a signed file apart from an unsigned one and an unread one,
    //     which is what the new single-program answer records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let signer: Signature;
    // try {
    //   const company = signatureCompany(path);
    //   signer = company === null ? { kind: 'unsigned' } : { kind: 'signed', company };
    // } catch {
    //   signer = { kind: 'unchecked' };
    // }
    // ```
    let signer: Signature = match signature_company(Path::new(path)) {
        Ok(Some(company)) => Signature::Signed {
            company,
        },
        Ok(None) => Signature::Unsigned,
        Err(_) => Signature::Unchecked,
    };
    // What:
    //     `Some(ProgramObservation { ... })` builds the present variant of `Option`
    //     around the observation, with the signer and the real path wrapped in its own `Some`.
    //     `.as_str()` lends the owned `String` text for the `WindowsPath` copy.
    // Why:
    //     The program file exists and was examined, so the planner can use its signer and real path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { signer, realPath: realText };
    // ```
    return Some(ProgramObservation {
        signer,
        real_path: Some(WindowsPath::new(real_text.as_str())),
    });
}

/// What:
///     `collect_observations` reads signers for every program an older manual rule names.
/// Why:
///     The new program answer records the valid signer once at takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectObservations(oldRules: FirewallRule[]): Map<string, ProgramObservation>
/// ```
fn collect_observations(old_rules: &[FirewallRule]) -> BTreeMap<WindowsPath, ProgramObservation> {
    // What:
    //     `BTreeMap::new()` builds an empty owned ordered map keyed by `WindowsPath`.
    // Why:
    //     One entry per program path holds its looked-up observation for the planner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observations = new Map<string, ProgramObservation>();
    // ```
    let mut observations: BTreeMap<WindowsPath, ProgramObservation> = BTreeMap::new();
    // `for rule in old_rules` walks the borrowed slice, lending each `FirewallRule` to the loop body.
    for rule in old_rules {
        // What:
        //     `let RuleOrigin::Manual { .. } = ... else { continue; }` is a `let`-`else`:
        //     the pattern must match or the `else` branch runs;
        //     `{ .. }` ignores the variant's fields because only the variant name matters here.
        // Why:
        //     Watch and other rules get no signer lookup; only manual single-program rules do.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (classifyOldOrigin(rule).kind !== 'manual') continue;
        // ```
        let RuleOrigin::Manual {
            ..
        } = classify_old_origin(rule)
        else {
            continue;
        };
        // What:
        //     `.trim()` returns a borrowed `&str` slice without leading and trailing spaces,
        //     so no copy is made; `&str` is the borrowed text sibling of `String`.
        // Why:
        //     An empty application name is not a program path, so it is skipped next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program: string = rule.applicationName.trim();
        // ```
        let program: &str = rule.application_name.trim();
        if program.is_empty() {
            continue;
        }
        let path: WindowsPath = WindowsPath::new(program);
        if observations.contains_key(&path) {
            // `&path` lends the key read-only to the lookup, while `path` is still owned for the insert.
            continue;
        }
        // What:
        //     `if let Some(seen) = ...` runs the block only when `observe_program` returns the present
        //     `Option` variant, binding the observation to `seen`.
        // Why:
        //     A program that does not exist or cannot be read gets no entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seen = observeProgram(program);
        // if (seen !== null) observations.set(path, seen);
        // ```
        if let Some(seen) = observe_program(program) {
            // `observations.insert(path, seen)` moves the key and value into the map, taking ownership.
            observations.insert(path, seen);
        }
    }
    return observations;
}

/// What:
///     `scan_folders` scans each folder that can become a new folder answer once.
/// Why:
///     Present rows for existing programs let new rules replace covered older ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanFolders(watches: OldWatchConfig): Map<string, PresentFile[]>
/// ```
fn scan_folders(watches: &OldWatchConfig) -> BTreeMap<WindowsPath, Vec<PresentFile>> {
    // `BTreeMap::new()` starts the empty ordered map of folder root to its scanned rows.
    let mut scans: BTreeMap<WindowsPath, Vec<PresentFile>> = BTreeMap::new();
    // `&watches.watches` lends the watch list read-only, so the caller keeps its config after the scans.
    for watch in &watches.watches {
        if !watch_can_be_scanned(watch) {
            continue;
        }
        let root: WindowsPath = WindowsPath::new(watch.root.as_str());
        if scans.contains_key(&root) {
            continue;
        }
        if !Path::new(watch.root.as_str()).is_dir() {
            continue;
        }
        // `.as_str()` lends the owned root `String`, and `insert` moves the key and rows into the map.
        scans.insert(root, scan_folder(watch.root.as_str()));
    }
    return scans;
}

/// What:
///     `prepare_takeover` checks for an older install and computes the full takeover plan.
/// Why:
///     Nothing changes here;
///     every later step uses this plan or its journal copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareTakeover(currentExe: string, programFolder?: string): TakeoverPreparation
/// ```
pub(crate) fn prepare_takeover(
    current_exe: &Path,
    program_folder_override: Option<&Path>,
) -> Result<TakeoverPreparation, String> {
    // What:
    //     `?` after `detect_older_installation(current_exe)` returns the error early as `Err(String)`
    //     when the check fails, and unwraps the `Ok` value otherwise.
    // Why:
    //     A failed check stops takeover before anything is planned or changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = detectOlderInstallation(currentExe); // throws on failure
    // ```
    let found = crate::win::older_service_check::detect_older_installation(current_exe)?;
    // `let Some(older) = found else` binds the found older pieces, or returns the no-older plan.
    let Some(older) = found else {
        return Ok(TakeoverPreparation::NoOlder);
    };
    // What:
    //     `other_service_problem(&older)` asks whether the wfwc service runs another program.
    // Why:
    //     Takeover must refuse another program's service instead of replacing that program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const another = otherServiceProblem(older);
    // ```
    let another_program: Option<String> = crate::older_installation::other_service_problem(&older);
    // What:
    //     `if let Some(problem)` runs when the service points at another executable.
    // Why:
    //     The plan then carries that one problem and no counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (another !== undefined) {
    //   return { kind: 'refused', plan: refusedPlan([another]) };
    // }
    // ```
    if let Some(problem) = another_program {
        // What:
        //     `Box::new(refused_plan(vec![problem]))` boxes the refused report.
        // Why:
        //     The preparation value stays small because its ready variant is the large one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'refused', plan: refusedPlan([problem]) };
        // ```
        return Ok(TakeoverPreparation::Refused {
            plan: Box::new(refused_plan(vec![problem])),
        });
    }
    let data: PathBuf = data_folder();
    // What:
    //     `data.join(OLD_WATCHES_FILE)` appends the file name to the owned folder path
    //     and returns a new owned `PathBuf`.
    // Why:
    //     The older watch list is looked for under the service data folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watchesPath: string = path.join(data, OLD_WATCHES_FILE);
    // ```
    let watches_path: PathBuf = data.join(OLD_WATCHES_FILE);
    let watches: OldWatchConfig = if watches_path.exists() {
        // What:
        //     `.as_path()` lends an owned `PathBuf` as a borrowed `&Path` for the call,
        //     and `?` returns the error text early when the inspection fails.
        // Why:
        //     The inspection reads the folder and file without changing either.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trust = inspectWatchesTrust(data, watchesPath);
        // ```
        let trust = inspect_watches_trust(data.as_path(), watches_path.as_path())?;
        // `&trust` lends the collected trust facts so the check can list its problems.
        let problems: Vec<String> = check_watch_file_trust(&trust);
        if !problems.is_empty() {
            return Ok(TakeoverPreparation::Refused {
                plan: Box::new(refused_plan(problems)),
            });
        }
        let text: String = read_trusted_watches(watches_path.as_path())?;
        // `match` reads the parse result: a config is used, a message becomes one refused plan.
        match parse_old_watches(text.as_str()) {
            Ok(config) => config,
            Err(message) => {
                return Ok(TakeoverPreparation::Refused {
                    plan: Box::new(refused_plan(vec![message])),
                });
            }
        }
    } else {
        // A missing watch list is an empty version 1 config, so the plan sees no folder watches.
        OldWatchConfig {
            version: 1,
            watches: Vec::new(),
        }
    };
    let elevated: bool = is_elevated();
    // `match` on `configured_service()` keeps the installed settings; an absent service is an error.
    let old_service_configuration: ServiceConfiguration = match configured_service() {
        Ok(Some(configuration)) => configuration,
        Ok(None) => return Err("the older wfwc service is not installed".to_string()),
        Err(error) => {
            if elevated {
                return Err(error);
            }
            match crate::win::service_registry::service_configuration()? {
                Some(configuration) => configuration,
                None => return Err("the older wfwc service is not installed".to_string()),
            }
        }
    };
    let program_folder: PathBuf = program_folder_for(program_folder_override)?;
    // What:
    //     `.unwrap_or_default()` extracts the `Ok(bool)` from the service query,
    //     or drops the error and uses `false`, the default for `bool`.
    // Why:
    //     An ordinary user cannot query the service state, so the plan records false rather than failing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let running = false;
    // try { running = serviceIsRunning(); } catch { running = false; }
    // ```
    let old_service_was_running: bool = if elevated {
        service_is_running()?
    } else {
        service_is_running().unwrap_or_default()
    };
    // What:
    //     `.map_err(|error| return error.to_string())` turns the access error into an owned `String`
    //     with `to_string()`, and `?` returns it early as this function's error.
    // Why:
    //     The preparation error channel is `String`, so the Windows error is passed on as its message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldRules: FirewallRule[] = firewallRules(); // throws the message
    // ```
    let old_rules: Vec<FirewallRule> =
        firewall_rules().map_err(|error| return error.to_string())?;
    // One scan per scannable folder and one signer per manual program feed the planner below.
    let folder_scans = scan_folders(&watches);
    let observations = collect_observations(old_rules.as_slice());
    // What:
    //     `plan_takeover(..., 0, 0)` runs the pure planner on borrowed inputs;
    //     its last two values are the time and boot count it checks expiries against.
    // Why:
    //     Every takeover answer ends never, so no answer depends on a clock time or a boot count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const computation = planTakeover(watches, oldRules, folderScans, observations, 0, 0);
    // ```
    let computation: TakeoverComputation = plan_takeover(
        &watches,
        old_rules.as_slice(),
        &folder_scans,
        &observations,
        0,
        0,
    );
    // What:
    //     `Ok(TakeoverPreparation::Ready { ready: Box::new(TakeoverReady { ... }) })` builds the ready
    //     variant, boxes its large value and wraps it in the success variant of `Result`.
    // Why:
    //     Boxing keeps the enum small because `TakeoverReady` is its largest variant,
    //     and the command reads these values to report and apply the plan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'ready', ready: { computation, dataFolder: data, programFolder,
    //   oldServiceWasRunning, oldServiceConfiguration } };
    // ```
    return Ok(TakeoverPreparation::Ready {
        ready: Box::new(TakeoverReady {
            computation,
            data_folder: data,
            program_folder,
            old_service_was_running,
            old_service_configuration,
        }),
    });
}
