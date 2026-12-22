//! Changing existing rules: `enable`, `disable`, `remove`, `edit` and `undo`.

use wfwc_core::Result;
use wfwc_core::backend::{FirewallBackend, NewRule};
use wfwc_core::error::WfwcError;
use wfwc_core::journal;
use wfwc_core::model::{Direction, Rule};
use wfwc_core::rule_lookup::short_id;
use wfwc_core::system_text::readable_name;

use crate::args::{EditArgs, SelectArgs, UndoArgs, profiles_or};
use crate::cmd_rules::{rule_json, select};
use crate::output::{self, GOOD, WARN, direction_word, local_time, paint};

/// The folder rule the query names, as ids.
fn folder_ids(query: &str) -> Result<Vec<String>> {
    let config = wfwc_core::config_store::load()?;
    return Ok(crate::cmd_folders::matching(&config, query).into_iter().map(|w| return w.id).collect());
}

/// Refuse to change a rule a folder rule made: the next sync would undo the change.
fn refuse_folder_made(rules: &[Rule]) -> Result<()> {
    if let Some(folder) = rules.iter().find_map(crate::cmd_rules::folder_of) {
        return Err(WfwcError::Invalid(format!(
            "that rule was made by folder rule {folder}; change the folder rule instead\nhint: wfwc show {folder}"
        )));
    }
    return Ok(());
}

/// The rules to act on. Several matches need `--every-match`, so one is never picked silently.
fn targets(firewall: &dyn FirewallBackend, args: &SelectArgs) -> Result<Vec<Rule>> {
    let found = select(&firewall.list_rules()?, &args.rule)?;
    if found.len() > 1 && !args.every_match {
        let lines: Vec<String> = found
            .iter()
            .map(|r| return format!("  {}  {} {}", short_id(r), direction_word(r.direction), readable_name(&r.name)))
            .collect();
        return Err(WfwcError::Invalid(format!(
            "{} rules match {:?}:\n{}\nhint: use one id, or add --every-match",
            found.len(),
            args.rule,
            lines.join("\n")
        )));
    }
    refuse_folder_made(&found)?;
    return Ok(found);
}

/// Print one line per rule that was, or would be, changed.
fn report(verb: &str, rules: &[Rule], done: bool) {
    let lead = if done { paint(GOOD, "done:") } else { paint(WARN, "would:") };
    for rule in rules {
        outln!("{lead} {verb} {} rule \"{}\"", direction_word(rule.direction), readable_name(&rule.name));
    }
}

/// `enable` and `disable`.
pub fn set_enabled(firewall: &dyn FirewallBackend, args: &SelectArgs, enabled: bool, json: bool) -> Result<()> {
    let verb = if enabled { "enable" } else { "disable" };
    let folders = folder_ids(&args.rule)?;
    if !folders.is_empty() {
        return crate::cmd_folders::set_enabled(firewall, &folders, enabled, &args.apply, format!("{verb} {}", args.rule));
    }
    let rules: Vec<Rule> = targets(firewall, args)?.into_iter().filter(|r| return r.enabled != enabled).collect();
    if rules.is_empty() {
        outln!("already {verb}d; nothing to change");
        return Ok(());
    }
    if args.apply.dry_run {
        report(verb, &rules, false);
        return Ok(());
    }
    if !crate::confirm::allow_builtin_change(&rules, args.apply.yes)? {
        outln!("nothing was changed");
        return Ok(());
    }
    let mut changed = Vec::new();
    for rule in &rules {
        firewall.set_enabled(rule, enabled)?;
        changed.push(Rule { enabled, ..rule.clone() });
    }
    crate::confirm::record(format!("{verb} {}", args.rule), rules.clone(), changed.clone())?;
    if json {
        let view: Vec<_> = changed.iter().map(rule_json).collect();
        return output::json(&view);
    }
    report(verb, &rules, true);
    output::hint("take it back with: wfwc undo");
    return Ok(());
}

/// `remove`.
pub fn remove(firewall: &dyn FirewallBackend, args: &SelectArgs, json: bool) -> Result<()> {
    let folders = folder_ids(&args.rule)?;
    if !folders.is_empty() {
        return crate::cmd_folders::remove(firewall, &folders, &args.apply, format!("remove {}", args.rule));
    }
    let rules = targets(firewall, args)?;
    if args.apply.dry_run {
        report("remove", &rules, false);
        return Ok(());
    }
    if !crate::confirm::allow_builtin_change(&rules, args.apply.yes)? {
        outln!("nothing was changed");
        return Ok(());
    }
    crate::confirm::change(firewall, format!("remove {}", args.rule), rules.clone(), Vec::new())?;
    if json {
        let view: Vec<_> = rules.iter().map(rule_json).collect();
        return output::json(&view);
    }
    report("remove", &rules, true);
    output::hint("take it back with: wfwc undo");
    return Ok(());
}

