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
///     `BTreeMap` provide the ordered map and set types this module groups values with.
/// Why:
///     Ordered keys make report and rule output deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeMap } from 'std::collections';
/// ```
use std::collections::BTreeMap;
/// What:
///     `Path, PathBuf` name file and folder places as borrowed or owned paths.
/// Why:
///     The takeover steps pass every file and folder place as one standard path value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'std::path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `OLD_WATCHES_FILE` name the older,
///     new and kept files takeover reads and writes.
/// Why:
///     One set of names keeps the plan,
///     rename and rollback in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OLD_WATCHES_FILE } from 'crate::takeover_files';
/// ```
use crate::takeover_files::OLD_WATCHES_FILE;
/// What:
///     `OldWatchConfig, parse_old_watches` hold the older watch list,
///     rule metadata and id readers.
/// Why:
///     Takeover reads older files directly without calling the older code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OldWatchConfig, parse_old_watches } from 'crate::takeover_old';
/// ```
use crate::takeover_old::{
    OldWatchConfig,
    parse_old_watches,
};
/// What:
///     `RuleOrigin, classify_old_origin` classify which older watch or manual decision a rule came from.
/// Why:
///     Coverage and single-program answers need the rule origin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleOrigin, classify_old_origin } from 'crate::takeover_origin';
/// ```
use crate::takeover_origin::{
    RuleOrigin,
    classify_old_origin,
};
/// What:
///     `TakeoverComputation, plan_takeover, watch_can_be_scanned` compute the takeover plan and its folder,
///     program and rule values.
/// Why:
///     Dry-run and apply share one pure computation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverComputation, plan_takeover, watch_can_be_scanned } from 'crate::takeover_plan';
/// ```
use crate::takeover_plan::{
    TakeoverComputation,
    plan_takeover,
    watch_can_be_scanned,
};
/// What:
///     `ProgramObservation` group older single-program rules into one answer with its signer.
/// Why:
///     A single program keeps one decision and conflicting decisions stay unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramObservation } from 'crate::takeover_programs';
/// ```
use crate::takeover_programs::ProgramObservation;
/// What:
///     `TakeoverPlan, refused_plan` hold the report numbers and kept-reason types the plan prints.
/// Why:
///     The person confirms the same values that apply later writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan, refused_plan } from 'crate::takeover_report';
/// ```
use crate::takeover_report::{
    TakeoverPlan,
    refused_plan,
};
///     `ServiceConfiguration` holds the installed service settings takeover reads before changing them.
/// Why:
///     Rollback restores every old service setting from the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceConfiguration } from 'crate::takeover_service_settings';
/// ```
use crate::takeover_service_settings::ServiceConfiguration;
/// What:
///     `check_watch_file_trust` check the older watch file and data folder owner and rights.
/// Why:
///     An untrusted older file is refused before any takeover change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { check_watch_file_trust } from 'crate::takeover_trust';
/// ```
use crate::takeover_trust::check_watch_file_trust;
/// What:
///     `data_folder` provide the data folder,
///     elevation check and system-admin ACL helper.
/// Why:
///     Takeover runs elevated and repairs its folders through the same ACL code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { data_folder } from 'crate::win::acl';
/// ```
use crate::win::acl::data_folder;
/// What:
///     `is_elevated` tells whether planning runs with administrator rights.
/// Why:
///     Only ordinary-user planning falls back to registry reads and treats unreadable running state as false.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { is_elevated } from 'crate::win::acl';
/// ```
use crate::win::acl::is_elevated;
/// What:
///     `inspect_watches_trust, read_trusted_watches` inspect and read the trusted older watch list without following links.
/// Why:
///     Trust problems are found before JSON is parsed or anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inspect_watches_trust, read_trusted_watches } from 'crate::win::takeover_check';
/// ```
use crate::win::takeover_check::{
    inspect_watches_trust,
    read_trusted_watches,
};
/// What:
///     `configured_service, program_folder_for, service_is_running` query,
///     configure,
///     stop and start the wfwc service during takeover.
/// Why:
///     Takeover controls the same service name while replacing its programs and dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configured_service, program_folder_for, service_is_running } from 'crate::win::takeover_service';
/// ```
use crate::win::takeover_service::{
    configured_service,
    program_folder_for,
    service_is_running,
};
/// What:
///     `PresentFile, Signature, WindowsPath` provide the answer,
///     target and Windows-rule values takeover plans with.
/// Why:
///     The new service state and desired rules use the shared rule model.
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
///     `plain_path_text` turn a Windows path string into the plain path text that rules compare.
/// Why:
///     Program paths from scans and rules must use one spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plain_path_text } from 'wfwc_windows_access::path_text';
/// ```
use wfwc_windows_access::path_text::plain_path_text;
/// What:
///     `FirewallRule, firewall_rules, program_files_in_folder_report, signature_company` read,
///     change and translate Windows firewall rules and program files.
/// Why:
///     Takeover works on the exact Windows rules and plain firewall fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, firewall_rules, program_files_in_folder_report, signature_company } from 'wfwc_windows_access';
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
    let report = match program_files_in_folder_report(Path::new(root), |_found| {}, &|| {
        return false;
    }) {
        Ok(report) => report,
        Err(_) => return Vec::new(),
    };
    let mut files: Vec<PresentFile> = Vec::new();
    for item in report.files {
        let found: String = plain_path_text(item.found_path.to_string_lossy().as_ref());
        let real: String = plain_path_text(item.real_path.to_string_lossy().as_ref());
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
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let real_text: String = crate::win::runtime_files::real_path_text(path).unwrap_or_else(|_| {
        return path.to_string();
    });
    let signer: Signature = match signature_company(Path::new(path)) {
        Ok(Some(company)) => Signature::Signed {
            company,
        },
        Ok(None) => Signature::Unsigned,
        Err(_) => Signature::Unchecked,
    };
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
    let mut observations: BTreeMap<WindowsPath, ProgramObservation> = BTreeMap::new();
    for rule in old_rules {
        let RuleOrigin::Manual {
            ..
        } = classify_old_origin(rule)
        else {
            continue;
        };
        let program: &str = rule.application_name.trim();
        if program.is_empty() {
            continue;
        }
        let path: WindowsPath = WindowsPath::new(program);
        if observations.contains_key(&path) {
            continue;
        }
        if let Some(seen) = observe_program(program) {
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
    let mut scans: BTreeMap<WindowsPath, Vec<PresentFile>> = BTreeMap::new();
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
    let found = crate::win::older_service_check::detect_older_installation(current_exe)?;
    // What:
    //     `let Some(older) = found else { ... }` unwraps the found older pieces or returns no older.
    // Why:
    //     The refusal below needs the pieces and the absent case ends the plan as before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (found === null) return { kind: 'no_older' };
    // const older = found;
    // ```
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
    let watches_path: PathBuf = data.join(OLD_WATCHES_FILE);
    let watches: OldWatchConfig = if watches_path.exists() {
        let trust = inspect_watches_trust(data.as_path(), watches_path.as_path())?;
        let problems: Vec<String> = check_watch_file_trust(&trust);
        if !problems.is_empty() {
            return Ok(TakeoverPreparation::Refused {
                plan: Box::new(refused_plan(problems)),
            });
        }
        let text: String = read_trusted_watches(watches_path.as_path())?;
        match parse_old_watches(text.as_str()) {
            Ok(config) => config,
            Err(message) => {
                return Ok(TakeoverPreparation::Refused {
                    plan: Box::new(refused_plan(vec![message])),
                });
            }
        }
    } else {
        OldWatchConfig {
            version: 1,
            watches: Vec::new(),
        }
    };
    let elevated: bool = is_elevated();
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
    let old_service_was_running: bool = if elevated {
        service_is_running()?
    } else {
        service_is_running().unwrap_or_default()
    };
    let old_rules: Vec<FirewallRule> =
        firewall_rules().map_err(|error| return error.to_string())?;
    let folder_scans = scan_folders(&watches);
    let observations = collect_observations(old_rules.as_slice());
    let computation: TakeoverComputation = plan_takeover(
        &watches,
        old_rules.as_slice(),
        &folder_scans,
        &observations,
        0,
        0,
    );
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
