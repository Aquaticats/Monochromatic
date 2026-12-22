//! What changed in the firewall and what the wfwc service reported,
//! without Event Viewer.

/// What:
///     `use crate::error::Result;` imports `Result` from the sibling module `crate::error::Result` inside this crate.
/// Why:
///     This file needs `Result` for its job:
///     What changed in the firewall and what the wfwc service reported,
///     without Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result } from './error';
/// ```
use crate::error::Result;
/// What:
///     `use crate::event_log::newest;` imports `newest` from the sibling module `crate::event_log::newest` inside this crate.
/// Why:
///     This file needs `newest` for its job:
///     What changed in the firewall and what the wfwc service reported,
///     without Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { newest } from './event_log';
/// ```
use crate::event_log::newest;
/// What:
///     `use crate::event_xml::WindowsEvent;` imports `WindowsEvent` from the sibling module `crate::event_xml::WindowsEvent` inside this crate.
/// Why:
///     This file needs `WindowsEvent` for its job:
///     What changed in the firewall and what the wfwc service reported,
///     without Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsEvent } from './event_xml';
/// ```
use crate::event_xml::WindowsEvent;
/// What:
///     `use crate::system_text::readable_name;` imports `readable_name` from the sibling module `crate::system_text::readable_name` inside this crate.
/// Why:
///     This file needs `readable_name` for its job:
///     What changed in the firewall and what the wfwc service reported,
///     without Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readable_name } from './system_text';
/// ```
use crate::system_text::readable_name;

/// The log Windows keeps of rule and setting changes.
const CHANNEL: &str = "Microsoft-Windows-Windows Firewall With Advanced Security/Firewall";

/// One entry of the change history.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Entry {
    /// When it happened.
    pub time: String,
    /// What happened,
    /// in words.
    pub what: String,
    /// The rule involved,
    /// when the entry is about one.
    pub rule: String,
    /// The program that made the change.
    pub by: String,
}

/// Words for an event number,
/// or nothing for events that record no change.
fn describe(id: u32) -> Option<&'static str> {
    match id {
        2004 | 2071 | 2097 => return Some("rule added"),
        2005 | 2073 | 2099 => return Some("rule changed"),
        2006 | 2033 | 2052 => return Some("rule deleted"),
        2059 => return Some("all rules deleted"),
        2002 | 2003 | 2082 | 2083 => return Some("setting changed"),
        _ => return None,
    }
}

/// Turn one raw event into a history entry.
fn read_event(event: &WindowsEvent) -> Option<Entry> {
    let what = describe(event.id)?;
    let value = |name: &str| return event.data.get(name).cloned().unwrap_or_default();
    return Some(Entry {
        time: event.time.clone(),
        what: what.to_string(),
        rule: readable_name(&value("RuleName")),
        by: value("ModifyingApplication"),
    });
}

/// Events read for each entry shown,
/// to make up for those folded away.
const EVENTS_PER_ENTRY: usize = 4;

/// Drop "rule changed" entries for a rule that was added in the same second.
fn without_creation_noise(entries: Vec<Entry>) -> Vec<Entry> {
    let second = |time: &str| return time.get(..19).unwrap_or(time).to_string();
    let added: std::collections::HashSet<(String, String)> = entries
        .iter()
        .filter(|e| return e.what == "rule added")
        .map(|e| return (second(&e.time), e.rule.clone()))
        .collect();
    return entries
        .into_iter()
        .filter(|e| {
            return e.what != "rule changed" || !added.contains(&(second(&e.time), e.rule.clone()));
        })
        .collect();
}

/// The newest changes,
/// at most `limit`.
pub fn changes(limit: usize) -> Result<Vec<Entry>> {
    let query = "*[System[(EventID=2002 or EventID=2003 or EventID=2004 or EventID=2005 or EventID=2006 \
                 or EventID=2033 or EventID=2052 or EventID=2059 or EventID=2071 or EventID=2073 or EventID=2082 \
                 or EventID=2083 or EventID=2097 or EventID=2099)]]";
    // Windows logs a "changed" event for each property set while a rule is being created; the "added" one says it all.
    let entries: Vec<Entry> = newest(CHANNEL, query, limit.saturating_mul(EVENTS_PER_ENTRY))?
        .iter()
        .filter_map(read_event)
        .collect();
    return Ok(without_creation_noise(entries)
        .into_iter()
        .take(limit)
        .collect());
}
