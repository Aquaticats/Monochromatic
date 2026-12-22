//! What:
//! `wfwc edit` changes an existing firewall rule or folder rule in place.
//! Why:
//! a rule needs one command for action,
//! ports,
//! addresses,
//! profiles and name changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function edit(firewall: FirewallBackend, args: EditArgs, json: boolean): void;
//! ```

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// editing can fail on validation,
/// selection or firewall calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `FirewallBackend` and `NewRule`;
/// the first is the firewall trait and the second is a rule ready to add.
/// Why:
/// editing adds a replacement rule and deletes the old one through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend, NewRule } from './backend';
/// ```
use wfwc_core::backend::{
    FirewallBackend,
    NewRule,
};
/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` variant carries user-facing text.
/// Why:
/// a request with nothing to change,
/// a renamed wfwc rule or a port on a folder rule is rejected with that variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;
/// What:
/// the change record.
/// Why:
/// its `appeared` tells new rules from same-named old ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appeared } from './journal';
/// ```
use wfwc_core::journal;
/// What:
/// imports `Direction` and `Rule`,
/// the incoming-or-outgoing enum and one Windows rule record.
/// Why:
/// editing reads the old rule's direction and updates a copied rule record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Direction, Rule } from './model';
/// ```
use wfwc_core::model::Direction;

/// What:
/// imports `EditArgs`,
/// `SelectArgs` and `profiles_or` from the parsed arguments module.
/// Why:
/// edit reads its flags from `EditArgs`,
/// builds a `SelectArgs` to find the rule,
/// and resolves profile options through `profiles_or`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { EditArgs, SelectArgs } from './args';
/// import { profilesOr } from './args';
/// ```
use crate::args::{
    EditArgs,
    SelectArgs,
    profiles_or,
};
/// What:
/// imports `folder_ids`,
/// `report` and `targets` from the rule-changing module.
/// Why:
/// edit reuses folder detection,
/// change reporting and target selection instead of duplicating them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderIds, report, targets } from './cmd_change';
/// ```
use crate::cmd_change::{
    folder_ids,
    report,
    targets,
};
/// What:
/// imports `rule_json`,
/// the JSON view helper for one rule.
/// Why:
/// `edit --json` prints each stored rule through that helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleJson } from './cmd_rules';
/// ```
use crate::cmd_rules::rule_json;
/// What:
/// imports the `output` module itself.
/// Why:
/// `edit --json` and its hints call `output::json` and `output::hint`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as output from './output';
/// ```
use crate::output;

