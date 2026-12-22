//! What:
//! `wfwc rules` lists firewall rules and `wfwc show` displays one in detail.
//! Why:
//! the listing combines folder rules and Windows rules with shared filtering,
//! naming and selection helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function list(firewall: FirewallBackend, args: RulesArgs, json: boolean): void;
//! ```

/// What:
/// imports `Cell` and `Color` from `comfy-table`;
/// a cell is one table value and color tints it.
/// Why:
/// the rules and folder tables build coloured action and enabled cells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cell, Color } from 'comfy-table';
/// ```
use comfy_table::{
    Cell,
    Color,
};
/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// listing rules and loading config can fail.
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
/// the listing reads rules through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend } from './backend';
/// ```
use wfwc_core::backend::FirewallBackend;
/// What:
/// imports `Watch`,
/// one folder-rule configuration record.
/// Why:
/// the listing includes folder rules alongside Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Watch } from './config';
/// ```
use wfwc_core::config::Watch;
/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` variant carries user-facing text.
/// Why:
/// a query that matches no rule returns that validation error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;
/// What:
/// imports `Classification` and `classify`,
/// the identity classifier and its result enum.
/// Why:
/// `folder_of` only treats managed rules with a watch origin as folder-made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Classification, classify } from './identity';
/// ```
use wfwc_core::identity::{
    Classification,
    classify,
};
/// What:
/// imports `Direction` and `Rule`,
/// the incoming-or-outgoing enum and one Windows rule record.
/// Why:
/// the listing filters by direction and formats rule fields.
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
/// imports `find`,
/// `mentions` and `short_id`,
/// the rule lookup helpers for matching,
/// search and ids.
/// Why:
/// the listing filters by search text and `select` looks rules up by id,
/// name or program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { find, mentions, shortId } from './rule_lookup';
/// ```
use wfwc_core::rule_lookup::{
    find,
    mentions,
    short_id,
};
/// What:
/// imports `readable_name`,
/// the helper that resolves Windows resource references in a name.
/// Why:
/// the listing displays resolved names while searching both raw and readable forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readableName } from './system_text';
/// ```
use wfwc_core::system_text::readable_name;

/// What:
/// imports `RulesArgs`,
/// the parsed filter options for the rules listing.
/// Why:
/// filtering reads search,
/// all,
/// mine,
/// direction and off flags from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RulesArgs } from './args';
/// ```
use crate::args::RulesArgs;
/// What:
/// imports the output helpers `self`,
/// `action_cell`,
/// `direction_word`,
/// `file_name` and `protocol_word`.
/// Why:
/// the rules table uses shared JSON output,
/// coloured action cells,
/// direction,
/// filename and protocol words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, actionCell, directionWord, fileName, protocolWord } from './output';
/// ```
use crate::output::{
    self,
    action_cell,
    direction_word,
    file_name,
    protocol_word,
};

/// What:
/// `fn subject` summarizes what a rule applies to in a few words.
/// Why:
/// the listing has one column for a program,
/// service,
/// port or anything combination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subject(rule: Rule): string;
/// ```
fn subject(rule: &Rule) -> String {
    // `.as_deref().map(file_name)` treats the optional program as a borrowed path and shortens it to its file name.
    let file = rule.program.as_deref().map(file_name);
    // `match rule.direction` chooses local ports for incoming rules and remote ports for outgoing rules.
    let ports = match rule.direction {
        Direction::In => &rule.detail.local_ports,
        Direction::Out => &rule.detail.remote_ports,
    };
    // What: `(!ports.is_empty() && ports != "*").then(|| return format!(...))` builds an optional port description: `Some` when a concrete port list exists and `None` otherwise.
    // Why: a wildcard or empty port list adds no useful text to the subject column.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numbered = ports && ports !== '*' ? `${protocolWord(rule.detail.protocol)} ${ports}` : null;
    // ```
    let numbered = (!ports.is_empty() && ports != "*")
        .then(|| return format!("{} {ports}", protocol_word(rule.detail.protocol)));
    // `match (file, &rule.service, numbered)` chooses the first applicable description from service, program plus ports, program, ports or anything.
    return match (file, &rule.service, numbered) {
        (_, Some(service), _) => format!("service {service}"),
        (Some(name), None, Some(ports_text)) => format!("{name}, {ports_text}"),
        (Some(name), None, None) => name.to_string(),
        (None, None, Some(ports_text)) => ports_text,
        (None, None, None) => "anything".to_string(),
    };
}

