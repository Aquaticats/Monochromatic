//! What:
//! folder rules give one rule that keeps every program in a folder allowed or blocked.
//! Why:
//! each program inside gets its own Windows rule,
//! kept up to date by the service or by `wfwc sync`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function commit(firewall: FirewallBackend, before: WatchConfig, after: WatchConfig, args: ApplyArgs, what: string): boolean;
//! ```

/// What:
/// imports `Path`,
/// the borrowed filesystem path slice whose sibling `PathBuf` is owned.
/// Why:
/// `add` checks the chosen folder with `guard::judge_root`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path: string;
/// ```
use std::path::Path;

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// config loading,
/// sweeping and firewall application can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `FirewallBackend`,
/// the firewall trait implemented by the real and fake backends.
/// Why:
/// folder changes list,
/// apply and record Windows rules through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend } from './backend';
/// ```
use wfwc_core::backend::FirewallBackend;
/// What:
/// imports `Watch` and `WatchConfig`,
/// the folder-rule record and the configuration that holds the list.
/// Why:
/// creating,
/// enabling and removing folder rules edits those records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Watch, WatchConfig } from './config';
/// ```
use wfwc_core::config::{
    Watch,
    WatchConfig,
};
/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` variant carries user-facing text.
/// Why:
/// a folder target with `--from` or an already-covered folder is rejected with that variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;
/// What:
/// imports `self`,
/// `RootVerdict` from the guard module;
/// `RootVerdict` reports whether a folder root is safe to cover.
/// Why:
/// folder rules check root safety and the total rule cap before applying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkTotalCap, judgeRoot, needsConfirmation, RootVerdict } from './guard';
/// ```
use wfwc_core::guard::{
    self,
    RootVerdict,
};
/// What:
/// imports `Action`,
/// `Direction` and `Profiles` from the core model.
/// Why:
/// a folder rule stores its action,
/// directions and network profiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Action, Direction, Profiles } from './model';
/// ```
use wfwc_core::model::{
    Action,
    Direction,
    Profiles,
};
/// What:
/// imports `Plan` and `apply`,
/// the computed rule changes and the function that applies them.
/// Why:
/// sync compares an empty plan and applies the sweep report's plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Plan, apply } from './plan';
/// ```
use wfwc_core::plan::{
    Plan,
    apply,
};
/// What:
/// imports `SweepReport` and `sweep`,
/// the result of scanning folder rules and the scanner itself.
/// Why:
/// commit and sync scan folders and print notes from the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sweep, type SweepReport } from './sweep';
/// ```
use wfwc_core::sweep::{
    SweepReport,
    sweep,
};
/// What:
/// imports `config_store` and `identity`,
/// the configuration persistence module and the id generator.
/// Why:
/// `add` generates a new folder id,
/// loads config and saves changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configStore, identity } from './index';
/// ```
use wfwc_core::{
    config_store,
    identity,
};

/// What:
/// imports `ApplyArgs`,
/// `TargetArgs` and `profiles_or` from the parsed arguments module.
/// Why:
/// folder operations read shared dry-run flags,
/// target options and profile fallbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ApplyArgs, TargetArgs } from './args';
/// import { profilesOr } from './args';
/// ```
use crate::args::{
    ApplyArgs,
    TargetArgs,
    profiles_or,
};
/// What:
/// imports `self`,
/// `GOOD`,
/// `WARN` and `paint` from the output helpers.
/// Why:
/// folder operations print shared styled done,
/// note and warning lines and JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, GOOD, WARN, paint } from './output';
/// ```
use crate::output::{
    self,
    GOOD,
    WARN,
    paint,
};

/// What:
/// `NOTES_SHOWN: usize` is how many unreadable paths and links are named before the rest are only counted.
/// Why:
/// a huge report should stay readable and still say how many more there are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTES_SHOWN = 5;
/// ```
const NOTES_SHOWN: usize = 5;

/// What:
/// `fn matching` returns the folder rules that a query names by id,
/// name or folder path.
/// Why:
/// enable,
/// disable,
/// remove and edit route folder-rule queries here before touching Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matching(config: WatchConfig, query: string): Watch[];
/// ```
pub fn matching(
    config: &WatchConfig,
    query: &str,
) -> Vec<Watch> {
    // `config.find(query).cloned().into_iter().collect()` borrows the match, clones one watch into an iterator and collects it as a vector.
    return config.find(query).cloned().into_iter().collect();
}

