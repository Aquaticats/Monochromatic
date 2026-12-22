//! A record of the changes a person made,
//! so each one can be taken back.
//!
//! One JSON object per line in `changes.jsonl` beside the watch list,
//! which only administrators can write.

/// What:
///     `use std::io::Write;` imports `Write` from Rust's standard input/output traits and helpers.
/// Why:
///     This file needs `Write` for its job:
///     A record of the changes a person made,
///     so each one can be taken back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node streams and `node:fs` read/write helpers.
/// ```
use std::io::Write;
/// What:
///     `use std::path::{ Path, PathBuf, };` imports `Path`,
///     `PathBuf` from Rust's standard filesystem path module.
/// Why:
///     This file needs `Path`,
///     `PathBuf` for its job:
///     A record of the changes a person made,
///     so each one can be taken back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `use serde::{ Deserialize, Serialize, };` imports `Deserialize`,
///     `Serialize` from Serde's `Serialize` and `Deserialize` derive macros and traits for turning types into data formats such as JSON.
/// Why:
///     This file needs `Deserialize`,
///     `Serialize` for its job:
///     A record of the changes a person made,
///     so each one can be taken back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse` and `JSON.stringify` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `use crate::backend::{ FirewallBackend, NewRule, };` imports `FirewallBackend`,
///     `NewRule` from the sibling module `crate::backend` inside this crate.
/// Why:
///     This file needs `FirewallBackend`,
///     `NewRule` for its job:
///     A record of the changes a person made,
///     so each one can be taken back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallBackend, NewRule } from './backend';
/// ```
use crate::backend::{
    FirewallBackend,
    NewRule,
};
/// What:
///     `use crate::config::Watch;` imports `Watch` from the sibling module `crate::config::Watch` inside this crate.
/// Why:
///     This file needs `Watch` for its job:
///     A record of the changes a person made,
///     so each one can be taken back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Watch } from './config';
/// ```
use crate::config::Watch;
/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     A record of the changes a person made,
///     so each one can be taken back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};
/// What:
///     `use crate::model::Rule;` imports `Rule` from the sibling module `crate::model::Rule` inside this crate.
/// Why:
///     This file needs `Rule` for its job:
///     A record of the changes a person made,
///     so each one can be taken back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule } from './model';
/// ```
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

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `journal.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "journal_tests.rs"]
mod tests;