/// What:
/// `fn edit` replaces one rule with an altered copy that keeps its name,
/// or edits a folder rule.
/// Why:
/// changing a rule without deleting the original first keeps it present if Windows refuses the new values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function edit(firewall: FirewallBackend, args: EditArgs, json: boolean): void;
/// ```
pub fn edit(
    firewall: &dyn FirewallBackend,
    args: &EditArgs,
    json: bool,
) -> Result<()> {
    // `args.action.is_none() && ...` checks that every changeable option is absent; `is_none()` tests the optional action and `is_empty()` tests the profile list.
    if args.action.is_none()
        && args.port.is_none()
        && args.from.is_none()
        && args.profile.is_empty()
        && args.name.is_none()
    {
        // What: `Err(WfwcError::Invalid("...".to_string()))` converts the literal to an owned error string and wraps it as the failure variant.
        // Why: the person needs to know every flag that would have changed something.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('say what to change: --action, --port, --from, --profile or --name');
        // ```
        return Err(WfwcError::Invalid(
            "say what to change: --action, --port, --from, --profile or --name".to_string(),
        ));
    }
    // `if !folder_ids(&args.rule)?.is_empty()` borrows the query, returns early on error, and edits the folder rule when one matches.
    if !folder_ids(&args.rule)?.is_empty() {
        return edit_folder(firewall, args);
    }
    // What: `SelectArgs { rule: ..., every_match: false, apply: args.apply.clone() }` builds a selection request; `.clone()` copies the shared apply options into it.
    // Why: `targets` expects a `SelectArgs` and edit only ever acts on one selected rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selectArgs = { rule: args.rule, everyMatch: false, apply: { ...args.apply } };
    // ```
    let select_args = SelectArgs {
        rule: args.rule.clone(),
        every_match: false,
        apply: args.apply.clone(),
    };
    // `targets(firewall, &select_args)?` borrows the selection request and returns matching rules or an error.
    let old = targets(firewall, &select_args)?;
    // `let Some(rule) = old.first() else { return Ok(()); }` borrows the first rule or returns quietly when none matched.
    let Some(rule) = old.first() else {
        return Ok(());
    };
    crate::cmd_change::refuse_unrestorable(&old)?;
    // `NewRule::from(rule)` calls the conversion from a stored rule to a new-rule template, copying its fields.
    let mut new = NewRule::from(rule);
    // `if let Some(action) = args.action` copies the optional action flag; `action.into()` converts it to the model enum.
    if let Some(action) = args.action {
        new.action = action.into();
    }
    // `if let Some(port) = &args.port` borrows the optional port text; `match new.direction` chooses which side's port field to set.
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
    // `args.from.is_some()` checks whether an address option was given; `as_deref()` turns `Option<String>` into `Option<&str>` for the helper.
    if args.from.is_some() {
        new.detail.remote_addresses = crate::cmd_allow::addresses(args.from.as_deref());
    }
    // `profiles_or(&args.profile, new.profiles)` borrows the chosen profiles and falls back to the rule's current profiles.
    new.profiles = profiles_or(&args.profile, new.profiles);
    // `if let Some(name) = &args.name` borrows the optional new name.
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
    // `allow_builtin_change(&old, args.apply.yes)?` asks before changing Windows' own rules and returns false when declined.
    if !crate::confirm::allow_builtin_change(&old, args.apply.yes)? {
        outln!("nothing was changed");
        return Ok(());
    }
    // Add first: if Windows refuses the new values, the old rule is still there.
    // `firewall.add_rule(&new)?` borrows the replacement rule; `firewall.delete_rule(rule)?` borrows the old rule after the add succeeds.
    let what = format!("edit {}", args.rule);
    let before = firewall.list_rules()?;
    // Recorded before the change, so a failure partway can still be undone.
    crate::confirm::record(what.clone(), old.clone(), Vec::new())?;
    // Add first: if Windows refuses the new values, the old rule is still there.
    firewall.add_rule(&new)?;
    firewall.delete_rule(rule)?;
    // Only rules that were not there before: neighbours often share the display name.
    let stored = journal::appeared(&before, firewall.list_rules()?);
    crate::confirm::finish(what, old.clone(), stored.clone())?;
    if json {
        // `.iter().map(rule_json).collect()` borrows each stored rule and converts it into the JSON view type.
        let view: Vec<_> = stored.iter().map(rule_json).collect();
        return output::json(&view);
    }
    report("change", &old, true);
    output::hint("take it back with: wfwc undo");
    return Ok(());
}

/// What:
/// `fn edit_folder` updates the folder rule records matching the query.
/// Why:
/// folder rules live in configuration rather than Windows rules,
/// so their edit path differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function editFolder(firewall: FirewallBackend, args: EditArgs): void;
/// ```
fn edit_folder(
    firewall: &dyn FirewallBackend,
    args: &EditArgs,
) -> Result<()> {
    // `args.port.is_some() || args.from.is_some()` rejects options a folder rule cannot hold.
    if args.port.is_some() || args.from.is_some() {
        return Err(WfwcError::Invalid(
            "a folder rule has no ports or addresses".to_string(),
        ));
    }
    // `folder_ids(&args.rule)?` borrows the query and returns matching folder ids.
    let ids = folder_ids(&args.rule)?;
    // `config_store::load()?` loads the current configuration; `before.clone()` copies it so commit can compare before and after.
    let before = wfwc_core::config_store::load()?;
    let mut after = before.clone();
    // `.iter_mut().filter(...)` walks mutable watches whose id is in the selected list; `ids.contains(&w.id)` borrows the id.
    for folder in after
        .watches
        .iter_mut()
        .filter(|w| return ids.contains(&w.id))
    {
        // `if let Some(action) = args.action` updates the folder's action when specified; `action.into()` converts to the model enum.
        if let Some(action) = args.action {
            folder.action = action.into();
        }
        // `profiles_or(&args.profile, folder.profiles)` keeps the current profiles when no option was given.
        folder.profiles = profiles_or(&args.profile, folder.profiles);
        // `if let Some(name) = &args.name` stores the optional new label as an owned copy.
        if let Some(name) = &args.name {
            folder.label = Some(name.clone());
        }
    }
    // `crate::cmd_folders::commit(...)` borrows the firewall, the before and after configs, and the apply options; `?` returns its error.
    crate::cmd_folders::commit(
        firewall,
        &before,
        &after,
        &args.apply,
        format!("edit {}", args.rule),
    )?;
    return Ok(());
}
