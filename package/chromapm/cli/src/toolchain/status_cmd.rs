//! What:
//! The `list` command:
//! refuse when the plan and lock disagree,
//! otherwise compare what is installed with the lock,
//! one line per tool,
//! and report whether anything drifted.
//! Why:
//! `list` is the read-only half of `install`;
//! it never installs and never touches the network.
//! It starts `rustup` twice for a `rustup-toolchain` row whose toolchain is at its version:
//! once for the toolchain the row's channel is,
//! and once for the components that toolchain holds,
//! whose `rust-std-<triple>` lines are the targets as well.
//! Both questions end at `THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS`,
//! and a question this command ended stops `list` with a failure saying the toolchain's parts could not be read
//! rather than a report that reads the toolchain as absent
//! (L-7 of the read of issue 6634,
//! measured 2026-11-27;
//! the owner's answer of 2026-11-30 gave the two questions their deadline).
//! A `rustup-components` row is read from the second question alone,
//! because it installs nothing of its own and writes no version directory:
//! the report names the parts its toolchain lacks,
//! or the command that installs the toolchain,
//! and a question that could not be read fails the command rather than reading the row as absent (issue 6789).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // status-cmd.ts
//! export function runStatus(scope: Scope, env: EnvMap, runner: Runner, host: Host): { text: string; drifted: boolean }
//! ```

/// Imports `older_lock_warnings` from `super::cargo_installs`.
use super::cargo_installs::older_lock_warnings;
/// Imports what this module uses from `super::context`.
use super::context::{
    Context,
    Host,
};
/// Counts the tools in the lock and the items reported separately.
use super::counted_nouns::{
    counted,
    counted_tools,
};
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `NoNetwork` from `super::http`.
use super::http::NoNetwork;
/// Imports the question that says which declared Rust parts a toolchain lacks.
use super::install_rust_android::missing_rust_parts;
/// Imports `load_agreeing` from `super::load`.
use super::load::load_agreeing;
/// Imports `Lock` from `super::lock`.
use super::lock::Lock;
/// Imports what this module uses from `super::manager_installs`.
use super::manager_installs::{
    Preview,
    leftovers,
    leftovers_nothing_records,
};
/// Imports the route a row installs by,
/// so the Rust question is asked of the rows it applies to.
use super::model::Route;
/// Imports what this module uses from `super::observe`.
use super::observe::{
    format_status_with_extra_drift,
    observe_all,
};
/// Imports `plan_old_copies` from `super::old_copies`.
use super::old_copies::plan_old_copies;
/// Imports what this module uses from `super::old_copy_apply`.
use super::old_copy_apply::preview_lines;
/// Imports `Plan` from `super::plan`.
use super::plan::Plan;
/// Imports `Runner` from `super::runner`.
use super::runner::Runner;
/// Imports what this module uses from `super::scope`.
use super::scope::{
    EnvMap,
    Scope,
};

/// The text to print and whether any tool drifted (the exit code is 1 when it did).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StatusReport {
    /// One line per tool and a summary line.
    pub text: String,
    /// Whether any applicable tool is absent or at another version.
    pub drifted: bool,
}