/// `edit`: replace one rule with an altered copy that keeps its name.
pub fn edit(firewall: &dyn FirewallBackend, args: &EditArgs, json: bool) -> Result<()> {
    if args.action.is_none() && args.port.is_none() && args.from.is_none() && args.profile.is_empty() && args.name.is_none() {
        return Err(WfwcError::Invalid(
            "say what to change: --action, --port, --from, --profile or --name".to_string(),
        ));
    }
    if !folder_ids(&args.rule)?.is_empty() {
        return edit_folder(firewall, args);
    }
    let select_args = SelectArgs {
        rule: args.rule.clone(),
        every_match: false,
        apply: args.apply.clone(),
    };
    let old = targets(firewall, &select_args)?;
    let Some(rule) = old.first() else {
        return Ok(());
    };
    let mut new = NewRule::from(rule);
    if let Some(action) = args.action {
        new.action = action.into();
    }
    if let Some(port) = &args.port {
        match new.direction {
            Direction::In => new.detail.local_ports = port.clone(),
            Direction::Out => new.detail.remote_ports = port.clone(),
        }
        // Ports need a protocol; TCP is what a port number usually means.
        if new.detail.protocol == wfwc_core::model::PROTOCOL_ANY {
            new.detail.protocol = wfwc_core::model::PROTOCOL_TCP;
        }
    }
    if args.from.is_some() {
        new.detail.remote_addresses = crate::cmd_allow::addresses(args.from.as_deref());
    }
    new.profiles = profiles_or(&args.profile, new.profiles);
    if let Some(name) = &args.name {
        // wfwc's own rules keep their generated name, which carries the id they are recognised by.
        if rule.is_wfwc_grouped() {
            return Err(WfwcError::Invalid("rules wfwc created cannot be renamed".to_string()));
        }
        new.name = name.clone();
    }
    if args.apply.dry_run {
        report("change", &old, false);
        return Ok(());
    }
    if !crate::confirm::allow_builtin_change(&old, args.apply.yes)? {
        outln!("nothing was changed");
        return Ok(());
    }
    // Add first: if Windows refuses the new values, the old rule is still there.
    firewall.add_rule(&new)?;
    firewall.delete_rule(rule)?;
    let stored: Vec<Rule> = firewall.list_rules()?.into_iter().filter(|r| return r.name == new.name).collect();
    crate::confirm::record(format!("edit {}", args.rule), old.clone(), stored.clone())?;
    if json {
        let view: Vec<_> = stored.iter().map(rule_json).collect();
        return output::json(&view);
    }
    report("change", &old, true);
    output::hint("take it back with: wfwc undo");
    return Ok(());
}

/// `edit` on a folder rule.
fn edit_folder(firewall: &dyn FirewallBackend, args: &EditArgs) -> Result<()> {
    if args.port.is_some() || args.from.is_some() {
        return Err(WfwcError::Invalid("a folder rule has no ports or addresses".to_string()));
    }
    let ids = folder_ids(&args.rule)?;
    let before = wfwc_core::config_store::load()?;
    let mut after = before.clone();
    for folder in after.watches.iter_mut().filter(|w| return ids.contains(&w.id)) {
        if let Some(action) = args.action {
            folder.action = action.into();
        }
        folder.profiles = profiles_or(&args.profile, folder.profiles);
        if let Some(name) = &args.name {
            folder.label = Some(name.clone());
        }
    }
    crate::cmd_folders::commit(firewall, &before, &after, &args.apply, format!("edit {}", args.rule))?;
    return Ok(());
}

/// `undo`.
pub fn undo(firewall: &dyn FirewallBackend, args: &UndoArgs, json: bool) -> Result<()> {
    if args.list {
        let changes = journal::read(&journal::path())?;
        if json {
            return output::json(&changes);
        }
        if changes.is_empty() {
            outln!("no changes are recorded");
        }
        for change in changes.iter().rev() {
            outln!("{}  {}", local_time(&change.at), change.what);
        }
        return Ok(());
    }
    let change = journal::undo_last(firewall, &journal::path())?;
    if let Some(watches) = &change.folders {
        let mut config = wfwc_core::config_store::load()?;
        config.watches = watches.clone();
        wfwc_core::config_store::save(&config)?;
        let report = wfwc_core::sweep::sweep(firewall, &config)?;
        wfwc_core::plan::apply(firewall, &report.plan)?;
    }
    if json {
        return output::json(&change);
    }
    outln!("{} undid \"{}\" from {}", paint(GOOD, "done:"), change.what, local_time(&change.at));
    return Ok(());
}
