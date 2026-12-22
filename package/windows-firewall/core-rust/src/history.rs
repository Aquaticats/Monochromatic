//! What changed in the firewall and what the wfwc service reported, without Event Viewer.

use crate::error::Result;
use crate::event_log::newest;
use crate::event_xml::WindowsEvent;
use crate::system_text::readable_name;

/// The log Windows keeps of rule and setting changes.
const CHANNEL: &str = "Microsoft-Windows-Windows Firewall With Advanced Security/Firewall";

/// One entry of the change history.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Entry {
    /// When it happened.
    pub time: String,
    /// What happened, in words.
    pub what: String,
    /// The rule involved, when the entry is about one.
    pub rule: String,
    /// The program that made the change.
    pub by: String,
}

/// Words for an event number, or nothing for events that record no change.
fn describe(id: u32) -> Option<&'static str> {
    return match id {
        2004 | 2071 | 2097 => Some("rule added"),
        2005 | 2073 | 2099 => Some("rule changed"),
        2006 | 2033 | 2052 => Some("rule deleted"),
        2059 => Some("all rules deleted"),
        2002 | 2003 | 2082 | 2083 => Some("setting changed"),
        _ => None,
    };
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

/// The newest changes, at most `limit`.
pub fn changes(limit: usize) -> Result<Vec<Entry>> {
    let query = "*[System[(EventID=2002 or EventID=2003 or EventID=2004 or EventID=2005 or EventID=2006 \
                 or EventID=2033 or EventID=2052 or EventID=2059 or EventID=2071 or EventID=2073 or EventID=2082 \
                 or EventID=2083 or EventID=2097 or EventID=2099)]]";
    return Ok(newest(CHANNEL, query, limit)?.iter().filter_map(read_event).collect());
}
