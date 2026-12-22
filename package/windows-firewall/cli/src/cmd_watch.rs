//! `wfwc watch ...`

use std::path::Path;

use wfwc_core::backend::FirewallBackend;
use wfwc_core::config::{Watch, WatchConfig};
use wfwc_core::config_store;
use wfwc_core::error::WfwcError;
use wfwc_core::guard::{self, RootVerdict};
use wfwc_core::identity::new_id;
use wfwc_core::model::Action;
use wfwc_core::own::Resolver;
use wfwc_core::plan::Plan;
use wfwc_core::reconcile::rules_for_watch;
use wfwc_core::scan_path::strip_verbatim;
use wfwc_core::sweep::{SweepReport, sweep};
use wfwc_core::Result;

use crate::cli::{
    WatchAddArgs, WatchListArgs, WatchRemoveArgs, WatchSyncArgs, profiles_from,
};
use crate::confirm::execute;

/// Resolve a user-supplied directory to the absolute, plain form stored in the
/// config. Absolute because a relative root would mean something different
/// depending on where the service happened to be started from.
fn resolve_dir(dir: &Path) -> Result<String> {
    let canonical = std::fs::canonicalize(dir).map_err(|e| {
        WfwcError::Invalid(format!(
            "cannot resolve directory {}: {e}\n\
             hint: the directory must exist when the watch is created",
            dir.display()
        ))
    })?;
    if !canonical.is_dir() {
        return Err(WfwcError::Invalid(format!(
            "{} is not a directory\n\
             hint: to firewall a single executable use `wfwc rule add`",
            canonical.display()
        )));
    }
    // canonicalize returns a `\\?\` path; the config and ApplicationName both
    // need the plain form.
    Ok(strip_verbatim(&canonical).to_string_lossy().to_string())
}

pub fn add(firewall: &dyn FirewallBackend, args: &WatchAddArgs, _json: bool) -> Result<()> {
    let root = resolve_dir(&args.dir)?;

    match guard::judge_root(Path::new(&root)) {
        RootVerdict::Forbidden(why) if !args.force => {
            return Err(WfwcError::Invalid(format!(
                "refusing to watch {root}\n  {why}\n\
                 hint: pass --force if this is genuinely what you want"
            )));
        }
        RootVerdict::Forbidden(why) => outln!("warning: {why}\n(proceeding: --force)\n"),
        RootVerdict::Warn(why) => outln!("note: {why}\n"),
        RootVerdict::Ok => {}
    }

    let mut cfg = config_store::load()?;

    if cfg
        .watches
        .iter()
        .any(|w| w.root.to_lowercase() == root.to_lowercase())
    {
        return Err(WfwcError::Invalid(format!(
            "{root} is already watched\n\
             hint: `wfwc watch remove` it first, or `wfwc watch list` to see it"
        )));
    }

    let ext = if args.ext.is_empty() {
        vec![".exe".to_string()]
    } else {
        // Accept `exe` as well as `.exe`, and normalise case, so the flag does
        // what it looks like it does whichever way it is written.
        args.ext
            .iter()
            .map(|e| {
                let e = e.trim().to_lowercase();
                if e.starts_with('.') { e } else { format!(".{e}") }
            })
            .collect()
    };

    let watch = Watch {
        id: new_id()?,
        root: root.clone(),
        label: args.label.clone(),
        directions: args.direction.directions(),
        action: args.action.into(),
        profiles: profiles_from(&args.profile),
        recursive: !args.no_recursive,
        max_depth: args.max_depth,
        exclude: args.exclude.clone(),
        ext,
    };

    // Warn before creating, not after: an outbound allowlist does nothing while
    // the profile default is already Allow, and discovering that after adding a
    // thousand rules is a bad way to learn it.
    if watch.action == Action::Allow {
        warn_if_allow_is_a_no_op(firewall, &watch)?;
    }

    // Add to the config in memory and sweep, so the projected count is real —
    // including the effect on any watch this one nests inside.
    cfg.watches.push(watch.clone());
    let report = sweep(firewall, &cfg)?;

    guard::check_watch_cap(report.plan.adds(), watch.display())?;
    let existing_managed = firewall
        .list_rules()?
        .iter()
        .filter(|r| r.is_wfwc_grouped())
        .count();
    guard::check_total_cap(existing_managed, &report.plan)?;

    // Only links found beneath THIS watch's root. A sweep covers every watch, so
    // without the filter, adding a Firefox watch reported junctions belonging to
    // an unrelated tool directory — noise attributed to the wrong thing.
    print_links_under(&report.links, Path::new(&root));

    for unreachable in &report.unreachable_roots {
        if unreachable.as_path() == Path::new(&root) {
            outln!("note: {root} is not reachable right now");
        }
    }

    // Owned by this watch, not discovered machine-wide.
    let covered = report.owned_by(&cfg.watches, &watch.id)?;
    outln!("watch {} covers {covered} executable(s) under {root}\n", watch.display());

    let plan_was_empty = report.plan.is_empty();
    let applied = execute(firewall, &report.plan, &args.apply, "adding a watch")?;

    // Persist when the rules are in place — or when there were none to place.
    //
    // That second case is not an edge case: watching a directory that is empty
    // *right now* is exactly what watching is for, and an earlier version of this
    // silently discarded such a watch because "nothing was applied" and "the user
    // declined" both looked like `None`. A declined plan is the only outcome that
    // must not be saved, since the next sweep would otherwise create the very
    // rules the user just refused.
    if args.apply.dry_run {
        outln!("(dry run — the watch was not saved)");
    } else if applied.is_some() || plan_was_empty {
        config_store::save(&cfg)?;
        outln!("watch saved as {}", watch.id);
        if plan_was_empty {
            outln!("(no executables to cover yet — anything that appears later will be)");
        }
    } else {
        outln!("the watch was not saved");
    }

    Ok(())
}