/// What:
/// `fn commit` applies a changed list of folder rules to the firewall,
/// saves it and records the change.
/// Why:
/// every folder-rule mutation shares one path so preview,
/// confirmation,
/// saving and undo stay consistent.
///
/// Returns false when nothing was done:
/// a preview,
/// or the person said no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commit(firewall: FirewallBackend, before: WatchConfig, after: WatchConfig, args: ApplyArgs, what: string): boolean;
/// ```
pub fn commit(
    firewall: &dyn FirewallBackend,
    before: &WatchConfig,
    after: &WatchConfig,
    args: &ApplyArgs,
    what: String,
) -> Result<bool> {
    // `sweep(firewall, after)?` scans the new folder list and returns the plan to apply.
    let report = sweep(firewall, after)?;
    // What: `firewall.list_rules()?.iter().filter(|r| return r.is_wfwc_grouped()).count()` borrows all rules and counts wfwc-made ones.
    // Why: the cap check needs the current total of rules wfwc controls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const existing = firewall.listRules().filter(r => r.isWfwcGrouped()).length;
    // ```
    let existing = firewall
        .list_rules()?
        .iter()
        .filter(|r| return r.is_wfwc_grouped())
        .count();
    // `guard::check_total_cap(existing, &report.plan)?` borrows the plan and returns early if the rule cap would be exceeded.
    guard::check_total_cap(existing, &report.plan)?;
    notes(&report);
    if args.dry_run {
        // `report.plan.describe()` borrows the plan and returns its human description.
        outln!("{}", report.plan.describe());
        outln!("nothing was changed");
        return Ok(false);
    }
    // `guard::needs_confirmation(&report.plan) && !args.yes && !crate::confirm::ask(&format!(...))?` asks only for large plans unless `--yes` was given.
    if guard::needs_confirmation(&report.plan)
        && !args.yes
        && !crate::confirm::ask(&format!(
            "This adds {} and removes {} Windows rules. Continue?",
            report.plan.adds(),
            report.plan.removes()
        ))?
    {
        outln!("nothing was changed");
        return Ok(false);
    }
    // Saved first: if applying stops partway, the next sync finishes the job.
    // `config_store::save(after)?` persists the new folder list; `before.watches.clone()` copies the old list into the undo record.
    config_store::save(after)?;
    crate::confirm::record_folders(what, before.watches.clone())?;
    // `apply(firewall, &report.plan)?` applies the plan and returns added and removed counts.
    let applied = apply(firewall, &report.plan)?;
    outln!(
        "{} {} Windows rules added, {} removed",
        paint(GOOD, "done:"),
        applied.added,
        applied.removed
    );
    return Ok(true);
}

/// What:
/// `fn notes` prints what could not be looked into and where links led.
/// Why:
/// an unreadable folder or refused link should be visible without stopping the sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notes(report: SweepReport): void;
/// ```
fn notes(report: &SweepReport) {
    // `for root in &report.unreachable_roots` borrows each missing root path and prints a warning.
    for root in &report.unreachable_roots {
        outln!(
            "{} {} is not there right now; its rules are left as they are",
            paint(WARN, "note:"),
            root.display()
        );
    }
    // `.iter().take(NOTES_SHOWN)` borrows up to five error pairs; `(path, problem)` destructures each borrowed pair.
    for (path, problem) in report.errors.iter().take(NOTES_SHOWN) {
        outln!(
            "{} cannot read {}: {problem}",
            paint(WARN, "warning:"),
            path.display()
        );
    }
    if report.errors.len() > NOTES_SHOWN {
        outln!(
            "{} {} more paths could not be read",
            paint(WARN, "warning:"),
            report.errors.len() - NOTES_SHOWN
        );
    }
    // What: `report.links.iter().filter(|l| return l.refused.is_some()).take(NOTES_SHOWN)` borrows only refused links up to the display limit.
    // Why: followed links are ordinary; refused ones need a warning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const link of report.links.filter(l => l.refused).slice(0, NOTES_SHOWN)) { ... }
    // ```
    for link in report
        .links
        .iter()
        .filter(|l| return l.refused.is_some())
        .take(NOTES_SHOWN)
    {
        outln!(
            "{} did not follow {} to {}: {}",
            paint(WARN, "warning:"),
            link.link.display(),
            link.target.display(),
            link.refused.as_deref().unwrap_or_default()
        );
    }
}

