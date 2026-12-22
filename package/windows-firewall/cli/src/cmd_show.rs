//! `wfwc show`.

use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::config::Watch;
use wfwc_core::identity::{
    Classification,
    classify,
};
use wfwc_core::model::Rule;
use wfwc_core::rule_lookup::short_id;
use wfwc_core::system_text::readable_name;

use crate::cmd_rules::{
    folder_of,
    folder_ways,
    rule_json,
    select,
};
use crate::output::{
    self,
    TITLE,
    direction_word,
    paint,
    protocol_word,
};

/// The `--json` form of one folder rule.
#[derive(serde::Serialize)]
struct FolderView<'a> {
    /// Its settings.
    folder: &'a Watch,
    /// Programs it covers.
    programs: Vec<&'a str>,
}

/// Print every property of the matching rules.
pub fn show(
    firewall: &dyn FirewallBackend,
    query: &str,
    json: bool,
) -> Result<()> {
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
fn show_folder(
    folder: &Watch,
    rules: &[Rule],
    json: bool,
) -> Result<()> {
    let mut programs: Vec<&str> = rules
        .iter()
        .filter(|r| return folder_of(r).as_deref() == Some(folder.id.as_str()))
        .filter_map(|r| return r.program.as_deref())
        .collect();
    programs.sort_unstable();
    programs.dedup();
    if json {
        return output::json(&FolderView {
            folder,
            programs,
        });
    }
    outln!("{}", paint(TITLE, folder.display()));
    let action = if folder.action == wfwc_core::model::Action::Allow {
        "allow"
    } else {
        "block"
    };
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

/// One rule's properties,
/// leaving out those it does not restrict.
fn print_rule(rule: &Rule) {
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
    outln!("{}", paint(TITLE, &readable_name(&rule.name)));
    let detail = &rule.detail;
    let action = match rule.action {
        wfwc_core::model::Action::Allow => "allow",
        wfwc_core::model::Action::Block => "block",
    };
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
    for (label, value) in fields {
        if !value.is_empty() && value != "*" && value != "All" {
            outln!("  {label:<16}{value}");
        }
    }
}
