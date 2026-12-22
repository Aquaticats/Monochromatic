//! `wfwc rules` and `wfwc show`.

use comfy_table::{Cell, Color};
use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::config::Watch;
use wfwc_core::error::WfwcError;
use wfwc_core::identity::{Classification, classify};
use wfwc_core::model::{Direction, Rule};
use wfwc_core::rule_lookup::{find, mentions, short_id};
use wfwc_core::system_text::readable_name;

use crate::args::RulesArgs;
use crate::output::{self, TITLE, action_cell, direction_word, file_name, paint, protocol_word};

/// What a rule applies to, in a few words.
fn subject(rule: &Rule) -> String {
    let program = rule.program.as_deref().map(file_name);
    let ports = match rule.direction {
        Direction::In => &rule.detail.local_ports,
        Direction::Out => &rule.detail.remote_ports,
    };
    let port = (!ports.is_empty() && ports != "*").then(|| return format!("{} {ports}", protocol_word(rule.detail.protocol)));
    return match (program, &rule.service, port) {
        (_, Some(service), _) => format!("service {service}"),
        (Some(program), None, Some(port)) => format!("{program}, {port}"),
        (Some(program), None, None) => program.to_string(),
        (None, None, Some(port)) => port,
        (None, None, None) => "anything".to_string(),
    };
}

/// The rule as JSON, with its id and readable name.
pub fn rule_json(rule: &Rule) -> serde_json::Value {
    let mut value = serde_json::to_value(rule).unwrap_or_default();
    if let Some(object) = value.as_object_mut() {
        object.insert("id".to_string(), short_id(rule).into());
        object.insert("display_name".to_string(), readable_name(&rule.name).into());
    }
    return value;
}

/// The folder rule that made this Windows rule, if one did.
pub fn folder_of(rule: &Rule) -> Option<String> {
    let Classification::Managed(identity) = classify(rule) else {
        return None;
    };
    return match identity.meta.origin {
        wfwc_core::model::Origin::Watch { w } => Some(w),
        wfwc_core::model::Origin::Manual => None,
    };
}

/// Whether a folder rule belongs in the listing.
fn folder_wanted(folder: &Watch, args: &RulesArgs) -> bool {
    let needle = args.search.as_deref().map(str::to_lowercase);
    return (!args.inbound || folder.directions.contains(&Direction::In))
        && (!args.outbound || folder.directions.contains(&Direction::Out))
        && (!args.off || !folder.enabled)
        && needle.is_none_or(|n| {
            return folder.root.to_lowercase().contains(&n) || folder.display().to_lowercase().contains(&n);
        });
}

/// Which directions a folder rule covers.
fn folder_ways(folder: &Watch) -> String {
    return folder.directions.iter().map(|d| return direction_word(*d)).collect::<Vec<_>>().join("+");
}

/// The table of folder rules.
fn folder_table(folders: &[&Watch], rules: &[Rule]) {
    let mut table = output::table(&["ID", "", "WAY", "FOLDER", "NAME", "PROGRAMS", "ON"]);
    for folder in folders {
        // Two directions give each program two Windows rules.
        let made = rules.iter().filter(|r| return folder_of(r).as_deref() == Some(folder.id.as_str())).count();
        table.add_row(vec![
            Cell::new(&folder.id),
            action_cell(folder.action),
            Cell::new(folder_ways(folder)),
            Cell::new(&folder.root),
            Cell::new(folder.label.as_deref().unwrap_or_default()),
            Cell::new(made / folder.directions.len().max(1)),
            if folder.enabled { Cell::new("yes") } else { Cell::new("no").fg(Color::Yellow) },
        ]);
    }
    outln!("{table}");
}

/// The name worth showing: wfwc's own names carry an id and a direction the other columns already give.
fn shown_name(rule: &Rule) -> String {
    let full = readable_name(&rule.name);
    if !rule.is_wfwc_grouped() {
        return full;
    }
    let words: Vec<&str> = full.split(' ').collect();
    return match words.as_slice() {
        ["wfwc", _id, label @ .., _way] if !label.is_empty() => label.join(" "),
        _ => full,
    };
}

/// Whether the listing includes this rule.
fn wanted(rule: &Rule, args: &RulesArgs) -> bool {
    // A search looks everywhere; the plain listing leaves out the hundreds Windows ships.
    let builtin_ok = args.all || args.search.is_some() || !rule.is_windows_builtin() && !rule.grouping.starts_with("@{");
    return builtin_ok
        && (!args.mine || rule.is_wfwc_grouped())
        && (!args.inbound || rule.direction == Direction::In)
        && (!args.outbound || rule.direction == Direction::Out)
        && (!args.off || !rule.enabled)
        && args.search.as_deref().is_none_or(|needle| {
            return mentions(rule, needle) || readable_name(&rule.name).to_lowercase().contains(&needle.to_lowercase());
        });
}