/// What:
/// Runs `list` in a scope.
/// Why:
/// The runner and host are parameters so tests observe a fake machine;
/// the network is closed,
/// since observing installed tools needs none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runStatus(scope, env, runner, host): StatusReport  // throws when plan and lock disagree
/// ```
pub fn run_status(
    scope: &Scope,
    env: &EnvMap,
    runner: &dyn Runner,
    host: &Host,
) -> Result<StatusReport, ToolchainError> {
    let (_plan, lock): (Plan, Lock) = load_agreeing(scope)?;
    let unselected: Context = Context {
        scope,
        env,
        runner,
        http: &NoNetwork,
        host,
        tools: &lock.tools,
    };
    // What:
    // every tool's installed version, or the failure of a `rustup` question this command ended.
    // Why:
    // `list` reports what is installed;
    // a tool whose toolchain could not be read would otherwise be reported `absent`, which is a state nobody saw,
    // so the command fails with the question's own sentence and prints no report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observations = observeAll(context, lock.tools);  // throws the deadline failure
    // ```
    let selected = super::system_packages::for_install_or_list(&unselected);
    let context = Context {
        scope: &selected,
        ..unselected
    };
    let mut observations = observe_all(&context, &lock.tools)?;
    // What:
    // the same observations, with each `rustup-toolchain` row that is otherwise at its version asked
    // which declared components and targets its toolchain lacks, from the one component listing.
    // Why:
    // `install` adds a declared part the toolchain does not have, so a toolchain without one is drift;
    // `list` said `ok` and `1 tools in sync` while the declared `rustfmt` component was missing
    // (issue 6634, Low point 5).
    // A row whose toolchain is absent or at another version is already drift, so it is not asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observations = observeAll(context, lock.tools).map((observation) => {
    //   const tool = lock.tools.find((candidate) => candidate.declaration.id === observation.id);
    //   if (!observation.inSync || tool?.declaration.route !== 'rustup-toolchain') return observation;
    //   const parts = missingRustParts(context, tool);
    //   return { ...observation, missingParts: parts, inSync: parts.length === 0 };
    // });
    // ```
    for observation in observations.iter_mut() {
        if !observation.in_sync {
            continue;
        }
        let Some(tool) = lock
            .tools
            .iter()
            .find(|tool| return tool.declaration.id == observation.id)
        else {
            continue;
        };
        if let Some(problem) = super::system_packages::system_link_drift(&context, tool) {
            let remedy = super::the_command_a_remedy_prints::the_command(
                scope.kind,
                "install",
                "--frozen-lockfile",
            );
            observation.in_sync = false;
            observation
                .missing_parts
                .push(format!("{problem}, run {remedy}"));
            continue;
        }
        if tool.declaration.route != Route::RustupToolchain {
            continue;
        }
        match missing_rust_parts(&context, tool) {
            Ok(parts) if !parts.is_empty() => {
                observation.in_sync = false;
                observation.missing_parts = parts;
            }
            Ok(_) => {}
            // A listing that fails is not a clean pass: the tool's state could not be read, and the line
            // says so with the failure's own words.
            Err(error) => {
                observation.in_sync = false;
                observation.missing_parts = vec![format!(
                    "its components and targets could not be read: {}",
                    error.text()
                )];
            }
        }
    }
    // What:
    // the drift lines for exposure links no row declares that stay because a unit names them,
    // which the tool observations above cannot name.
    // Why:
    // `install` keeps such a link and reports it,
    // so `list` that said every tool is in sync would hide the reason the next install will not remove it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linkDrift: string[] = theExposureLinksKeptByUnits(context, lock.tools);
    // ```
    let link_drift: Vec<String> = the_exposure_links_kept_by_units(&context, &lock.tools);
    let mut drifted: bool = !link_drift.is_empty();
    for observation in &observations {
        if !observation.in_sync {
            drifted = true;
        }
    }
    let mut text: String = format_status_with_extra_drift(&observations, &link_drift);
    if !selected.system_tools.is_empty() {
        let ids: Vec<&str> = selected.system_tools.keys().map(String::as_str).collect();
        text.push_str(&format!(
            "chromapm list: matching system packages for {}\n",
            ids.join(", ")
        ));
        for tool in &lock.tools {
            if let Some(warning) = super::system_packages::manager_precedence(&context, tool) {
                text.push_str(&format!("chromapm list: warning: {warning}\n"));
            }
        }
    }
    for warning in older_lock_warnings(scope, &lock.tools, host.family) {
        text.push_str(&format!("chromapm list: warning: {warning}\n"));
    }
    // An old copy is not drift (the lock is satisfied); `list` names what `install` would do with each, and exits as before.
    for line in preview_lines(&plan_old_copies(&context, &[])) {
        text.push_str(&format!("chromapm list: warning: {line}\n"));
    }
    // What:
    // what this tool installed for a row through a manager once no row asks for it,
    // and the programs a manager placed that no record names.
    // Why:
    // `list` read every tool in sync while a removed row's package was still first on `PATH` (issue 6687),
    // so an install the next `install` would remove is drift here and is named with what takes it away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stale = leftovers(context);
    // const unrecorded = leftoversNothingRecords(context);
    // text = withLeftovers(text, stale, unrecorded, observations.length);
    // if (stale.drifted) drifted = true;
    // ```
    let stale: Preview = leftovers(&context)?;
    let unrecorded: Vec<String> = leftovers_nothing_records(&context);
    let observations_drifted: bool = drifted;
    if !stale.removals.is_empty() || !stale.stays.is_empty() || !unrecorded.is_empty() {
        text = with_the_leftovers(
            &text,
            &stale,
            &unrecorded,
            observations.len(),
            observations_drifted,
        );
        if stale.drifted || !unrecorded.is_empty() {
            drifted = true;
        }
    }
    return Ok(StatusReport {
        text,
        drifted,
    });
}

