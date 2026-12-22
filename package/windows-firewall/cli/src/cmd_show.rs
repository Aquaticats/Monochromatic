//! What:
//! `wfwc show` prints every property of the matching rule or folder rule.
//! Why:
//! a person inspecting one rule should see all stored fields in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function show(firewall: FirewallBackend, query: string, json: boolean): void;
//! ```

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// listing rules and loading configuration can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `FirewallBackend`,
/// the trait shared by the real and fake firewall implementations.
/// Why:
/// `show` lists rules through the trait without depending on COM.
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
/// `show` prints a matching folder rule and its covered programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Watch } from './config';
/// ```
use wfwc_core::config::Watch;
/// What:
/// imports `Classification` and `classify`,
/// the identity classifier and its result enum.
/// Why:
/// `print_rule` labels whether a rule is managed by wfwc,
/// built in or made by another program.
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
/// imports `Rule`,
/// one Windows firewall rule record.
/// Why:
/// show prints and filters stored rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Rule } from './model';
/// ```
use wfwc_core::model::Rule;
/// What:
/// imports `short_id`,
/// the helper that extracts a rule's short id.
/// Why:
/// the printed id field uses the same short form commands accept.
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
/// the title line should show display text rather than raw resource syntax.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readableName } from './system_text';
/// ```
use wfwc_core::system_text::readable_name;

/// What:
/// imports `folder_of`,
/// `folder_ways`,
/// `rule_json` and `select` from the rules module.
/// Why:
/// show reuses folder detection,
/// direction words,
/// JSON conversion and query selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderOf, folderWays, ruleJson, select } from './cmd_rules';
/// ```
use crate::cmd_rules::{
    folder_of,
    folder_ways,
    rule_json,
    select,
};
/// What:
/// imports the output helpers `self`,
/// `TITLE`,
/// `direction_word`,
/// `paint` and `protocol_word`.
/// Why:
/// printed lines use the shared title style,
/// direction and protocol words,
/// and JSON printer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, TITLE, directionWord, paint, protocolWord } from './output';
/// ```
use crate::output::{
    self,
    TITLE,
    direction_word,
    paint,
    protocol_word,
};

/// What:
/// `struct FolderView<'a>` is the `--json` form of one folder rule,
/// borrowing its folder record and program list.
/// Why:
/// folder rules print differently from Windows rules,
/// so they need their own JSON record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface FolderView { folder: Watch; programs: string[] }
/// ```
#[derive(serde::Serialize)]
struct FolderView<'a> {
    /// What:
    /// `folder: &'a Watch` is a borrowed folder-rule record;
    /// its sibling `Watch` would own a copy.
    /// Why:
    /// the configuration already owns the watch for the whole command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// folder: Watch;
    /// ```
    folder: &'a Watch,
    /// What:
    /// `programs: Vec<&'a str>` is a growable list of borrowed program strings;
    /// its siblings are `&[&str]` and `[&str; N]`.
    /// Why:
    /// the number of matched programs varies at runtime and they are borrowed from the listed rules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// programs: string[];
    /// ```
    programs: Vec<&'a str>,
}

/// What:
/// `fn show` prints every property of the rule or folder rule that `query` names.
/// Why:
/// it is the detailed view behind the compact `rules` listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function show(firewall: FirewallBackend, query: string, json: boolean): void;
/// ```
pub fn show(
    firewall: &dyn FirewallBackend,
    query: &str,
    json: bool,
) -> Result<()> {
    // `firewall.list_rules()?` returns every stored rule as an owned vector; `config_store::load()?` loads folder rules.
    let all = firewall.list_rules()?;
    let config = wfwc_core::config_store::load()?;
    // `if let Some(folder) = config.find(query)` borrows the matching folder; `&all` borrows the rule list for its program lookup.
    if let Some(folder) = config.find(query) {
        return show_folder(folder, &all, json);
    }
    // `select(&all, query)?` borrows the rule list and returns matching rules or a helpful error.
    let found = select(&all, query)?;
    if json {
        // `.iter().map(rule_json).collect()` borrows each rule and converts it into the JSON view type.
        let view: Vec<_> = found.iter().map(rule_json).collect();
        return output::json(&view);
    }
    // `for rule in &found` borrows each matched rule for one printed block.
    for rule in &found {
        print_rule(rule);
    }
    return Ok(());
}