/// Print the rules that match the options.
pub fn list(firewall: &dyn FirewallBackend, args: &RulesArgs, json: bool) -> Result<()> {
    let every = firewall.list_rules()?;
    let config = wfwc_core::config_store::load()?;
    let folders: Vec<&Watch> = config.watches.iter().filter(|f| return folder_wanted(f, args)).collect();
    // Windows rules made by a folder rule are part of that folder's row, not rows of their own.
    let all: Vec<Rule> = every.iter().filter(|r| return folder_of(r).is_none()).cloned().collect();
    let total = all.len();
    let mut rules: Vec<(String, Rule)> = all
        .into_iter()
        .filter(|r| return wanted(r, args))
        .map(|r| return (shown_name(&r), r))
        .collect();
    rules.sort_by(|a, b| return a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    if json {
        let view: Vec<_> = rules.iter().map(|(_, r)| return rule_json(r)).collect();
        return output::json(&serde_json::json!({"folders": folders, "rules": view}));
    }
    if !folders.is_empty() {
        folder_table(&folders, &every);
        outln!();
    }
    if rules.is_empty() {
        if folders.is_empty() {
            outln!("no rules match");
        }
    } else {
        let mut table = output::table(&["ID", "", "WAY", "APPLIES TO", "NAME", "ON"]);
        for (name, rule) in &rules {
            table.add_row(vec![
                Cell::new(short_id(rule)),
                action_cell(rule.action),
                Cell::new(direction_word(rule.direction)),
                Cell::new(subject(rule)),
                Cell::new(name),
                if rule.enabled { Cell::new("yes") } else { Cell::new("no").fg(Color::Yellow) },
            ]);
        }
        outln!("{table}");
    }
    let hidden = total - rules.len();
    outln!("{} folder rules, {} of {total} other rules", folders.len(), rules.len());
    if hidden > 0 && !args.all && args.search.is_none() {
        output::hint("Windows' own rules are hidden; --all shows them, or search with: wfwc rules <text>");
    }
    return Ok(());
}

/// The rules a query names, or an error saying how to find one.
pub fn select(all: &[Rule], query: &str) -> Result<Vec<Rule>> {
    let found: Vec<Rule> = find(all, query).into_iter().cloned().collect();
    if found.is_empty() {
        return Err(WfwcError::Invalid(format!(
            "no rule has the id, name or program {query:?}\nhint: search with `wfwc rules <text>`"
        )));
    }
    return Ok(found);
}

/// Print every property of the matching rules.
pub fn show(firewall: &dyn FirewallBackend, query: &str, json: bool) -> Result<()> {
    let all = firewall.list_rules()?;
    let config = wfwc_core::config_store::load()?;
    if let Some(folder) = config.find(query) {
        return show_folder(folder, &all, json);
    }
    let found = select(&all, query)?;
    if json {
        let view: Vec<_> = found.iter().map(rule_json).collect();
        return output::json(&view);
    }
    for rule in &found {
        print_rule(rule);
    }
    return Ok(());
}

/// A folder rule's settings and the programs it covers.
fn show_folder(folder: &Watch, rules: &[Rule], json: bool) -> Result<()> {
    let mut programs: Vec<&str> = rules
        .iter()
        .filter(|r| return folder_of(r).as_deref() == Some(folder.id.as_str()))
        .filter_map(|r| return r.program.as_deref())
        .collect();
    programs.sort_unstable();
    programs.dedup();
    if json {
        return output::json(&serde_json::json!({"folder": folder, "programs": programs}));
    }
    outln!("{}", paint(TITLE, folder.display()));
    let action = if folder.action == wfwc_core::model::Action::Allow { "allow" } else { "block" };
    let fields = [
        ("id", folder.id.clone()),
        ("folder", folder.root.clone()),
        ("does", format!("{action} {}", folder_ways(folder))),
        ("switched on", if folder.enabled { "yes" } else { "no" }.to_string()),
        ("networks", folder.profiles.label()),
        ("subfolders", if folder.recursive { "yes" } else { "no" }.to_string()),
        ("skips", folder.exclude.join(", ")),
        ("file types", folder.ext.join(", ")),
    ];
    for (label, value) in fields {
        if !value.is_empty() {
            outln!("  {label:<16}{value}");
        }
    }
    outln!("  programs ({})", programs.len());
    for program in programs {
        outln!("    {program}");
    }
    return Ok(());
}

/// One rule's properties, leaving out those it does not restrict.
fn print_rule(rule: &Rule) {
    let owner = match classify(rule) {
        Classification::Managed(identity) => match identity.meta.origin {
            wfwc_core::model::Origin::Manual => "you, through wfwc".to_string(),
            wfwc_core::model::Origin::Watch { w } => format!("folder rule {w}"),
        },
        _ if rule.is_windows_builtin() => "Windows".to_string(),
        _ => "another program".to_string(),
    };
    outln!("{}", paint(TITLE, &readable_name(&rule.name)));
    let detail = &rule.detail;
    let action = match rule.action {
        wfwc_core::model::Action::Allow => "allow",
        wfwc_core::model::Action::Block => "block",
    };
    let fields: Vec<(&str, String)> = vec![
        ("id", short_id(rule)),
        ("does", format!("{action} {}", direction_word(rule.direction))),
        ("switched on", if rule.enabled { "yes" } else { "no" }.to_string()),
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
    for (label, value) in fields {
        if !value.is_empty() && value != "*" && value != "All" {
            outln!("  {label:<16}{value}");
        }
    }
}