/// What:
/// The drift lines for exposure links no self-installed row declares and a systemd user unit names,
/// in name order.
/// Why:
/// `list` has one line per tool already,
/// and a link kept because a unit names it is drift of its own that has no tool line to stand on;
/// a link a selected system tool declares is already drift on that tool's own line with the same reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theExposureLinksKeptByUnits(context: Context, tools: LockedTool[]): string[]
/// ```
fn the_exposure_links_kept_by_units(
    context: &Context,
    tools: &[super::model::LockedTool],
) -> Vec<String> {
    // What: the read of the exposure folder, which holds no links when it is not there yet.
    // Why: A scope before its first install has no farm, and that is not a failure for `list`.
    let Ok(entries) = std::fs::read_dir(&context.scope.exposure_dir) else {
        return Vec::new();
    };
    // What: the lines collected, one per kept link.
    // Why: They are sorted before they are returned so the report reads the same on every run.
    let mut lines: Vec<String> = Vec::new();
    for listed in entries.flatten() {
        // What: one entry's path and its links' own metadata.
        // Why: Only a symbolic link is an exposure link; a regular file there is a person's.
        let path = listed.path();
        let Ok(metadata) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if !metadata.file_type().is_symlink() {
            continue;
        }
        // What: the entry's own name as text.
        // Why: The name decides whether a self-installed row declares it, which is not drift.
        let name: String =
            String::from_utf8_lossy(listed.file_name().as_encoded_bytes()).into_owned();
        if name == super::exposure::THE_PROGRAMS_OWN_NAME {
            continue;
        }
        let declared_by_a_self_installed_tool: bool = tools.iter().any(|tool| {
            return !context
                .scope
                .system_tools
                .contains_key(&tool.declaration.id)
                && tool.declaration.bins.iter().any(|bin| return bin == &name);
        });
        if declared_by_a_self_installed_tool {
            continue;
        }
        let declared_by_a_system_tool: bool = tools.iter().any(|tool| {
            return context
                .scope
                .system_tools
                .contains_key(&tool.declaration.id)
                && tool.declaration.bins.iter().any(|bin| return bin == &name);
        });
        if declared_by_a_system_tool {
            continue;
        }
        // What: the unit that names this link, when one does.
        // Why: Only a link a unit names is kept by this rule, and only that link is the drift line's subject.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mention = theUnitThatNames(context, path);
        // ```
        let Ok(Some(mention)) =
            super::the_systemd_units_that_name_a_link::the_unit_that_names(context, &path)
        else {
            continue;
        };
        let (program, distribution_path) =
            super::the_systemd_units_that_name_a_link::the_program_and_distribution_path(
                context, &name,
            );
        let reason: String = super::the_systemd_units_that_name_a_link::the_drift_reason(
            &path,
            &mention,
            &program,
            distribution_path.as_deref(),
        );
        lines.push(format!("drift   exposure-link {name}  ({reason})"));
    }
    lines.sort();
    return lines;
}

