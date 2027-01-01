//! What:
//!  The pnpm repair:
//! `pnpm install --offline --frozen-lockfile` in a new worktree whose `node_modules` was copied.
//! Why:
//!  pnpm's links reach its store by a path counted in directory levels from the project,
//! so a copy at another depth holds links that are dead or,
//! worse,
//! resolve through a parent directory's `node_modules` to the source's packages.
//! pnpm rewrites its own layout for the new location in about the time of a no-op install.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finding = await repairPnpm(destination, environment); // undefined when pnpm has nothing to relink
//! ```

use crate::repairing_installed_packages::package_repair_command::{
    run_refused,
    run_tool_awaiting,
};
use crate::repairing_installed_packages::package_repair_command_finding_the_program::find_program;
use crate::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
    finding_from,
    missing_tool,
};
use crate::repairing_installed_packages::package_repair_request::RepairEnvironment;
/// Whether the directory the relink writes in is still inside the worktree it serves.
use crate::repairing_installed_packages::package_repair_touches_only_its_own_worktree::is_inside_the_worktree;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::shell_quotes::shell_quote;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::{
    ToolCommand,
    ToolLimits,
    ToolRun,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Instant;

/// The program the person's environment resolves;
/// in this repository a shadow that checks manifests,
/// then runs pnpm.
const PROGRAM: &str = "pnpm";

/// The file that names the packages the layout is built from.
const LOCKFILE: &str = "pnpm-lock.yaml";

/// The directory pnpm links packages into.
const MODULES: &str = "node_modules";

/// The arguments of the relink:
/// no network,
/// and no change to the lockfile.
const ARGUMENTS: &[&str] = &["install", "--offline", "--frozen-lockfile"];

/// The arguments of the one online install that follows an offline install whose metadata is missing:
/// the network may fetch the missing mirrors,
/// and the frozen lockfile still decides what pnpm accepts.
const ONLINE_ARGUMENTS: &[&str] = &["install", "--frozen-lockfile"];

/// What:
///  The pnpm error code its offline cache raises for a package mirror it does not hold.
/// Why:
///  Only this refusal allows the wrapper to use the network once;
///  an offline tarball refusal or any other failure stays offline.
///  Taken from pnpm 12.30.1,
///  the release `chromapm.lock.json` pins:
///  its installed binary carries the source path
///  `pnpm/crates/resolving-npm-resolver/src/fetch_full_metadata_cached.rs`
///  and this error code beside `NoOfflineMeta`.
const NO_OFFLINE_META_CODE: &str = "ERR_PNPM_NO_OFFLINE_META";

/// What:
///  The words pnpm prints before the package whose mirror is missing.
/// Why:
///  The package name is read from pnpm's own sentence,
///  so the line and the record name the package pnpm refused.
///  Taken from the installed pnpm 12.30.1 binary's own embedded strings beside `NoOfflineMeta`.
const RESOLVE_BEFORE_PACKAGE: &str = "Failed to resolve ";

/// What:
///  The words pnpm prints after the package whose mirror is missing.
/// Why:
///  They end the package name without depending on its scope or length.
///  Taken from the installed pnpm 12.30.1 binary's own embedded strings beside `NoOfflineMeta`.
const RESOLVE_AFTER_PACKAGE: &str = " in package mirror ";

/// What:
///  The command a person runs to do what the repair could not,
/// from any directory.
/// Why:
///   `--dir` names the worktree,
/// so the printed line works wherever it is pasted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manualCommand(destination: string): string;
/// ```
pub fn manual_command(destination: &Path) -> String {
    return format!(
        "{PROGRAM} --dir {} {}",
        shell_quote(destination.as_os_str().as_encoded_bytes()),
        ARGUMENTS.join(" ")
    );
}

/// What:
///  The package pnpm could not resolve offline,
///  when `reason` is an offline metadata refusal.
/// Why:
///   Only a missing metadata mirror lets the wrapper fetch once,
///   and the person is owed the package name pnpm named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingMetadataPackage(reason: string): string | undefined;
/// ```
pub(crate) fn missing_metadata_package(reason: &str) -> Option<String> {
    // What: the text from the error code on, or nothing when this is another refusal.
    // Why:  every other offline failure must leave the network alone.
    // In TS: `const stated = reason.indexOf(NO_OFFLINE_META_CODE); if (stated < 0) return undefined;`
    let stated: usize = reason.find(NO_OFFLINE_META_CODE)?;
    // What: the text after the error code, where pnpm writes `Failed to resolve <package> in package mirror <path>`.
    // Why:  the package is held between those two phrases in pnpm's own sentence.
    // In TS: `const rest = reason.slice(stated);`
    let rest: &str = &reason[stated..];
    // What: where the package name starts after `Failed to resolve `.
    // Why:  a refusal without that sentence names no package we can report.
    // In TS: `const start = rest.indexOf(RESOLVE_BEFORE_PACKAGE); if (start < 0) return undefined;`
    let before: usize = rest.find(RESOLVE_BEFORE_PACKAGE)?;
    // What: the part that starts with the package name.
    // Why:  the next phrase ends the name, so no package format needs parsing.
    // In TS: `const named = rest.slice(start + RESOLVE_BEFORE_PACKAGE.length);`
    let named: &str = &rest[before + RESOLVE_BEFORE_PACKAGE.len()..];
    // What: where the package name ends before ` in package mirror `.
    // Why:  pnpm's own suffix bounds the name even when it holds a scope or a slash.
    // In TS: `const end = named.indexOf(RESOLVE_AFTER_PACKAGE); if (end < 0) return undefined;`
    let end: usize = named.find(RESOLVE_AFTER_PACKAGE)?;
    // What: the package name pnpm printed, trimmed of surrounding spacing.
    // Why:  an empty name names nothing a person can act on.
    // In TS: `const package = named.slice(0, end).trim(); return package === '' ? undefined : package;`
    let package: &str = named[..end].trim();
    // What: no name when pnpm's sentence held no package.
    // Why:  an empty name names nothing a person can act on.
    // In TS: `if (package === '') return undefined;`
    if package.is_empty() {
        return None;
    }
    // What: the package name as owned text.
    // Why:  the report and the record outlive pnpm's output buffer.
    // In TS: `return package;`
    return Some(package.to_owned());
}

/// What:
///  The one online command that fetches metadata an offline mirror lacks and relinks the worktree.
/// Why:
///  A notice that names the offline command would send a person back to the refusal that failed,
///  so a missing metadata mirror names this command instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onlineManualCommand(destination: string): string;
/// ```
pub fn online_manual_command(destination: &Path) -> String {
    return format!(
        "{PROGRAM} --dir {} {}",
        shell_quote(destination.as_os_str().as_encoded_bytes()),
        ONLINE_ARGUMENTS.join(" ")
    );
}

/// What:
///  One relink of a worktree's `node_modules`,
/// with everything its start and its report need.
/// Why:
///  The worktree is looked at once,
/// and the two faces of the repair
/// (`repair_pnpm` and `repair_pnpm_awaiting`) then differ only in how they wait for the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Relink = { program: string; command: ToolCommand; manual: string; limits: ToolLimits };
/// ```
struct Relink {
    /// The pnpm the person's search path resolved.
    program: PathBuf,
    /// What it is started with and where.
    command: ToolCommand,
    /// The command a person runs to do what the repair could not.
    manual: String,
    /// The two bounds the tool runs under.
    limits: ToolLimits,
}

/// What a pnpm repair is,
/// once the worktree has been looked at.
/// Why:
///  The three answers differ in what they start and report,
/// and the lookup that decides between them reads nothing
///  that waits,
/// so both faces make it before they wait for anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PnpmRepair = { kind: 'nothing' } | { kind: 'noPnpm'; finding: Finding } | { kind: 'relink'; work: Relink };
/// ```
enum PnpmRepair {
    /// There is no lockfile or no `node_modules`,
    /// so no tool runs and nothing is reported.
    NothingToDo,
    /// The worktree needs a relink and the environment provides no pnpm;
    /// the finding names the command to run.
    NoPnpm(Finding),
    /// The relink to start.
    Relink(Relink),
}

/// What:
///  What the pnpm repair of `destination` is,
/// decided from the worktree and the search path alone.
/// Why:
///  Both faces decide it the same way before they wait,
/// so neither can start a tool the other would not.
/// A `node_modules` that a link carries out of the worktree is the checkout's state,
/// not the worktree's,
/// so no install runs for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareRelink(destination: string, environment: RepairEnvironment): PnpmRepair;
/// ```
fn prepare_relink(
    destination: &Path,
    environment: &RepairEnvironment,
) -> PnpmRepair {
    let modules: PathBuf = destination.join(MODULES);
    if !destination.join(LOCKFILE).is_file() || !modules.is_dir() {
        tracing::debug!(
            tag = "packageRepairPnpm",
            message = format!(
                "{}: no lockfile or no node_modules, nothing to relink",
                destination.display()
            )
            .as_str(),
        );
        return PnpmRepair::NothingToDo;
    }
    // A copied `node_modules` can be a link to the source checkout's, and an install here would rewrite that directory's
    //  files in the checkout this repair does not serve.
    if !is_inside_the_worktree(destination, modules.as_path()) {
        tracing::debug!(tag = "packageRepairPnpm", message = format!("{}: node_modules is a link that leaves the worktree, so the relink would rewrite another directory's files and nothing was started", destination.display()).as_str(),
        );
        return PnpmRepair::NothingToDo;
    }
    let manual: String = manual_command(destination);
    let Some(program) = find_program(PROGRAM, environment.path(), &environment.start_directory)
    else {
        return PnpmRepair::NoPnpm(missing_tool(Tool::Pnpm, PROGRAM, manual.as_str()));
    };
    let command: ToolCommand = ToolCommand {
        arguments: ARGUMENTS.iter().map(OsString::from).collect(),
        directory: PathBuf::from(destination),
        set: crate::repairing_installed_packages::package_repair_request::with_the_persons_path(
            environment,
        ),
    };
    return PnpmRepair::Relink(Relink {
        program,
        command,
        manual,
        limits: environment.limits(),
    });
}

/// What:
///  What the worktree needs of the pnpm repair,
/// decided from the worktree and the search path alone.
/// Why:
///   The add no longer runs the relink itself,
/// so it asks this before it writes the record the service runs:
/// a worktree with no layout to relink leaves no work,
/// and one whose pnpm is missing gets the line that names the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PnpmNeed = 'nothing' | 'needed' | { missing: Finding };
/// ```
pub(crate) enum PnpmNeed {
    /// There is no lockfile or no `node_modules`,
    /// so no relink is needed.
    Nothing,
    /// The relink is needed and the search path provides pnpm;
    /// running it is the commit service's work.
    Needed,
    /// The relink is needed and the search path provides no pnpm;
    /// the finding names the command to run.
    NoProgram(Finding),
}

/// What:
///  What this tool's part of a worktree's repair is,
/// before anything is started.
/// Why:
///  Both faces of the repair decide it the same way,
/// so a worktree the add hands over is one the repair would have relinked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const needOf = (destination, environment) => decide(prepareRelink(destination, environment));
/// ```
pub(crate) fn need_of(
    destination: &Path,
    environment: &RepairEnvironment,
) -> PnpmNeed {
    return match prepare_relink(destination, environment) {
        PnpmRepair::NothingToDo => PnpmNeed::Nothing,
        PnpmRepair::NoPnpm(finding) => PnpmNeed::NoProgram(finding),
        PnpmRepair::Relink(_work) => PnpmNeed::Needed,
    };
}

/// What:
///  The command one online install runs in the worktree.
/// Why:
///  The online install is the same program,
///  directory and environment as the offline one,
///  with only the offline switch removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onlineCommand = (work: Relink): ToolCommand => ({ ...work.command, arguments: ONLINE_ARGUMENTS });
/// ```
fn online_command(work: &Relink) -> ToolCommand {
    return ToolCommand {
        arguments: ONLINE_ARGUMENTS.iter().map(OsString::from).collect(),
        directory: work.command.directory.clone(),
        set: work.command.set.clone(),
    };
}

/// What:
///  One relink awaited on the runtime the caller runs on,
///  with the one online retry after missing metadata.
/// Why:
///  The offline first try is the contract,
///  and only a missing metadata mirror moves it online once,
///  after which the same finding carries both failures or the note that the network was used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function relinkAwaiting(work: Relink, destination: string): Promise<Finding>;
/// ```
async fn relink_awaiting(
    work: &Relink,
    destination: &Path,
) -> Finding {
    // What: the offline install's run.
    // Why:  it is the first and only try for every other failure.
    // In TS: `const offline = await runTool(work.program, work.command, work.limits);`
    let offline: ToolRun =
        run_tool_awaiting(work.program.as_path(), &work.command, work.limits).await;
    // What: the finding for the offline run.
    // Why:  a success or another failure is returned unchanged.
    // In TS: `const offlineFinding = findingFor(offline);`
    let offline_finding: Finding = relink_finding(work, destination, &offline);
    // What: the offline refusal, when it is one.
    // Why:  only a failed offline run can name missing metadata.
    // In TS: `const offlineReason = offlineFinding.outcome.kind === 'failed' ? offlineFinding.outcome.reason : undefined;`
    let Outcome::Failed {
        reason: offline_reason,
        ..
    } = &offline_finding.outcome
    else {
        return offline_finding;
    };
    // What: the package whose offline metadata is missing, when that is the cause.
    // Why:  every other offline failure uses no network.
    // In TS: `const packageName = missingMetadataPackage(offlineReason); if (!packageName) return offlineFinding;`
    let Some(package): Option<String> = missing_metadata_package(offline_reason.as_str()) else {
        return offline_finding;
    };
    // What: the one online install, with the frozen lockfile still deciding what is accepted.
    // Why:  the owner allowed the network only here, once, after the offline refusal named missing metadata.
    // In TS: `const online = await runTool(work.program, onlineCommand(work), work.limits);`
    let online: ToolRun =
        run_tool_awaiting(work.program.as_path(), &online_command(work), work.limits).await;
    // What: how long the offline run took.
    // Why:  the successful finding reports both runs' time together.
    // In TS: `const offlineMillis = offline.millis;`
    let offline_millis: u128 = offline.millis;
    // What: how long the online run took.
    // Why:  the successful finding reports both runs' time together.
    // In TS: `const onlineMillis = online.millis;`
    let online_millis: u128 = online.millis;
    // What: the finding for the online run.
    // Why:  its success note or its failure words become the result.
    // In TS: `const onlineFinding = findingFor(online);`
    let online_finding: Finding = relink_finding(work, destination, &online);
    // What: what the online run came to.
    // Why:  a success names the package and the network use; a failure names both failures.
    // In TS: `switch (onlineFinding.outcome.kind) { ... }`
    return match online_finding.outcome {
        // What: the online install finished the relink.
        // Why:  both the stderr line and the work record say the wrapper used the network and for which package.
        // In TS: `case 'repaired': return { tool: 'pnpm', outcome: { kind: 'repaired', detail, millis: offlineMillis + onlineMillis }, note: detail };`
        Outcome::Repaired {
            ..
        } => {
            // What: the one sentence the report and the record keep.
            // Why:  it names the package and says the network fetched its missing metadata.
            // In TS: `const detail = `pnpm relinked node_modules after fetching missing metadata for ${packageName} with the network`;`
            let detail: String = format!(
                "pnpm relinked node_modules after fetching missing metadata for {package} with the network"
            );
            // What: the successful finding carrying the note.
            // Why:  the caller prints one line and writes the same words into the record.
            // In TS: `return { tool: 'pnpm', outcome: { kind: 'repaired', detail, millis: offlineMillis + onlineMillis }, note: detail };`
            Finding {
                tool: Tool::Pnpm,
                outcome: Outcome::Repaired {
                    detail: detail.clone(),
                    millis: offline_millis + online_millis,
                },
                note: Some(detail),
            }
        }
        // What: the online install failed too.
        // Why:  the record and the notice must say both failures and offer the one online command.
        // In TS: `case 'failed': return { tool: 'pnpm', outcome: { kind: 'failed', reason: ..., run_instead: onlineManualCommand(destination) }, note: undefined };`
        Outcome::Failed {
            reason: online_reason,
            ..
        } => Finding {
            tool: Tool::Pnpm,
            outcome: Outcome::Failed {
                reason: format!(
                    "the offline install failed: {offline_reason}; the install with the network failed: {online_reason}"
                ),
                run_instead: online_manual_command(destination),
            },
            note: None,
        },
        // What: another outcome from `finding_from`.
        // Why:  only success or failure exists there, so this arm is unreachable today and keeps the value whole if it changes.
        // In TS: `default: return onlineFinding;`
        other => Finding {
            tool: Tool::Pnpm,
            outcome: other,
            note: None,
        },
    };
}

/// What the relink reports:
/// the line the person reads,
/// and the diagnostic that says how the tool ended.
/// Why:
///  Both faces report the same run the same way,
/// whatever waited for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relinkFinding = (work: Relink, destination: string, run: ToolRun) => findingFrom('pnpm', run, 'pnpm relinked node_modules', work.manual);
/// ```
fn relink_finding(
    work: &Relink,
    destination: &Path,
    run: &ToolRun,
) -> Finding {
    tracing::debug!(
        tag = "packageRepairPnpm",
        message = format!(
            "{}: {} ended {:?} after {} ms",
            destination.display(),
            work.program.display(),
            run.end,
            run.millis
        )
        .as_str(),
    );
    return finding_from(
        Tool::Pnpm,
        run,
        "pnpm relinked node_modules",
        work.manual.as_str(),
    );
}

/// What:
///  Relink the copied `node_modules` of a worktree with pnpm,
/// when it has a lockfile and a `node_modules`.
/// Why:
///   Without a lockfile or a copied `node_modules` there is no layout to repair,
/// and nothing is started.
/// The callers of this face are synchronous (`package_repair.rs` inside the repair the add runs),
///  so it enters the process's runtime once and waits there;
/// from inside the runtime it refuses,
/// and `repair_pnpm_awaiting` is the face such a caller uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairPnpm(destination: string, environment: RepairEnvironment): Finding | undefined;
/// ```
pub fn repair_pnpm(
    destination: &Path,
    environment: &RepairEnvironment,
) -> Option<Finding> {
    return match prepare_relink(destination, environment) {
        PnpmRepair::NothingToDo => None,
        PnpmRepair::NoPnpm(finding) => Some(finding),
        PnpmRepair::Relink(work) => {
            let started: Instant = Instant::now();
            let finding: Finding =
                match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(relink_awaiting(&work, destination)) {
                    Ok(finding) => finding,
                    // No relink was made, and the runtime's own reason is what the person is told.
                    Err(refusal) => {
                        let refused: ToolRun = run_refused(work.program.as_path(), started, &refusal);
                        relink_finding(&work, destination, &refused)
                    }
                };
            Some(finding)
        }
    };
}

/// What:
///  `repair_pnpm` on the runtime:
/// the relink is awaited,
/// never blocked on.
/// Why:
///  A caller that is itself a task of the runtime cannot enter it
/// (`RuntimeError::Nested`),
/// so it awaits this face;
/// the finding is the synchronous face's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function repairPnpmAwaiting(destination: string, environment: RepairEnvironment): Promise<Finding | undefined>;
/// ```
pub async fn repair_pnpm_awaiting(
    destination: &Path,
    environment: &RepairEnvironment,
) -> Option<Finding> {
    return match prepare_relink(destination, environment) {
        PnpmRepair::NothingToDo => None,
        PnpmRepair::NoPnpm(finding) => Some(finding),
        PnpmRepair::Relink(work) => Some(relink_awaiting(&work, destination).await),
    };
}