/// Say so when an allow-watch will have no effect under the current defaults.
fn warn_if_allow_is_a_no_op(firewall: &dyn FirewallBackend, watch: &Watch) -> Result<()> {
    use wfwc_core::model::Direction;

    if !watch.directions.contains(&Direction::Out) {
        return Ok(());
    }
    let permissive: Vec<String> = firewall
        .policy()?
        .iter()
        .filter(|p| p.default_outbound == Action::Allow && watch.profiles.contains(p.profile))
        .map(|p| p.profile.label())
        .collect();

    if !permissive.is_empty() {
        outln!(
            "warning: outbound is allowed by default on {} — this allow-watch will have\n\
             \x20        no effect there until you run `wfwc policy set-default \
             --direction out --action block`\n",
            permissive.join(", ")
        );
    }
    Ok(())
}

fn print_walk_notes(report: &SweepReport) {
    for root in &report.unreachable_roots {
        outln!(
            "note: {} is not reachable right now — its rules are left untouched",
            root.display()
        );
    }
    print_links(&report.links);
    for (path, err) in report.errors.iter().take(5) {
        outln!("warning: could not read {}: {err}", path.display());
    }
    let _ = &report.not_executable;
    if report.errors.len() > 5 {
        outln!("warning: ...and {} more unreadable path(s)", report.errors.len() - 5);
    }
}

/// Report junctions and symlinks: where they lead, and any that were refused.
///
/// There is no flag governing this. Links are always followed, because
/// version-managed tooling makes them the normal case — mise, scoop, nvm and
/// friends install each version as a link into a content-addressed store, so the
/// executable a user points at is routinely behind one. What the user needs is
/// not a switch but visibility: the rules will name paths they did not type.
/// Report only the links found beneath `root`.
fn print_links_under(links: &[wfwc_core::scan::LinkNote], root: &Path) {
    let folded_root = root.to_string_lossy().to_lowercase();
    let mine: Vec<_> = links
        .iter()
        .filter(|note| note.link.to_string_lossy().to_lowercase().starts_with(&folded_root))
        .cloned()
        .collect();
    print_links(&mine);
}

fn print_links(links: &[wfwc_core::scan::LinkNote]) {
    if links.is_empty() {
        return;
    }

    let escaping: Vec<_> = links
        .iter()
        .filter(|l| l.refused.is_none() && l.escapes_root)
        .collect();

    if !escaping.is_empty() {
        outln!(
            "note: followed {} junction/symlink(s) leading outside this directory.\n\
             \x20     Rules will name the RESOLVED path, because that is what Windows\n\
             \x20     Firewall matches on — a rule naming the link itself is accepted\n\
             \x20     and never fires.",
            escaping.len()
        );
        for l in &escaping {
            outln!("  {}", l.link.display());
            outln!("    -> {}", l.target.display());
        }
    }

    for l in links.iter().filter(|l| l.refused.is_some()) {
        // Refused, not skipped. This is the one case that would otherwise pull
        // operating-system binaries into a watch the user did not ask for.
        outln!("\nREFUSED to follow {}", l.link.display());
        outln!("    -> {}", l.target.display());
        outln!("    {}", l.refused.as_deref().unwrap_or(""));
    }
}