/// What:
/// The report with one `leftover` line per manager install the next `install` would remove,
/// one per program a manager placed that no record names,
/// the lines for what that install leaves,
/// and a summary line that no longer reads `in sync` alone.
/// Why:
/// The summary is what a person reads first,
/// and a run that took a row out of the plan read `60 tools in sync` while the package was still on `PATH`;
/// the count of what is still installed belongs in that line.
/// Only the installs the tool would remove are counted as drift:
/// a line about an install another program made since is one the tool leaves,
/// and calling it an install this tool made for a row that left would be false.
/// An install a known lock still names is counted in a clause of its own,
/// because `install` leaves it and a person who reads `tools in sync` alone would not know it is there
/// (the second-pass read of `0.2.7-alpha.25`,
/// F3).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withTheLeftovers(text: string, preview: Preview, unrecorded: string[], total: number, drifted: boolean): string
/// ```
fn with_the_leftovers(
    text: &str,
    preview: &super::manager_installs::Preview,
    unrecorded: &[String],
    total: usize,
    drifted: bool,
) -> String {
    // What: the report without its summary line, which is rebuilt below with the leftovers counted.
    // Why: the summary is one line at the end,
    //  and leaving it in place would keep the words `tools in sync` beside a leftover that is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = text.slice(0, text.lastIndexOf('\n', text.length - 2) + 1);
    // ```
    let trimmed: &str = text.trim_end_matches('\n');
    let (body, summary): (&str, &str) = match trimmed.rfind('\n') {
        Some(at) => (&trimmed[..at + 1], &trimmed[at + 1..]),
        None => ("", trimmed),
    };
    let mut rebuilt: String = String::new();
    rebuilt.push_str(body);
    // What: the notices about what this run could not read, before the leftovers it would remove.
    // Why: the same lines `install` prints before its removals, so a person reading `list` sees the reason for what a
    //  run keeps before the removals it would otherwise make (F2 of the second-pass read of `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of preview.notices) rebuilt += `chromapm list: ${line}\n`;
    // ```
    for line in &preview.notices {
        rebuilt.push_str(&format!("chromapm list: {line}\n"));
    }
    for line in &preview.removals {
        rebuilt.push_str(&format!("leftover  {line}\n"));
    }
    for line in unrecorded {
        rebuilt.push_str(&format!("leftover  {line}\n"));
    }
    // What: the lines for what `install` leaves, which are neither drift nor the tool's to remove.
    // Why: `install` prints the same sentences, so `list` and `install` cannot say different things about one record,
    //  and a person reading `list` sees why a recorded install stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of preview.stays) rebuilt += `chromapm list: ${line}\n`;
    // ```
    for line in &preview.stays {
        rebuilt.push_str(&format!("chromapm list: {line}\n"));
    }
    // What: the two clauses the summary names, each only when it has a count.
    // Why: "and 0 programs" says nothing a person needs,
    //  and the two kinds are counted apart because only the first kind is the tool's to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clauses = [];
    // if (removable.length) clauses.push(`${counted(removable.length, 'install', 'installs')} this tool made for rows that have left`);
    // if (unrecorded.length) clauses.push(`${counted(unrecorded.length, 'program', 'programs')} a manager placed that no record names`);
    // ```
    // What: one complete clause per kind, each with its own verb, joined into the summary.
    // Why: the kinds do not share a completion ("still installed" fits a leftover and not an install a lock keeps),
    //  and a summary that spliced them onto one tail read as a fault in the tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clauses: string[] = [];
    // if (removals) clauses.push(`${counted(...)} this tool made for a row that has left ... is still installed`);
    // ...
    // ```
    let mut clauses: Vec<String> = Vec::new();
    if !preview.removals.is_empty() {
        clauses.push(format!(
            "{} this tool made for a row that has left or that asks for another install now {} still installed",
            counted(preview.removals.len(), "install", "installs"),
            if preview.removals.len() == 1 { "is" } else { "are" }
        ));
    }
    if !unrecorded.is_empty() {
        clauses.push(format!(
            "{} that a manager placed and no record names {} on `PATH`",
            counted(unrecorded.len(), "program", "programs"),
            if unrecorded.len() == 1 { "is" } else { "are" }
        ));
    }
    // What: the installs this tool made for a row that has left and `install` will not remove, in a clause of their
    //  own.
    // Why: they are named one line each above, and a summary that read `tools in sync` alone left a person
    //  believing nothing of the sort was installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (preview.kept > 0) clauses.push(`${counted(preview.kept, 'install', 'installs')} this tool made for a row that has left stays because a known lock still names it`);
    // ```
    if preview.kept > 0 {
        clauses.push(format!(
            "{} this tool made for a row that has left {} because a known lock still names {}",
            counted(preview.kept, "install", "installs"),
            if preview.kept == 1 { "stays" } else { "stay" },
            if preview.kept == 1 { "it" } else { "them" }
        ));
    }
    // What: the installs that stay because one of the known locks could not be read, in a clause of their own.
    // Why: the clause above says a lock names it, and here no lock was read at all, so the two must not share words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (preview.keptUnread > 0) clauses.push(`${counted(preview.keptUnread, 'install', 'installs')} this tool made for a row that has left stays because a known lock could not be read`);
    // ```
    if preview.kept_unread > 0 {
        clauses.push(format!(
            "{} this tool made for a row that has left {} because a known lock could not be read",
            counted(preview.kept_unread, "install", "installs"),
            if preview.kept_unread == 1 {
                "stays"
            } else {
                "stay"
            }
        ));
    }
    // What: the report's own summary when nothing counted is still installed.
    // Why: a line about an install this tool leaves is not a count,
    //  and a summary speaking of installs beside the drifted tools would be about nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (clauses.length === 0) { rebuilt += `${summary}\n`; return rebuilt; }
    // ```
    if clauses.is_empty() {
        rebuilt.push_str(summary);
        rebuilt.push('\n');
        return rebuilt;
    }
    // What: whether the sentence says `there is` or `there are`, taken from the first clause's own count.
    // Why: the joining word follows the first thing named, and a clause's count is what a person hears first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = preview.removals.length || unrecorded.length || preview.kept || preview.keptUnread;
    // ```
    let first_count: usize = if !preview.removals.is_empty() {
        preview.removals.len()
    } else if !unrecorded.is_empty() {
        unrecorded.len()
    } else if preview.kept > 0 {
        preview.kept
    } else {
        preview.kept_unread
    };
    if drifted {
        rebuilt.push_str(&format!(
            "chromapm list: {}; beside those, these tools drifted from chromapm.lock.json\n",
            clauses.join(", and ")
        ));
    } else {
        rebuilt.push_str(&format!(
            "chromapm list: {} in sync with chromapm.lock.json, but there {} {}; `install` removes what \
             it recorded for a row that has left and names the rest\n",
            counted_tools(total),
            if first_count == 1 { "is" } else { "are" },
            clauses.join(", and ")
        ));
    }
    return rebuilt;
}
