//! A record of the changes a person made,
//! so each one can be taken back.
//!
//! One JSON object per line in `changes.jsonl` beside the watch list,
//! which only administrators can write.

use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

use serde::{
    Deserialize,
    Serialize,
};

use crate::backend::{
    FirewallBackend,
    NewRule,
};
use crate::config::Watch;
use crate::error::{
    Result,
    WfwcError,
};
use crate::model::Rule;

/// What one command did to the firewall's rules.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    /// When it happened,
    /// as an ISO 8601 time.
    pub at: String,
    /// The command in the person's words,
    /// such as `disable Game`.
    pub what: String,
    /// Rules that existed before and were removed or altered.
    pub removed: Vec<Rule>,
    /// Rules that exist after and did not before.
    pub added: Vec<Rule>,
    /// The folder rules as they were,
    /// when the command changed them.
    #[serde(default)]
    pub folders: Option<Vec<Watch>>,
}

/// Where the change record is kept.
pub fn path() -> PathBuf {
    return crate::config_store::data_dir().join("changes.jsonl");
}

/// Every recorded change,
/// oldest first.
/// A missing file means nothing was recorded.
pub fn read(file: &Path) -> Result<Vec<Change>> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut changes = Vec::new();
    for line in text.lines().filter(|line| return !line.trim().is_empty()) {
        changes.push(serde_json::from_str(line)?);
    }
    return Ok(changes);
}

/// Add one change to the end of the record.
pub fn record(
    file: &Path,
    change: &Change,
) -> Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?;
    writeln!(out, "{}", serde_json::to_string(change)?)?;
    return Ok(());
}

/// Take back the newest change and drop it from the record.
///
/// Only rules are restored here;
/// the caller puts back `folders` and looks through them again.
pub fn undo_last(
    firewall: &dyn FirewallBackend,
    file: &Path,
) -> Result<Change> {
    let mut changes = read(file)?;
    let Some(change) = changes.pop() else {
        return Err(WfwcError::Invalid("there is nothing to undo".to_string()));
    };
    let current = firewall.list_rules()?;
    for rule in &change.added {
        // A rule changed again since then is left alone: undoing it would discard the later edit.
        if let Some(found) = current.iter().find(|c| return *c == rule) {
            firewall.delete_rule(found)?;
        }
    }
    for rule in &change.removed {
        firewall.add_rule(&NewRule::from(rule))?;
    }
    let mut text = String::new();
    for kept in &changes {
        text.push_str(&serde_json::to_string(kept)?);
        text.push('\n');
    }
    std::fs::write(file, text)?;
    return Ok(change);
}

#[cfg(test)]
#[path = "journal_tests.rs"]
mod tests;