pub fn list(firewall: &dyn FirewallBackend, args: &WatchListArgs, json: bool) -> Result<()> {
    let cfg = config_store::load()?;

    if json {
        outln!("{}", serde_json::to_string_pretty(&cfg)?);
        return Ok(());
    }

    if cfg.watches.is_empty() {
        outln!("no directories are being watched");
        outln!("\n`wfwc watch add <dir> --direction out --action block` starts one");
        return Ok(());
    }

    // Count rules per watch so the listing shows what each one is actually doing.
    let rules = firewall.list_rules()?;
    let counts = |id: &str| -> usize { rules_for_watch(id, &rules).removes() };

    let resolver = Resolver::new(&cfg.watches)?;
    let overlaps = resolver.overlaps();

    if args.tree {
        print_tree(&cfg, &overlaps, &counts);
    } else {
        let mut rows = vec![vec![
            "ID".into(),
            "LABEL".into(),
            "DIR".into(),
            "ACTION".into(),
            "RULES".into(),
            "ROOT".into(),
        ]];
        for w in &cfg.watches {
            rows.push(vec![
                w.id.clone(),
                w.label.clone().unwrap_or_else(|| "-".into()),
                w.directions
                    .iter()
                    .map(|d| d.token())
                    .collect::<Vec<_>>()
                    .join("+"),
                w.action.token().to_string(),
                counts(&w.id).to_string(),
                w.root.clone(),
            ]);
        }
        outln!("{}", crate::render::align_rows(&rows));
    }

    if !overlaps.is_empty() {
        outln!("\nnesting:");
        for (inner, outer) in &overlaps {
            outln!(
                "  {} ({}) is inside {} ({}) — the deeper watch wins for anything under it",
                inner.display(),
                inner.action.token(),
                outer.display(),
                outer.action.token()
            );
        }
    }

    outln!("\n{} watch(es)", cfg.watches.len());
    Ok(())
}

fn print_tree(
    cfg: &WatchConfig,
    overlaps: &[(&Watch, &Watch)],
    counts: &dyn Fn(&str) -> usize,
) {
    let inner_ids: Vec<&str> = overlaps.iter().map(|(i, _)| i.id.as_str()).collect();

    for w in &cfg.watches {
        if inner_ids.contains(&w.id.as_str()) {
            continue;
        }
        print_watch_line(w, 0, counts);
        for (inner, outer) in overlaps {
            if outer.id == w.id {
                print_watch_line(inner, 1, counts);
            }
        }
    }
}

fn print_watch_line(w: &Watch, depth: usize, counts: &dyn Fn(&str) -> usize) {
    let indent = "  ".repeat(depth);
    let arrow = if depth > 0 { "└─ " } else { "" };
    outln!(
        "{indent}{arrow}{} [{}] {} {} — {} rule(s)",
        w.root,
        w.id,
        w.directions
            .iter()
            .map(|d| d.token())
            .collect::<Vec<_>>()
            .join("+"),
        w.action.token(),
        counts(&w.id)
    );
    if !w.exclude.is_empty() {
        outln!("{indent}     excluding: {}", w.exclude.join(", "));
    }
}

pub fn remove(firewall: &dyn FirewallBackend, args: &WatchRemoveArgs, _json: bool) -> Result<()> {
    let mut cfg = config_store::load()?;

    let watch = cfg.find(&args.watch).cloned().ok_or_else(|| {
        WfwcError::Invalid(format!(
            "no watch matches {:?}\n\
             hint: `wfwc watch list` shows the id, label, and directory of each one",
            args.watch
        ))
    })?;

    let plan = if args.keep_rules {
        outln!(
            "keeping {}'s firewall rules; they become unmanaged and will show up in \
             `wfwc rule prune`\n",
            watch.display()
        );
        Plan::new()
    } else {
        rules_for_watch(&watch.id, &firewall.list_rules()?)
    };

    let applied = if plan.is_empty() {
        outln!("watch {} has no rules to remove", watch.display());
        Some(Default::default())
    } else {
        execute(firewall, &plan, &args.apply, "removing a watch")?
    };

    if applied.is_some() && !args.apply.dry_run {
        cfg.remove(&args.watch);
        config_store::save(&cfg)?;
        outln!("watch {} removed", watch.display());
    } else if args.apply.dry_run {
        outln!("(dry run — the watch was not removed)");
    }

    Ok(())
}

pub fn sync(firewall: &dyn FirewallBackend, args: &WatchSyncArgs, _json: bool) -> Result<()> {
    let full = config_store::load()?;

    // Syncing one watch still reconciles against the full watch list, because
    // ownership is a property of the whole set: reconciling `C:\Program Files`
    // in isolation would hand it files that `C:\Program Files\Adobe` owns.
    let cfg = match &args.watch {
        None => full,
        Some(needle) => {
            let target = full.find(needle).cloned().ok_or_else(|| {
                WfwcError::Invalid(format!("no watch matches {needle:?}"))
            })?;
            outln!("syncing watch {} (in the context of all watches)\n", target.display());
            full
        }
    };

    if cfg.watches.is_empty() {
        outln!("no directories are being watched");
        return Ok(());
    }

    // When the service is running it owns the watch-derived rules, so nudging it
    // is better than reconciling here: one process computes the plan, and the two
    // do not contend for the reconcile lock. Falling back to doing it in-process
    // is not a degraded mode — it is how the whole feature worked before the
    // service existed, and still how it works when the service is stopped.
    if !args.apply.dry_run && crate::ipc_client::request_sync() {
        outln!("asked the running service to reconcile now");
        outln!("(it owns the watch-derived rules; `wfwc rule list` shows the result)");
        return Ok(());
    }

    let report = sweep(firewall, &cfg)?;
    print_walk_notes(&report);
    outln!("{} executable(s) discovered\n", report.discovered);

    execute(firewall, &report.plan, &args.apply, "syncing watches")?;
    Ok(())
}