/// What:
/// `fn add` creates a folder rule for `allow` and `block`.
/// Why:
/// a folder target needs one stored watch record,
/// after checking its root and options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function add(firewall: FirewallBackend, folder: string, args: TargetArgs, action: Action, json: boolean): void;
/// ```
pub fn add(
    firewall: &dyn FirewallBackend,
    folder: &str,
    args: &TargetArgs,
    action: Action,
    json: bool,
) -> Result<()> {
    if args.from.is_some() {
        return Err(WfwcError::Invalid(
            "--from applies to ports and programs, not folders".to_string(),
        ));
    }
    // What: `match guard::judge_root(Path::new(folder))` classifies the root path; `RootVerdict::Forbidden(why) if !args.force` rejects, the next arm warns, and `Ok` continues.
    // Why: covering sensitive folders needs a warning and `--force` for forbidden ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = judgeRoot(folder);
    // if (verdict.kind === 'Forbidden' && !args.force) throw new Error(...);
    // if (verdict.kind !== 'Ok') warn(verdict.why);
    // ```
    match guard::judge_root(Path::new(folder)) {
        RootVerdict::Forbidden(why) if !args.force => {
            return Err(WfwcError::Invalid(format!(
                "refusing to cover {folder}: {why}\nhint: pass --force to do it anyway"
            )));
        }
        RootVerdict::Forbidden(why) | RootVerdict::Warn(why) => {
            outln!("{} {why}", paint(WARN, "warning:"))
        }
        RootVerdict::Ok => {}
    }
    // `let before = config_store::load()?;` loads the current configuration for duplicate checks and undo.
    let before = config_store::load()?;
    // What: `before.watches.iter().any(|w| return w.root.eq_ignore_ascii_case(folder))` borrows each watch and tests whether any already covers this folder path ignoring case.
    // Why: a duplicate folder rule would create competing rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (before.watches.some(w => w.root.toLowerCase() === folder.toLowerCase())) throw new Error(...);
    // ```
    if before
        .watches
        .iter()
        .any(|w| return w.root.eq_ignore_ascii_case(folder))
    {
        return Err(WfwcError::Invalid(format!(
            "{folder} already has a rule\nhint: change it with `wfwc edit`, or see it with `wfwc show`"
        )));
    }
    // `if args.inbound { vec![Direction::In] } else if args.outbound { ... } else { vec![In, Out] }` builds the owned directions list.
    let directions = if args.inbound {
        vec![Direction::In]
    } else if args.outbound {
        vec![Direction::Out]
    } else {
        vec![Direction::In, Direction::Out]
    };
    // What: `if args.ext.is_empty() { vec![".exe".to_string()] } else { args.ext.iter().map(|e| return format!(...)).collect() }` defaults to `.exe` or normalizes each typed extension with a leading dot and lowercase.
    // Why: the folder scanner matches extensions in one consistent spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extensions = args.ext.length === 0 ? ['.exe'] : args.ext.map(e => '.' + e.trim().replace(/^\./, '').toLowerCase());
    // ```
    let extensions = if args.ext.is_empty() {
        vec![".exe".to_string()]
    } else {
        args.ext
            .iter()
            .map(|e| return format!(".{}", e.trim().trim_start_matches('.').to_lowercase()))
            .collect()
    };
    // `Watch { ... }` builds the stored folder rule; `identity::new_id()?` generates its id and `args.name.clone()` copies an optional label.
    let watch = Watch {
        id: identity::new_id()?,
        root: folder.to_string(),
        label: args.name.clone(),
        directions,
        action,
        profiles: profiles_or(&args.profile, Profiles::ALL),
        enabled: true,
        recursive: !args.no_subfolders,
        max_depth: None,
        exclude: args.exclude.clone(),
        ext: extensions,
    };
    // `let mut after = before.clone(); after.watches.push(watch.clone());` copies the config, appends the new watch and keeps a copy for the JSON output.
    let mut after = before.clone();
    after.watches.push(watch.clone());
    // `if action == Action::Allow { "allow" } else { "block" }` picks the verb for the journal label.
    let verb = if action == Action::Allow {
        "allow"
    } else {
        "block"
    };
    if commit(
        firewall,
        &before,
        &after,
        &args.apply,
        format!("{verb} {folder}"),
    )? {
        outln!(
            "folder rule {} covers {folder}, including programs added later",
            watch.id
        );
        if !crate::cmd_service::is_installed() {
            output::hint(
                "the background service is not installed, so later programs wait for `wfwc sync`; `wfwc setup` installs it",
            );
        }
        output::hint("take it back with: wfwc undo");
    }
    if json {
        return output::json(&watch);
    }
    return Ok(());
}

