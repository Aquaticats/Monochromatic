//! What:
//! Makes `chromapm list` read the folder's fetch record
//! and print a fetching or failed tool as its own state instead of drift.
//! Why:
//! `list` only tells;
//! the next `chromapm install` retries a failed download.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function rewriteListTextForFetches(scope: Scope, text: string): string
//! ```

/// Imports the record read,
/// path and state words.
use super::fetch_record::{
    FetchState,
    fetch_record_path,
    read_fetch_record,
    state_word,
};
/// Imports `load_agreeing` from `super::load`.
use super::load::load_agreeing;
/// Imports `lock_digest` from `super::lock`.
use super::lock::lock_digest;
/// Imports `Scope` from `super::scope`.
use super::scope::Scope;

/// What:
/// Rewrites each drift line of a tool in the folder's fetch record.
/// Why:
/// The status command's report has one line per tool,
/// and the fetch state replaces the drift line for a tool the record tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rewriteListTextForFetches(scope: Scope, text: string): string
/// ```
pub fn rewrite_list_text_for_fetches(
    scope: &Scope,
    text: String,
) -> String {
    let Ok((_plan, lock)) = load_agreeing(scope) else {
        return text;
    };
    let digest: String = lock_digest(&lock);
    let Some(record) = read_fetch_record(&fetch_record_path(scope, &digest)) else {
        return text;
    };
    let mut rewritten: String = String::new();
    for line in text.lines() {
        let mut replaced: bool = false;
        if let Some(rest) = line.strip_prefix("drift   ") {
            let mut words = rest.split_whitespace();
            if let Some(id) = words.next() {
                for tool in &record.tools {
                    if tool.id == id {
                        let cause: String = match (tool.state, tool.cause.as_deref()) {
                            (FetchState::Failed, Some(reason)) => format!(": {reason}"),
                            _ => String::new(),
                        };
                        rewritten.push_str(&format!(
                            "fetch   {}  locked={}  {}{}\n",
                            tool.id,
                            tool.version,
                            state_word(tool.state),
                            cause
                        ));
                        replaced = true;
                        break;
                    }
                }
            }
        }
        if !replaced {
            rewritten.push_str(line);
            rewritten.push('\n');
        }
    }
    return rewritten;
}
