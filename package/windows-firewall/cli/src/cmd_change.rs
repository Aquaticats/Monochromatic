//! What:
//! `enable`,
//! `disable` and `remove` change existing firewall rules.
//! Why:
//! each operation finds matching rules,
//! asks before touching Windows' own rules and records the change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function setEnabled(firewall: FirewallBackend, args: SelectArgs, enabled: boolean, json: boolean): void;
//! function remove(firewall: FirewallBackend, args: SelectArgs, json: boolean): void;
//! ```

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// selection,
/// confirmation and firewall writes can fail.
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
/// these commands list,
/// enable,
/// disable and delete rules through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend } from './backend';
/// ```
use wfwc_core::backend::FirewallBackend;
/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` variant carries user-facing text.
/// Why:
/// an ambiguous selection or a folder-made rule is reported as an invalid request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;
/// What:
/// imports `Direction` and `Rule`,
/// the incoming-or-outgoing enum and one Windows rule record.
/// Why:
/// reporting uses direction words and edits copy rule records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Direction, Rule } from './model';
/// ```
use wfwc_core::model::{
    Direction,
    Rule,
};
/// What:
/// imports `short_id`,
/// the helper that extracts a rule's short id.
/// Why:
/// the multi-match error lists each match with the id the person can type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shortId } from './rule_lookup';
/// ```
use wfwc_core::rule_lookup::short_id;
/// What:
/// imports `readable_name`,
/// the helper that resolves Windows resource references in a name.
/// Why:
/// printed errors and success lines show display names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readableName } from './system_text';
/// ```
use wfwc_core::system_text::readable_name;

/// What:
/// imports `SelectArgs`,
/// the parsed options that identify one or more rules.
/// Why:
/// each handler takes the same selection options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SelectArgs } from './args';
/// ```
use crate::args::SelectArgs;
/// What:
/// imports `rule_json` and `select` from the rules module.
/// Why:
/// these handlers reuse rule JSON conversion and query selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleJson, select } from './cmd_rules';
/// ```
use crate::cmd_rules::{
    rule_json,
    select,
};
/// What:
/// imports the output helpers `self`,
/// `GOOD`,
/// `WARN`,
/// `direction_word` and `paint`.
/// Why:
/// reports use the shared colours,
/// direction words and JSON printer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, GOOD, WARN, directionWord, paint } from './output';
/// ```
use crate::output::{
    self,
    GOOD,
    WARN,
    direction_word,
    paint,
};

/// What:
/// `fn folder_ids` returns the ids of folder rules that `query` names.
/// Why:
/// enable,
/// disable and remove must route folder rules to the folder-rule config instead of Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderIds(query: string): string[];
/// ```
pub fn folder_ids(query: &str) -> Result<Vec<String>> {
    // `config_store::load()?` loads the configuration and `?` returns early on read failure.
    let config = wfwc_core::config_store::load()?;
    // What: `crate::cmd_folders::matching(&config, query).into_iter().map(|w| return w.id).collect()` borrows the config, moves matched watches and extracts their owned ids.
    // Why: callers only need ids to edit or remove the matching folder rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return matching(config, query).map(w => w.id);
    // ```
    return Ok(crate::cmd_folders::matching(&config, query)
        .into_iter()
        .map(|w| return w.id)
        .collect());
}

/// What:
/// `fn refuse_folder_made` rejects a request that would change a rule a folder rule made.
/// Why:
/// the next sync would undo the change,
/// so the person is pointed at the folder rule instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseFolderMade(rules: Rule[]): void;
/// ```
fn refuse_folder_made(rules: &[Rule]) -> Result<()> {
    // `rules.iter().find_map(crate::cmd_rules::folder_of)` borrows rules and returns the first folder id found.
    if let Some(folder) = rules.iter().find_map(crate::cmd_rules::folder_of) {
        // `Err(WfwcError::Invalid(format!(...)))` reports the owning folder id and its `show` hint.
        return Err(WfwcError::Invalid(format!(
            "that rule was made by folder rule {folder}; change the folder rule instead\nhint: wfwc show {folder}"
        )));
    }
    return Ok(());
}

