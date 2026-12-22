//! Folder rules:
//! one rule that keeps every program in a folder allowed or blocked.
//!
//! Each program inside gets its own Windows rule,
//! kept up to date by the service or by `wfwc sync`.

use std::path::Path;

use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::config::{
    Watch,
    WatchConfig,
};
use wfwc_core::error::WfwcError;
use wfwc_core::guard::{
    self,
    RootVerdict,
};
use wfwc_core::model::{
    Action,
    Direction,
    Profiles,
};
use wfwc_core::plan::{
    Plan,
    apply,
};
use wfwc_core::sweep::{
    SweepReport,
    sweep,
};
use wfwc_core::{
    config_store,
    identity,
};

use crate::args::{
    ApplyArgs,
    TargetArgs,
    profiles_or,
};
use crate::output::{
    self,
    GOOD,
    WARN,
    paint,
};

/// Unreadable paths and links named in full before the rest are only counted.
const NOTES_SHOWN: usize = 5;

/// The folder rules a query names:
/// an id,
/// a name or a folder path.
pub fn matching(
    config: &WatchConfig,
    query: &str,
) -> Vec<Watch> {
    return config.find(query).cloned().into_iter().collect();
}

/// Apply a changed list of folder rules to the firewall,
/// save it and record the change.
///
/// Returns false when nothing was done:
/// a preview,
/// or the person said no.
pub fn commit(
    firewall: &dyn FirewallBackend,
    before: &WatchConfig,
    after: &WatchConfig,
    args: &ApplyArgs,
    what: String,
) -> Result<bool> {
    let report = sweep(firewall, after)?;
    let existing = firewall
        .list_rules()?
        .iter()
        .filter(|r| return r.is_wfwc_grouped())
        .count();
    guard::check_total_cap(existing, &report.plan)?;
    notes(&report);
    if args.dry_run {
        outln!("{}", report.plan.describe());
        outln!("nothing was changed");
        return Ok(false);
    }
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
    config_store::save(after)?;
    crate::confirm::record_folders(what, before.watches.clone())?;
    let applied = apply(firewall, &report.plan)?;
    outln!(
        "{} {} Windows rules added, {} removed",
        paint(GOOD, "done:"),
        applied.added,
        applied.removed
    );
    return Ok(true);
}

/// Say what could not be looked into,
/// and where links led.
fn notes(report: &SweepReport) {
    for root in &report.unreachable_roots {
        outln!(
            "{} {} is not there right now; its rules are left as they are",
            paint(WARN, "note:"),
            root.display()
        );
    }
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

/// Create a folder rule,
/// for `allow` and `block`.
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
    let before = config_store::load()?;
    if before
        .watches
        .iter()
        .any(|w| return w.root.eq_ignore_ascii_case(folder))
    {
        return Err(WfwcError::Invalid(format!(
            "{folder} already has a rule\nhint: change it with `wfwc edit`, or see it with `wfwc show`"
        )));
    }
    let directions = if args.inbound {
        vec![Direction::In]
    } else if args.outbound {
        vec![Direction::Out]
    } else {
        vec![Direction::In, Direction::Out]
    };
    let extensions = if args.ext.is_empty() {
        vec![".exe".to_string()]
    } else {
        args.ext
            .iter()
            .map(|e| return format!(".{}", e.trim().trim_start_matches('.').to_lowercase()))
            .collect()
    };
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
    let mut after = before.clone();
    after.watches.push(watch.clone());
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

/// Switch folder rules on or off.
pub fn set_enabled(
    firewall: &dyn FirewallBackend,
    ids: &[String],
    enabled: bool,
    args: &ApplyArgs,
    what: String,
) -> Result<()> {
    let before = config_store::load()?;
    let mut after = before.clone();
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

/// Delete folder rules and the Windows rules they made.
pub fn remove(
    firewall: &dyn FirewallBackend,
    ids: &[String],
    args: &ApplyArgs,
    what: String,
) -> Result<()> {
    let before = config_store::load()?;
    let mut after = before.clone();
    after.watches.retain(|w| return !ids.contains(&w.id));
    commit(firewall, &before, &after, args, what)?;
    return Ok(());
}

/// Look through every folder rule again,
/// through the service when it is running.
pub fn sync(
    firewall: &dyn FirewallBackend,
    args: &ApplyArgs,
    json: bool,
) -> Result<()> {
    let config = config_store::load()?;
    if config.watches.is_empty() {
        outln!("there are no folder rules");
        return Ok(());
    }
    if !args.dry_run && crate::ipc_client::request_sync() {
        outln!(
            "{} the background service is updating the folder rules",
            paint(GOOD, "done:")
        );
        return Ok(());
    }
    let report = sweep(firewall, &config)?;
    notes(&report);
    if args.dry_run {
        outln!("{}", report.plan.describe());
        return Ok(());
    }
    let applied = if report.plan == Plan::new() {
        Default::default()
    } else {
        apply(firewall, &report.plan)?
    };
    if json {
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
