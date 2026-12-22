//! Asking before risky changes,
//! and making changes that `undo` can take back.

use std::io::{
    IsTerminal,
    Write,
};

use wfwc_core::Result;
use wfwc_core::backend::{
    FirewallBackend,
    NewRule,
};
use wfwc_core::config::Watch;
use wfwc_core::journal::{
    self,
    Change,
};
use wfwc_core::model::Rule;

/// Ask a yes or no question.
/// Without a terminal the answer is no.
pub fn ask(question: &str) -> Result<bool> {
    if !std::io::stdin().is_terminal() {
        outln!("{question} Not asking without a terminal; pass --yes to go ahead.");
        return Ok(false);
    }
    let mut out = anstream::stdout();
    write!(out, "{question} [y/N] ")?;
    out.flush()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    return Ok(matches!(line.trim().to_lowercase().as_str(), "y" | "yes"));
}

/// Ask for confirmation when any of the rules ships with Windows.
pub fn allow_builtin_change(
    rules: &[Rule],
    yes: bool,
) -> Result<bool> {
    let builtin = rules
        .iter()
        .filter(|r| return r.is_windows_builtin())
        .count();
    if builtin == 0 || yes {
        return Ok(true);
    }
    return ask(&format!(
        "{builtin} of these rules ship with Windows; changing them can stop networking features. Continue?"
    ));
}

/// Delete `removed`,
/// create `added`,
/// and record both so `undo` can reverse it.
pub fn change(
    firewall: &dyn FirewallBackend,
    what: String,
    removed: Vec<Rule>,
    added: Vec<NewRule>,
) -> Result<Vec<Rule>> {
    for rule in &removed {
        firewall.delete_rule(rule)?;
    }
    for rule in &added {
        firewall.add_rule(rule)?;
    }
    // Read back what Windows stored, which can differ in spelling from what was asked.
    let names: Vec<&str> = added.iter().map(|r| return r.name.as_str()).collect();
    let stored: Vec<Rule> = firewall
        .list_rules()?
        .into_iter()
        .filter(|r| return names.contains(&r.name.as_str()))
        .collect();
    record(what, removed, stored.clone())?;
    return Ok(stored);
}

/// Record a change to rules so `undo` can reverse it.
pub fn record(
    what: String,
    removed: Vec<Rule>,
    added: Vec<Rule>,
) -> Result<()> {
    return append(what, removed, added, None);
}

/// Record a change to folder rules,
/// keeping the list as it was.
pub fn record_folders(
    what: String,
    before: Vec<Watch>,
) -> Result<()> {
    return append(what, Vec::new(), Vec::new(), Some(before));
}

/// Add one entry to the change record.
fn append(
    what: String,
    removed: Vec<Rule>,
    added: Vec<Rule>,
    folders: Option<Vec<Watch>>,
) -> Result<()> {
    wfwc_core::config_store::ensure_data_dir()?;
    return journal::record(
        &journal::path(),
        &Change {
            at: jiff::Timestamp::now().to_string(),
            what,
            removed,
            added,
            folders,
        },
    );
}
