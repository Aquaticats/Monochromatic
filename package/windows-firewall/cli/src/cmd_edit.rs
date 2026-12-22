//! `wfwc edit`.

use wfwc_core::Result;
use wfwc_core::backend::{
    FirewallBackend,
    NewRule,
};
use wfwc_core::error::WfwcError;
use wfwc_core::model::{
    Direction,
    Rule,
};

use crate::args::{
    EditArgs,
    SelectArgs,
    profiles_or,
};
use crate::cmd_change::{
    folder_ids,
    report,
    targets,
};
use crate::cmd_rules::rule_json;
use crate::output;

/// `edit`:
/// replace one rule with an altered copy that keeps its name.
pub fn edit(
    firewall: &dyn FirewallBackend,
    args: &EditArgs,
    json: bool,
) -> Result<()> {
    if args.action.is_none()
        && args.port.is_none()
        && args.from.is_none()
        && args.profile.is_empty()
        && args.name.is_none()
    {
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
            return Err(WfwcError::Invalid(
                "rules wfwc created cannot be renamed".to_string(),
            ));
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
    let stored: Vec<Rule> = firewall
        .list_rules()?
        .into_iter()
        .filter(|r| return r.name == new.name)
        .collect();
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
fn edit_folder(
    firewall: &dyn FirewallBackend,
    args: &EditArgs,
) -> Result<()> {
    if args.port.is_some() || args.from.is_some() {
        return Err(WfwcError::Invalid(
            "a folder rule has no ports or addresses".to_string(),
        ));
    }
    let ids = folder_ids(&args.rule)?;
    let before = wfwc_core::config_store::load()?;
    let mut after = before.clone();
    for folder in after
        .watches
        .iter_mut()
        .filter(|w| return ids.contains(&w.id))
    {
        if let Some(action) = args.action {
            folder.action = action.into();
        }
        folder.profiles = profiles_or(&args.profile, folder.profiles);
        if let Some(name) = &args.name {
            folder.label = Some(name.clone());
        }
    }
    crate::cmd_folders::commit(
        firewall,
        &before,
        &after,
        &args.apply,
        format!("edit {}", args.rule),
    )?;
    return Ok(());
}