/// What:
/// `struct RuleView<'a>` is a rule as `--json` shows it,
/// borrowing the stored rule.
/// Why:
/// the JSON view adds an id and readable name without cloning every rule field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RuleView { id: string; displayName: string; rule: Rule }
/// ```
#[derive(serde::Serialize)]
pub struct RuleView<'a> {
    /// What:
    /// `id: String` is the id commands accept;
    /// its sibling `&str` would borrow.
    /// Why:
    /// the id is produced by a helper as an owned string for serialization.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id: string;
    /// ```
    pub id: String,
    /// What:
    /// `display_name: String` is the name with Windows' references resolved.
    /// Why:
    /// scripts and people should read the same resolved name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// displayName: string;
    /// ```
    pub display_name: String,
    /// What:
    /// `rule: &'a Rule` is every stored property borrowed from the listed rule;
    /// its sibling `Rule` would clone it.
    /// Why:
    /// the listing already owns the rule for its whole lifetime.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rule: Rule;
    /// ```
    #[serde(flatten)]
    pub rule: &'a Rule,
}

/// What:
/// `fn rule_json` builds the JSON view of a rule with its id and readable name.
/// Why:
/// listing and show need one consistent JSON representation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleJson(rule: Rule): RuleView { return { id: shortId(rule), displayName: readableName(rule.name), rule }; }
/// ```
pub fn rule_json(rule: &Rule) -> RuleView<'_> {
    // `RuleView { id: short_id(rule), display_name: ..., rule }` borrows the rule into the view and computes the two strings.
    return RuleView {
        id: short_id(rule),
        display_name: readable_name(&rule.name),
        rule,
    };
}

/// What:
/// `fn folder_of` returns the folder rule that made this Windows rule,
/// if one did.
/// Why:
/// the listing groups folder-made rules under their folder row instead of separate rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderOf(rule: Rule): string | null;
/// ```
pub fn folder_of(rule: &Rule) -> Option<String> {
    // `let Classification::Managed(identity) = classify(rule) else { return None; };` extracts managed identity or returns no folder for unmanaged rules.
    let Classification::Managed(identity) = classify(rule) else {
        return None;
    };
    // `match identity.meta.origin` returns the watch id for watch-origin rules and `None` for manual rules.
    return match identity.meta.origin {
        wfwc_core::model::Origin::Watch {
            w,
        } => Some(w),
        wfwc_core::model::Origin::Manual => None,
    };
}

/// What:
/// `fn folder_wanted` reports whether a folder rule belongs in the listing under its filters.
/// Why:
/// `rules` has the same search,
/// direction and enabled filters for folder and Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderWanted(folder: Watch, args: RulesArgs): boolean;
/// ```
fn folder_wanted(
    folder: &Watch,
    args: &RulesArgs,
) -> bool {
    // `.as_deref().map(str::to_lowercase)` turns the optional search text into an optional lowercase owned string.
    let needle = args.search.as_deref().map(str::to_lowercase);
    // The chained conditions require matching direction, enabled state and search text; `is_none_or` accepts a missing needle and tests both root and display text otherwise.
    return (!args.inbound || folder.directions.contains(&Direction::In))
        && (!args.outbound || folder.directions.contains(&Direction::Out))
        && (!args.off || !folder.enabled)
        && needle.is_none_or(|n| {
            return folder.root.to_lowercase().contains(&n)
                || folder.display().to_lowercase().contains(&n);
        });
}

/// What:
/// `fn folder_ways` formats which directions a folder rule covers as joined direction words.
/// Why:
/// the folder table has one compact `WAY` column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderWays(folder: Watch): string { return folder.directions.map(directionWord).join('+'); }
/// ```
pub fn folder_ways(folder: &Watch) -> String {
    // `.iter().map(|d| return direction_word(*d)).collect::<Vec<_>>().join("+")` borrows each direction, maps it to a borrowed word, collects and joins with plus.
    return folder
        .directions
        .iter()
        .map(|d| return direction_word(*d))
        .collect::<Vec<_>>()
        .join("+");
}