/// What:
/// `fn show_folder` prints a folder rule's settings and the programs it covers.
/// Why:
/// folder rules summarise many Windows rules and deserve their own layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showFolder(folder: Watch, rules: Rule[], json: boolean): void;
/// ```
fn show_folder(
    folder: &Watch,
    rules: &[Rule],
    json: bool,
) -> Result<()> {
    // What: `.filter(...).filter_map(...).collect()` keeps rules made by this folder and extracts each optional program as `&str`.
    // Why: the folder's covered programs are exactly the rules whose origin names its id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = rules.filter(r => folderOf(r) === folder.id).map(r => r.program).filter(Boolean);
    // ```
    let mut programs: Vec<&str> = rules
        .iter()
        .filter(|r| return folder_of(r).as_deref() == Some(folder.id.as_str()))
        .filter_map(|r| return r.program.as_deref())
        .collect();
    // `.sort_unstable()` orders the borrowed names in place and `.dedup()` removes adjacent duplicates.
    programs.sort_unstable();
    programs.dedup();
    if json {
        // `&FolderView { folder, programs }` borrows a view and moves the local vector into it only if not used later; this is the return path.
        return output::json(&FolderView {
            folder,
            programs,
        });
    }
    // `folder.display()` returns the readable label; `paint(TITLE, ...)` wraps it in bold for the heading.
    outln!("{}", paint(TITLE, folder.display()));
    // `if folder.action == ...` chooses the action word for the `does` field.
    let action = if folder.action == wfwc_core::model::Action::Allow {
        "allow"
    } else {
        "block"
    };
    // `let fields = [...]` builds an array of label-and-value pairs; the strings are owned because some are formatted.
    let fields = [
        ("id", folder.id.clone()),
        ("folder", folder.root.clone()),
        ("does", format!("{action} {}", folder_ways(folder))),
        (
            "switched on",
            if folder.enabled { "yes" } else { "no" }.to_string(),
        ),
        ("networks", folder.profiles.label()),
        (
            "subfolders",
            if folder.recursive { "yes" } else { "no" }.to_string(),
        ),
        ("skips", folder.exclude.join(", ")),
        ("file types", folder.ext.join(", ")),
    ];
    // `for (label, value) in fields` consumes the array; the `{label:<16}{value}` format pads labels to 16 columns.
    for (label, value) in fields {
        if !value.is_empty() {
            outln!("  {label:<16}{value}");
        }
    }
    outln!("  programs ({})", programs.len());
    // `for program in programs` moves each borrowed program string into the loop for printing.
    for program in programs {
        outln!("    {program}");
    }
    return Ok(());
}

/// What:
/// `fn print_rule` prints one rule's properties and leaves out those it does not restrict.
/// Why:
/// a Windows rule carries many optional fields and empty defaults would only add noise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printRule(rule: Rule): void;
/// ```
fn print_rule(rule: &Rule) {
    // `match classify(rule)` inspects how the rule is recognized; `Classification::Managed(identity)` unwraps the managed metadata and `_ if ...` handles other cases.
    let owner = match classify(rule) {
        Classification::Managed(identity) => match identity.meta.origin {
            wfwc_core::model::Origin::Manual => "you, through wfwc".to_string(),
            wfwc_core::model::Origin::Watch {
                w,
            } => format!("folder rule {w}"),
        },
        _ if rule.is_windows_builtin() => "Windows".to_string(),
        _ => "another program".to_string(),
    };
    // `&readable_name(&rule.name)` borrows the formatted name and paints the title line.
    outln!("{}", paint(TITLE, &readable_name(&rule.name)));
    // `let detail = &rule.detail;` borrows the rule's detail record so the fields below can copy pieces.
    let detail = &rule.detail;
    let action = match rule.action {
        wfwc_core::model::Action::Allow => "allow",
        wfwc_core::model::Action::Block => "block",
    };
    // `let fields: Vec<(&str, String)> = vec![...]` builds a growable list of borrowed labels and owned values for filtering below.
    let fields: Vec<(&str, String)> = vec![
        ("id", short_id(rule)),
        (
            "does",
            format!("{action} {}", direction_word(rule.direction)),
        ),
        (
            "switched on",
            if rule.enabled { "yes" } else { "no" }.to_string(),
        ),
        ("networks", rule.profiles.label()),
        ("program", rule.program.clone().unwrap_or_default()),
        ("service", rule.service.clone().unwrap_or_default()),
        ("protocol", protocol_word(detail.protocol)),
        ("ports here", detail.local_ports.clone()),
        ("ports there", detail.remote_ports.clone()),
        ("addresses here", detail.local_addresses.clone()),
        ("addresses there", detail.remote_addresses.clone()),
        ("adapters", detail.interfaces.join(", ")),
        ("adapter kinds", detail.interface_types.clone()),
        ("store app", detail.package_id.clone()),
        ("group", readable_name(&rule.grouping)),
        ("created by", owner),
    ];
    // `for (label, value) in fields` moves each pair; the filter hides empty values and the default wildcard spellings.
    for (label, value) in fields {
        if !value.is_empty() && value != "*" && value != "All" {
            outln!("  {label:<16}{value}");
        }
    }
}
