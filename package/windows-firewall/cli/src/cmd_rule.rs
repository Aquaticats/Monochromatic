//! `wfwc rule ...`

use wfwc_core::backend::FirewallBackend;
use wfwc_core::compose::{RuleSpec, build, build_with_id};
use wfwc_core::error::WfwcError;
use wfwc_core::guard;
use wfwc_core::identity::{Classification, classify};
use wfwc_core::model::{Origin, Rule};
use wfwc_core::plan::Plan;
use wfwc_core::scan_path::resolve_program;
use wfwc_core::{Result, TEST_GROUP};

use crate::cli::{
    ApplyOptions, RuleAddArgs, RuleListArgs, RuleRemoveArgs, RuleUpdateArgs, profiles_from,
};
use crate::confirm::execute;
use crate::render;

pub fn list(firewall: &dyn FirewallBackend, args: &RuleListArgs, json: bool) -> Result<()> {
    let all = firewall.list_rules()?;

    // Filter, then sort. Sorting matters: the COM enumeration order is not
    // documented to be stable, so without this the same command could print the
    // same rules in a different order on consecutive runs, which makes diffing
    // two invocations useless.
    let mut rules: Vec<Rule> = all
        .into_iter()
        .filter(|r| args.all || r.is_wfwc_grouped())
        .filter(|r| match &args.filter {
            None => true,
            Some(needle) => {
                let n = needle.to_lowercase();
                r.name.to_lowercase().contains(&n)
                    || r.program
                        .as_deref()
                        .is_some_and(|p| p.to_lowercase().contains(&n))
            }
        })
        .collect();

    // Populate the id column. `Rule` comes back from the backend with `id: None`
    // — the backend's job is a faithful transcription of what COM reported, and
    // deriving identity from it is this layer's job.
    for r in &mut rules {
        if let Classification::Managed(ident) = classify(r) {
            r.id = Some(ident.id);
        }
    }

    rules.sort_by(|a, b| a.name.cmp(&b.name));

    if json {
        let view: Vec<_> = rules.iter().map(render::rule_json).collect();
        outln!("{}", serde_json::to_string_pretty(&view)?);
        return Ok(());
    }

    outln!("{}", render::rules_table(&rules, args.all));

    // A bare `wfwc rule list` on a fresh install prints "no rules matched",
    // which is accurate but unhelpful — it looks like the command failed rather
    // than like there is nothing yet. Say what would change that.
    if rules.is_empty() && !args.all {
        outln!("\nwfwc has not created any rules yet.");
        outln!("`wfwc rule list --all` shows the rules already on this machine.");
    } else if !json {
        outln!("\n{} rule(s)", rules.len());
    }

    Ok(())
}

/// Every rule wfwc manages, paired with its identity.
///
/// The shared lookup behind `remove`, `update`, and `prune`. Foreign rules are
/// dropped here, once, so no command downstream can accidentally act on one.
fn managed(firewall: &dyn FirewallBackend) -> Result<Vec<(Rule, String)>> {
    Ok(firewall
        .list_rules()?
        .into_iter()
        .filter_map(|r| match classify(&r) {
            Classification::Managed(ident) => Some((r, ident.id)),
            _ => None,
        })
        .collect())
}

pub fn add(firewall: &dyn FirewallBackend, args: &RuleAddArgs, _json: bool) -> Result<()> {
    // Resolve before anything else: this is where a typo'd path is caught, and
    // it is also what strips the `\\?\` prefix that canonicalize adds. A verbatim
    // path in ApplicationName produces a rule that looks right and never matches.
    let program = resolve_program(&args.program)?;

    let spec = RuleSpec {
        program: program.clone(),
        direction: args.direction.into(),
        action: args.action.into(),
        profiles: profiles_from(&args.profile),
        origin: Origin::Manual,
        label: args.label.clone(),
    };

    // Warn about an existing rule for the same program and direction rather than
    // refusing. Duplicates are legal and occasionally intended (different
    // profiles), but far more often they mean the command was run twice.
    let existing = managed(firewall)?;
    let clashes = existing
        .iter()
        .filter(|(r, _)| {
            r.program.as_deref() == Some(program.as_str()) && r.direction == spec.direction
        })
        .count();
    if clashes > 0 {
        outln!(
            "note: {clashes} wfwc rule(s) already cover this program in the same direction\n"
        );
    }

    let rule = build(&spec)?;
    guard::check_total_cap(existing.len(), &{
        let mut p = Plan::new();
        p.add(rule.clone(), "");
        p
    })?;

    let mut plan = Plan::new();
    plan.add(rule, format!("new rule for {program}"));

    execute(firewall, &plan, &args.apply, "adding a firewall rule")?;
    Ok(())
}

