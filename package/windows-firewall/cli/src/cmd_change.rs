//! Changing existing rules:
//! `enable`,
//! `disable`,
//! `remove`.

use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::error::WfwcError;
use wfwc_core::model::{
    Direction,
    Rule,
};
use wfwc_core::rule_lookup::short_id;
use wfwc_core::system_text::readable_name;

use crate::args::SelectArgs;
use crate::cmd_rules::{
    rule_json,
    select,
};
use crate::output::{
    self,
    GOOD,
    WARN,
    direction_word,
    paint,
};

/// The folder rule the query names,
/// as ids.
pub fn folder_ids(query: &str) -> Result<Vec<String>> {
    let config = wfwc_core::config_store::load()?;
    return Ok(crate::cmd_folders::matching(&config, query)
        .into_iter()
        .map(|w| return w.id)
        .collect());
}

/// Refuse to change a rule a folder rule made:
/// the next sync would undo the change.
fn refuse_folder_made(rules: &[Rule]) -> Result<()> {
    if let Some(folder) = rules.iter().find_map(crate::cmd_rules::folder_of) {
        return Err(WfwcError::Invalid(format!(
            "that rule was made by folder rule {folder}; change the folder rule instead\nhint: wfwc show {folder}"
        )));
    }
    return Ok(());
}

/// The rules to act on.
/// Several matches need `--every-match`,
/// so one is never picked silently.
pub fn targets(
    firewall: &dyn FirewallBackend,
    args: &SelectArgs,
) -> Result<Vec<Rule>> {
    let found = select(&firewall.list_rules()?, &args.rule)?;
    if found.len() > 1 && !args.every_match {
        let lines: Vec<String> = found
            .iter()
            .map(|r| {
                return format!(
                    "  {}  {} {}",
                    short_id(r),
                    direction_word(r.direction),
                    readable_name(&r.name)
                );
            })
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

/// Print one line per rule that was,
/// or would be,
/// changed.
pub fn report(
    verb: &str,
    rules: &[Rule],
    done: bool,
) {
    let lead = if done {
        paint(GOOD, "done:")
    } else {
        paint(WARN, "would:")
    };
    // "enable", "disable", "remove" and "change" all take a plain "d" for the past.
    let past = if done { "d" } else { "" };
    for rule in rules {
        let side = match rule.direction {
            Direction::In => "incoming",
            Direction::Out => "outgoing",
        };
        outln!(
            "{lead} {verb}{past} the {side} rule \"{}\"",
            readable_name(&rule.name)
        );
    }
}

/// `enable` and `disable`.
pub fn set_enabled(
    firewall: &dyn FirewallBackend,
    args: &SelectArgs,
    enabled: bool,
    json: bool,
) -> Result<()> {
    let verb = if enabled { "enable" } else { "disable" };
    let folders = folder_ids(&args.rule)?;
    if !folders.is_empty() {
        return crate::cmd_folders::set_enabled(
            firewall,
            &folders,
            enabled,
            &args.apply,
            format!("{verb} {}", args.rule),
        );
    }
    let rules: Vec<Rule> = targets(firewall, args)?
        .into_iter()
        .filter(|r| return r.enabled != enabled)
        .collect();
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
        changed.push(Rule {
            enabled,
            ..rule.clone()
        });
    }
    crate::confirm::record(
        format!("{verb} {}", args.rule),
        rules.clone(),
        changed.clone(),
    )?;
    if json {
        let view: Vec<_> = changed.iter().map(rule_json).collect();
        return output::json(&view);
    }
    report(verb, &rules, true);
    output::hint("take it back with: wfwc undo");
    return Ok(());
}

/// `remove`.
pub fn remove(
    firewall: &dyn FirewallBackend,
    args: &SelectArgs,
    json: bool,
) -> Result<()> {
    let folders = folder_ids(&args.rule)?;
    if !folders.is_empty() {
        return crate::cmd_folders::remove(
            firewall,
            &folders,
            &args.apply,
            format!("remove {}", args.rule),
        );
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
    crate::confirm::change(
        firewall,
        format!("remove {}", args.rule),
        rules.clone(),
        Vec::new(),
    )?;
    if json {
        let view: Vec<_> = rules.iter().map(rule_json).collect();
        return output::json(&view);
    }
    report("remove", &rules, true);
    output::hint("take it back with: wfwc undo");
    return Ok(());
}