/// What:
/// `fn targets` returns the rules to act on,
/// refusing several matches unless every match was requested.
/// Why:
/// one rule is never picked silently when a query is ambiguous.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targets(firewall: FirewallBackend, args: SelectArgs): Rule[];
/// ```
pub fn targets(
    firewall: &dyn FirewallBackend,
    args: &SelectArgs,
) -> Result<Vec<Rule>> {
    // `select(&firewall.list_rules()?, &args.rule)?` lists rules, borrows the query and returns the matches or a not-found error.
    let found = select(&firewall.list_rules()?, &args.rule)?;
    if found.len() > 1 && !args.every_match {
        // What: `.iter().map(...).collect()` builds one formatted line per match; `short_id(r)` and `direction_word` borrow each rule for the text.
        // Why: the error shows each matching rule's id so the person can pick one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = found.map(r => `  ${shortId(r)}  ${directionWord(r.direction)} ${readableName(r.name)}`);
        // ```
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
        // `lines.join("\n")` joins the owned lines with newlines for the error body.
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

/// What:
/// `fn report` prints one line per rule that was,
/// or would be,
/// changed.
/// Why:
/// previews and completed changes use the same wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function report(verb: string, rules: Rule[], done: boolean): void;
/// ```
pub fn report(
    verb: &str,
    rules: &[Rule],
    done: bool,
) {
    // `if done { paint(GOOD, "done:") } else { paint(WARN, "would:") }` picks the lead word and colour.
    let lead = if done {
        paint(GOOD, "done:")
    } else {
        paint(WARN, "would:")
    };
    // "enable", "disable", "remove" and "change" all take a plain "d" for the past.
    let past = if done { "d" } else { "" };
    // `for rule in rules` borrows each rule; `match rule.direction` chooses the side word.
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

/// What:
/// `fn set_enabled` implements `enable` and `disable` for folder rules and Windows rules.
/// Why:
/// both commands share selection,
/// confirmation,
/// writing and recording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setEnabled(firewall: FirewallBackend, args: SelectArgs, enabled: boolean, json: boolean): void;
/// ```
pub fn set_enabled(
    firewall: &dyn FirewallBackend,
    args: &SelectArgs,
    enabled: bool,
    json: bool,
) -> Result<()> {
    // `if enabled { "enable" } else { "disable" }` picks the verb used in reports and journal entries.
    let verb = if enabled { "enable" } else { "disable" };
    // `folder_ids(&args.rule)?` borrows the query and finds matching folder rules.
    let folders = folder_ids(&args.rule)?;
    if !folders.is_empty() {
        // `&folders` borrows the id list, `format!("{verb} {}", args.rule)` builds the journal label and `&args.apply` borrows shared flags.
        return crate::cmd_folders::set_enabled(
            firewall,
            &folders,
            enabled,
            &args.apply,
            format!("{verb} {}", args.rule),
        );
    }
    // What: `targets(firewall, args)?.into_iter().filter(|r| return r.enabled != enabled).collect()` moves matched rules, keeps only those whose state would change, and collects them.
    // Why: asking to enable an already-enabled rule should do nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rules = targets(firewall, args).filter(r => r.enabled !== enabled);
    // ```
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
    // `allow_builtin_change(&rules, args.apply.yes)?` asks before changing Windows' own rules.
    if !crate::confirm::allow_builtin_change(&rules, args.apply.yes)? {
        outln!("nothing was changed");
        return Ok(());
    }
    // `let mut changed = Vec::new();` collects the updated rule copies for the journal and JSON view.
    let mut changed = Vec::new();
    // `for rule in &rules` borrows each old rule; `firewall.set_enabled(rule, enabled)?` writes the new state.
    for rule in &rules {
        firewall.set_enabled(rule, enabled)?;
        // `Rule { enabled, ..rule.clone() }` builds a changed copy with the new flag and the other fields cloned from the old rule.
        changed.push(Rule {
            enabled,
            ..rule.clone()
        });
    }
    // `rules.clone()` and `changed.clone()` copy both sides into the journal before the originals are used for reporting.
    crate::confirm::record(
        format!("{verb} {}", args.rule),
        rules.clone(),
        changed.clone(),
    )?;
    if json {
        // `.iter().map(rule_json).collect()` borrows each changed rule and converts it to the JSON view type.
        let view: Vec<_> = changed.iter().map(rule_json).collect();
        return output::json(&view);
    }
    report(verb, &rules, true);
    output::hint("take it back with: wfwc undo");
    return Ok(());
}

/// What:
/// `fn remove` implements `remove` for folder rules and Windows rules.
/// Why:
/// deleting a rule needs the same selection,
/// confirmation and undo recording as changing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remove(firewall: FirewallBackend, args: SelectArgs, json: boolean): void;
/// ```
pub fn remove(
    firewall: &dyn FirewallBackend,
    args: &SelectArgs,
    json: bool,
) -> Result<()> {
    // `folder_ids(&args.rule)?` checks for a matching folder rule first.
    let folders = folder_ids(&args.rule)?;
    if !folders.is_empty() {
        // `crate::cmd_folders::remove` borrows the id list and apply flags and deletes the folder rule.
        return crate::cmd_folders::remove(
            firewall,
            &folders,
            &args.apply,
            format!("remove {}", args.rule),
        );
    }
    // `targets(firewall, args)?` returns matching Windows rules or an error.
    let rules = targets(firewall, args)?;
    if args.apply.dry_run {
        report("remove", &rules, false);
        return Ok(());
    }
    // `allow_builtin_change(&rules, args.apply.yes)?` asks before deleting Windows' own rules.
    if !crate::confirm::allow_builtin_change(&rules, args.apply.yes)? {
        outln!("nothing was changed");
        return Ok(());
    }
    // `crate::confirm::change(...)` deletes the rules through the firewall and records them for undo; `rules.clone()` keeps the original list for reporting.
    crate::confirm::change(
        firewall,
        format!("remove {}", args.rule),
        rules.clone(),
        Vec::new(),
    )?;
    if json {
        // `.iter().map(rule_json).collect()` converts each removed rule into the JSON view type.
        let view: Vec<_> = rules.iter().map(rule_json).collect();
        return output::json(&view);
    }
    report("remove", &rules, true);
    output::hint("take it back with: wfwc undo");
    return Ok(());
}
