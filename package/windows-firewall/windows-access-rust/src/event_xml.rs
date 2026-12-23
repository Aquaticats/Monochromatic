//! What:
//!     Reading the event number,
//!     time and named data of one rendered Windows event XML document.
//! Why:
//!     The event log gives XML text,
//!     and parsing that text has no Windows call so it is tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type WindowsEvent = { id: number; time: string; data: Map<string, string> };
//! export function parseEventXml(xml: string): WindowsEvent
//! ```

/// What:
///     `quick_xml::events::Event` is one parsed XML node:
///     a start tag,
///     text,
///     or end tag.
///     Its sibling `quick_xml::events::BytesStart` is only the start-tag case.
/// Why:
///     The reader yields one event at a time so the parser needs no tree of the whole document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `fast-xml-parser` or `sax` package.
/// ```
use quick_xml::events::Event;
/// What:
///     `quick_xml::reader::Reader` is the streaming XML reader that produces events.
/// Why:
///     Events are small and arrive as a string,
///     so a streaming reader avoids building a DOM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `sax` streaming parser.
/// ```
use quick_xml::reader::Reader;
/// What:
///     `std::collections::BTreeMap` is an ordered map from a field name to its value.
///     Its sibling `HashMap` has no order,
///     which would vary iteration between runs.
/// Why:
///     Event data fields are stored by name and printed in a stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()` keeps insertion order.
/// ```
use std::collections::BTreeMap;

/// What:
///     `WindowsEvent` is one event reduced to its number,
///     its ISO 8601 time text and its named `EventData` fields.
///     Its sibling is the raw XML string,
///     which would make every caller parse tags again.
/// Why:
///     A refusal connection and a test fixture both read the same three pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WindowsEvent = { id: number; time: string; data: Map<string, string> };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WindowsEvent {
    /// The event's number,
    /// such as 5157 for a refused connection.
    pub id: u32,
    /// When the event happened,
    /// as the ISO 8601 text Windows wrote.
    pub time: String,
    /// The named values under `EventData`.
    pub data: BTreeMap<String, String>,
}

/// What:
///     `parse_event_xml` reads one rendered event's XML into a `WindowsEvent`.
///     Unreadable pieces are left out rather than failing the whole list.
/// Why:
///     The event log renders one XML string per event and wfwc shows the events it can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseEventXml(xml: string): WindowsEvent
/// ```
pub fn parse_event_xml(xml: &str) -> WindowsEvent {
    // `Reader::from_str` borrows the XML text; `WindowsEvent::default()` starts an empty result.
    let mut reader: Reader<&[u8]> = Reader::from_str(xml);
    let mut event: WindowsEvent = WindowsEvent::default();
    // `String::new()` starts an empty element name for the current open tag.
    let mut element: String = String::new();
    // `None` means no `Data` element whose value is being collected.
    let mut data_name: Option<String> = None;
    loop {
        // `read_event` produces the next XML node or an error at the end.
        let parsed = reader.read_event();
        match parsed {
            Ok(Event::Start(tag) | Event::Empty(tag)) => {
                // `local_name` gives the tag name without a namespace prefix; `.to_string()` owns it.
                element = tag.local_name().as_ref().to_string();
                for attribute in tag.attributes().flatten() {
                    let key = attribute.key.local_name();
                    let value = attribute
                        .normalized_value(quick_xml::XmlVersion::Explicit1_0)
                        .map(std::borrow::Cow::into_owned)
                        .unwrap_or_default();
                    if element == "TimeCreated" && key.as_ref() == "SystemTime" {
                        event.time = value;
                    } else if element == "Data" && key.as_ref() == "Name" {
                        // `Some(value)` marks the Data element whose text follows.
                        data_name = Some(value);
                    }
                }
            }
            Ok(Event::Text(text)) => {
                // `to_string` borrows the text as owned UTF-8 the decoder produced.
                let value: String = text.to_string();
                if element == "EventID" {
                    event.id = value.parse().unwrap_or(0);
                } else if element == "Data"
                    && let Some(name) = &data_name
                {
                    event
                        .data
                        .entry(name.clone())
                        .or_default()
                        .push_str(value.as_str());
                }
            }
            Ok(Event::GeneralRef(reference)) => {
                let decoded: &str = match &*reference {
                    "amp" => "&",
                    "lt" => "<",
                    "gt" => ">",
                    "quot" => "\"",
                    "apos" => "'",
                    _ => "",
                };
                if element == "Data"
                    && let Some(name) = &data_name
                {
                    event
                        .data
                        .entry(name.clone())
                        .or_default()
                        .push_str(decoded);
                }
            }
            Ok(Event::End(_)) => {
                element.clear();
                data_name = None;
            }
            Ok(Event::Eof) | Err(_) => break,
            Ok(_) => {}
        }
    }
    return event;
}

/// What:
///     `mod tests` declares `src/event_xml_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls parse a measured 5157 event,
///     an XML entity in a data value and malformed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `event_xml_tests.rs` beside `event_xml.rs`.
/// ```
#[cfg(test)]
#[path = "event_xml_tests.rs"]
mod tests;