/// What:
/// `fn set_enabled` switches matching folder rules on or off.
/// Why:
/// enable and disable need to update stored watch records before reconciling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setEnabled(firewall: FirewallBackend, ids: string[], enabled: boolean, args: ApplyArgs, what: string): void;
/// ```
pub fn set_enabled(
    firewall: &dyn FirewallBackend,
    ids: &[String],
    enabled: bool,
    args: &ApplyArgs,
    what: String,
) -> Result<()> {
    // `let before = config_store::load()?; let mut after = before.clone();` loads the config and copies it for comparison.
    let before = config_store::load()?;
    let mut after = before.clone();
    // `.iter_mut().filter(|w| return ids.contains(&w.id))` borrows each mutable watch whose id was selected.
    for watch in after
        .watches
        .iter_mut()
        .filter(|w| return ids.contains(&w.id))
    {
        watch.enabled = enabled;
    }
    commit(firewall, &before, &after, args, what)?;
    return Ok(());
}

/// What:
/// `fn remove` deletes matching folder rules and the Windows rules they made.
/// Why:
/// removing a folder rule should clean up every rule derived from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remove(firewall: FirewallBackend, ids: string[], args: ApplyArgs, what: string): void;
/// ```
pub fn remove(
    firewall: &dyn FirewallBackend,
    ids: &[String],
    args: &ApplyArgs,
    what: String,
) -> Result<()> {
    // `let before = config_store::load()?; let mut after = before.clone();` loads the config and copies it for the change record.
    let before = config_store::load()?;
    let mut after = before.clone();
    // `.retain(|w| return !ids.contains(&w.id))` keeps every watch not selected for removal.
    after.watches.retain(|w| return !ids.contains(&w.id));
    commit(firewall, &before, &after, args, what)?;
    return Ok(());
}

/// What:
/// `fn sync` looks through every folder rule again,
/// through the service when it is running.
/// Why:
/// `wfwc sync` reconciles on demand when the service is absent or stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sync(firewall: FirewallBackend, args: ApplyArgs, json: boolean): void;
/// ```
pub fn sync(
    firewall: &dyn FirewallBackend,
    args: &ApplyArgs,
    json: bool,
) -> Result<()> {
    // `config_store::load()?` loads all stored folder rules.
    // Creating the folder also puts its permissions back, which is what `status` and the service tell people to run this for.
    if !args.dry_run {
        config_store::ensure_data_dir()?;
    }
    let config = config_store::load()?;
    if config.watches.is_empty() {
        outln!("there are no folder rules");
        return Ok(());
    }
    // `if !args.dry_run && crate::ipc_client::request_sync()` asks the running service to reconcile and stops if it accepted.
    if !args.dry_run && crate::ipc_client::request_sync() {
        outln!(
            "{} the background service is updating the folder rules",
            paint(GOOD, "done:")
        );
        return Ok(());
    }
    // `sweep(firewall, &config)?` scans the folder rules in-process when the service did not take over.
    let report = sweep(firewall, &config)?;
    notes(&report);
    if args.dry_run {
        outln!("{}", report.plan.describe());
        return Ok(());
    }
    // What: `if report.plan == Plan::new() { Default::default() } else { apply(firewall, &report.plan)? }` skips applying an empty plan; `Default::default()` creates a zero-valued apply result.
    // Why: an unchanged folder list should not touch the firewall.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const applied = plan.isEmpty() ? { added: 0, removed: 0 } : applyPlan(firewall, plan);
    // ```
    let applied = if report.plan == Plan::new() {
        Default::default()
    } else {
        apply(firewall, &report.plan)?
    };
    if json {
        // `BTreeMap::from([...])` builds the two-field JSON object; both integer counts are copied into it.
        return output::json(&std::collections::BTreeMap::from([
            ("added", applied.added),
            ("removed", applied.removed),
        ]));
    }
    outln!(
        "{} {} Windows rules added, {} removed",
        paint(GOOD, "done:"),
        applied.added,
        applied.removed
    );
    return Ok(());
}