pub fn remove(firewall: &dyn FirewallBackend, args: &RuleRemoveArgs, _json: bool) -> Result<()> {
    let all = managed(firewall)?;

    let targets: Vec<&(Rule, String)> = match (&args.id, &args.program) {
        (Some(id), _) => all.iter().filter(|(_, rid)| rid == id).collect(),
        (None, Some(p)) => {
            // Case-insensitive, because Windows paths are, and a user retyping a
            // path from `wf.msc` will not match our casing exactly.
            let want = p.to_lowercase();
            all.iter()
                .filter(|(r, _)| {
                    r.program
                        .as_deref()
                        .is_some_and(|rp| rp.to_lowercase() == want)
                })
                .collect()
        }
        (None, None) => {
            return Err(WfwcError::Invalid(
                "specify either an id or --program\n\
                 hint: `wfwc rule list` shows the id of every rule wfwc manages"
                    .to_string(),
            ));
        }
    };

    if targets.is_empty() {
        return Err(WfwcError::Invalid(match (&args.id, &args.program) {
            (Some(id), _) => format!(
                "no wfwc rule with id {id}\n\
                 hint: wfwc only manages rules it created; `wfwc rule list --all` \
                 shows the rest, which wfwc will not modify"
            ),
            _ => "no wfwc rule covers that program".to_string(),
        }));
    }

    let mut plan = Plan::new();
    for (rule, id) in targets {
        plan.remove(&rule.name, format!("removing rule {id}"));
    }

    execute(firewall, &plan, &args.apply, "removing a firewall rule")?;
    Ok(())
}

pub fn update(firewall: &dyn FirewallBackend, args: &RuleUpdateArgs, _json: bool) -> Result<()> {
    if args.action.is_none() && args.direction.is_none() && args.profile.is_empty() {
        return Err(WfwcError::Invalid(
            "nothing to change — pass at least one of --action, --direction, or --profile"
                .to_string(),
        ));
    }

    let all = managed(firewall)?;
    let (rule, id) = all
        .iter()
        .find(|(_, rid)| *rid == args.id)
        .ok_or_else(|| {
            WfwcError::Invalid(format!(
                "no wfwc rule with id {}\n\
                 hint: `wfwc rule list` shows the id of every rule wfwc manages",
                args.id
            ))
        })?;

    let program = rule.program.clone().ok_or_else(|| {
        WfwcError::Invalid(format!("rule {id} has no program path and cannot be updated"))
    })?;

    let spec = RuleSpec {
        program,
        direction: args.direction.map(Into::into).unwrap_or(rule.direction),
        action: args.action.map(Into::into).unwrap_or(rule.action),
        profiles: if args.profile.is_empty() {
            rule.profiles
        } else {
            profiles_from(&args.profile)
        },
        origin: Origin::Manual,
        label: None,
    };

    // The COM API offers no in-place update addressable by a stable key, so an
    // update is remove-then-add. `build_with_id` carries the id across, which is
    // what makes this a modification rather than a delete-and-recreate: anything
    // holding the old id still finds the rule afterwards.
    //
    // Plan::apply orders removals before additions, so there is never a moment
    // when both the old and new rule exist — which matters, because Windows'
    // fixed precedence would apply the block of the pair.
    let mut plan = Plan::new();
    plan.remove(&rule.name, format!("replacing rule {id}"));
    plan.add(build_with_id(&spec, id)?, format!("updated rule {id}"));

    execute(firewall, &plan, &args.apply, "updating a firewall rule")?;
    Ok(())
}

pub fn prune(firewall: &dyn FirewallBackend, apply_options: &ApplyOptions, _json: bool) -> Result<()> {
    let mut plan = Plan::new();
    let mut seen = 0usize;

    for rule in firewall.list_rules()? {
        // Rules from an aborted integration-test run carry their own group and
        // are cleaned up by `mise run test:integration:clean`, not by this.
        if rule.grouping == TEST_GROUP {
            continue;
        }
        if let Classification::Orphan(why) = classify(&rule) {
            seen += 1;
            plan.remove(&rule.name, format!("orphaned wfwc rule: {why}"));
        }
    }

    if seen == 0 {
        outln!("no orphaned wfwc rules found");
        return Ok(());
    }

    outln!(
        "found {seen} rule(s) tagged `{}` that wfwc can no longer identify.\n\
         these usually come from renaming a rule or editing its description in wf.msc.\n",
        wfwc_core::GROUP
    );

    execute(firewall, &plan, apply_options, "pruning orphaned rules")?;
    Ok(())
}