/// What:
/// `fn folder_table` prints the table of folder rules.
/// Why:
/// folder rules have their own columns for folder path,
/// name,
/// covered programs and enabled state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderTable(folders: Watch[], rules: Rule[]): void;
/// ```
fn folder_table(
    folders: &[&Watch],
    rules: &[Rule],
) {
    // `output::table(&[...])` creates the table with its seven headings.
    let mut table = output::table(&["ID", "", "WAY", "FOLDER", "NAME", "PROGRAMS", "ON"]);
    // `for folder in folders` borrows each folder reference.
    for folder in folders {
        // Two directions give each program two Windows rules.
        // `.iter().filter(|r| return folder_of(r).as_deref() == Some(folder.id.as_str())).count()` counts rules made by this folder.
        let made = rules
            .iter()
            .filter(|r| return folder_of(r).as_deref() == Some(folder.id.as_str()))
            .count();
        // `table.add_row(vec![...])` builds a row; `made / folder.directions.len().max(1)` converts rule count to program count and the enabled branch colours `no`.
        table.add_row(vec![
            Cell::new(&folder.id),
            action_cell(folder.action),
            Cell::new(folder_ways(folder)),
            Cell::new(&folder.root),
            Cell::new(folder.label.as_deref().unwrap_or_default()),
            Cell::new(made / folder.directions.len().max(1)),
            if folder.enabled {
                Cell::new("yes")
            } else {
                Cell::new("no").fg(Color::Yellow)
            },
        ]);
    }
    outln!("{table}");
}

/// What:
/// `fn shown_name` returns the name worth showing,
/// stripping wfwc's synthetic id and direction when present.
/// Why:
/// wfwc's own names carry an id and direction the other columns already give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shownName(rule: Rule): string;
/// ```
fn shown_name(rule: &Rule) -> String {
    // `readable_name(&rule.name)` resolves the stored name; the grouped check returns ungrouped names unchanged.
    let full = readable_name(&rule.name);
    if !rule.is_wfwc_grouped() {
        return full;
    }
    // `.split(' ').collect()` borrows whitespace-separated words into a vector for slice-pattern matching.
    let words: Vec<&str> = full.split(' ').collect();
    // What: `match words.as_slice()` matches the pieces; `["wfwc", _id, label @ .., _way] if !label.is_empty()` keeps the middle label words and joins them.
    // Why: the id and direction columns already show the pieces the pattern drops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const m = full.match(/^wfwc \S+ (.+) \S+$/); return m && m[1].length ? m[1] : full;
    // ```
    return match words.as_slice() {
        ["wfwc", _id, label @ .., _way] if !label.is_empty() => label.join(" "),
        _ => full,
    };
}

/// What:
/// `struct Listing<'a>` is the `--json` form of the rules listing.
/// Why:
/// scripts receive folder rules and other rules in two named arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Listing { folders: Watch[]; rules: RuleView[] }
/// ```
#[derive(serde::Serialize)]
struct Listing<'a> {
    /// What:
    /// `folders: Vec<&'a Watch>` is the borrowed folder rules;
    /// its sibling `Vec<Watch>` would clone them.
    /// Why:
    /// the loaded config already owns the watches for this command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// folders: Watch[];
    /// ```
    folders: Vec<&'a Watch>,
    /// What:
    /// `rules: Vec<RuleView<'a>>` is the other rules as JSON views.
    /// Why:
    /// the listing prints both kinds under separate keys.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rules: RuleView[];
    /// ```
    rules: Vec<RuleView<'a>>,
}

/// What:
/// `fn wanted` reports whether the listing includes a Windows rule under its filters.
/// Why:
/// the plain listing hides Windows' own rules and applies the same flags as the folder filter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wanted(rule: Rule, args: RulesArgs): boolean;
/// ```
fn wanted(
    rule: &Rule,
    args: &RulesArgs,
) -> bool {
    // A search looks everywhere; the plain listing leaves out the hundreds Windows ships.
    // `args.all || args.search.is_some() || !rule.is_windows_builtin() && !rule.grouping.starts_with("@{")` keeps built-in and resource-group rules unless all or search was given.
    let builtin_ok = args.all
        || args.search.is_some()
        || !rule.is_windows_builtin() && !rule.grouping.starts_with("@{");
    // The chained filters require matching mine, direction, enabled and search text; `is_none_or` tests mentions or readable name when a needle is present.
    return builtin_ok
        && (!args.mine || rule.is_wfwc_grouped())
        && (!args.inbound || rule.direction == Direction::In)
        && (!args.outbound || rule.direction == Direction::Out)
        && (!args.off || !rule.enabled)
        && args.search.as_deref().is_none_or(|needle| {
            return mentions(rule, needle)
                || readable_name(&rule.name)
                    .to_lowercase()
                    .contains(&needle.to_lowercase());
        });
}

/// What:
/// `fn list` prints the folder rules and Windows rules that match the options.
/// Why:
/// it is the handler for `wfwc rules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function list(firewall: FirewallBackend, args: RulesArgs, json: boolean): void;
/// ```
pub fn list(
    firewall: &dyn FirewallBackend,
    args: &RulesArgs,
    json: bool,
) -> Result<()> {
    // `firewall.list_rules()?` gets every Windows rule; `config_store::load()?` gets the folder-rule list.
    let every = firewall.list_rules()?;
    let config = wfwc_core::config_store::load()?;
    // `.watches.iter().filter(|f| return folder_wanted(f, args)).collect()` borrows the folder rules that pass the filters.
    let folders: Vec<&Watch> = config
        .watches
        .iter()
        .filter(|f| return folder_wanted(f, args))
        .collect();
    // Windows rules made by a folder rule are part of that folder's row, not rows of their own.
    // `.iter().filter(|r| return folder_of(r).is_none()).cloned().collect()` keeps ungrouped rules as owned copies.
    let all: Vec<Rule> = every
        .iter()
        .filter(|r| return folder_of(r).is_none())
        .cloned()
        .collect();
    let total = all.len();
    // What: `.into_iter().filter(|r| return wanted(r, args)).map(|r| return (shown_name(&r), r)).collect()` consumes the ungrouped rules, keeps matching ones and pairs each shown name with its rule.
    // Why: sorting needs the displayed name alongside the rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rules = all.filter(r => wanted(r, args)).map(r => [shownName(r), r]);
    // ```
    let mut rules: Vec<(String, Rule)> = all
        .into_iter()
        .filter(|r| return wanted(r, args))
        .map(|r| return (shown_name(&r), r))
        .collect();
    // `.sort_by(|a, b| return a.0.to_lowercase().cmp(&b.0.to_lowercase()))` sorts the pairs by case-insensitive displayed name.
    rules.sort_by(|a, b| return a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    if json {
        // `.iter().map(|(_, r)| return rule_json(r)).collect()` drops the names and converts each borrowed rule into a view.
        let view: Vec<_> = rules.iter().map(|(_, r)| return rule_json(r)).collect();
        return output::json(&Listing {
            folders,
            rules: view,
        });
    }
    if !folders.is_empty() {
        // `folder_table(&folders, &every)` borrows both lists; `outln!()` prints a blank separator line.
        folder_table(&folders, &every);
        outln!();
    }
    if rules.is_empty() {
        if folders.is_empty() {
            outln!("no rules match");
        }
    } else {
        // `output::table(&[...])` creates the rules table; each row uses the shared action and direction cells and colours disabled `no`.
        let mut table = output::table(&["ID", "", "WAY", "APPLIES TO", "NAME", "ON"]);
        // `for (name, rule) in &rules` borrows each pair; `subject(rule)` summarizes what the rule covers.
        for (name, rule) in &rules {
            table.add_row(vec![
                Cell::new(short_id(rule)),
                action_cell(rule.action),
                Cell::new(direction_word(rule.direction)),
                Cell::new(subject(rule)),
                Cell::new(name),
                if rule.enabled {
                    Cell::new("yes")
                } else {
                    Cell::new("no").fg(Color::Yellow)
                },
            ]);
        }
        outln!("{table}");
    }
    // `total - rules.len()` is the number of ungrouped rules hidden by filters; the summary line prints folder and rule counts.
    let hidden = total - rules.len();
    outln!(
        "{} folder rules, {} of {total} other rules",
        folders.len(),
        rules.len()
    );
    if hidden > 0 && !args.all && args.search.is_none() {
        output::hint(
            "Windows' own rules are hidden; --all shows them, or search with: wfwc rules <text>",
        );
    }
    return Ok(());
}

/// What:
/// `fn select` returns the rules a query names,
/// or an error saying how to find one.
/// Why:
/// show,
/// enable,
/// disable,
/// remove and edit all select rules through the same lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function select(all: Rule[], query: string): Rule[];
/// ```
pub fn select(
    all: &[Rule],
    query: &str,
) -> Result<Vec<Rule>> {
    // `find(all, query).into_iter().cloned().collect()` borrows matches from the lookup and clones them into a vector.
    let found: Vec<Rule> = find(all, query).into_iter().cloned().collect();
    if found.is_empty() {
        return Err(WfwcError::Invalid(format!(
            "no rule has the id, name or program {query:?}\nhint: search with `wfwc rules <text>`"
        )));
    }
    return Ok(found);
}
