//! Reading the few fields wfwc needs from one Windows event's XML.

/// What:
///     `use std::collections::HashMap;` imports `HashMap` from Rust's standard collection types,
///     kept in the standard library rather than a package.
/// Why:
///     This file needs `HashMap` for its job:
///     Reading the few fields wfwc needs from one Windows event's XML.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map`, `Set`, `Array` and their iterators.
/// ```
use std::collections::HashMap;

/// What:
///     `use quick_xml::events::Event;` imports `Event` from the `quick-xml` streaming XML reader.
/// Why:
///     This file needs `Event` for its job:
///     Reading the few fields wfwc needs from one Windows event's XML.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `fast-xml-parser` or `sax` package.
/// ```
use quick_xml::events::Event;
/// What:
///     `use quick_xml::reader::Reader;` imports `Reader` from the `quick-xml` streaming XML reader.
/// Why:
///     This file needs `Reader` for its job:
///     Reading the few fields wfwc needs from one Windows event's XML.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `fast-xml-parser` or `sax` package.
/// ```
use quick_xml::reader::Reader;

/// One event reduced to its number,
/// time and named values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowsEvent {
    /// The event's number,
    /// which says what kind of thing happened.
    pub id: u32,
    /// When it happened,
    /// as the ISO 8601 text Windows wrote.
    pub time: String,
    /// The named values under `EventData`.
    pub data: HashMap<String, String>,
}

/// Parse one rendered event.
/// Anything unreadable is left out rather than failing the list.
pub fn parse(xml: &str) -> WindowsEvent {
    let mut reader = Reader::from_str(xml);
    let mut event = WindowsEvent::default();
    let mut element = String::new();
    let mut data_name: Option<String> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(tag) | Event::Empty(tag)) => {
                element = tag.local_name().as_ref().to_string();
                for attribute in tag.attributes().flatten() {
                    let key = attribute.key.local_name();
                    let value = attribute
                        .normalized_value(quick_xml::XmlVersion::Explicit1_0)
                        .map(|v| return v.into_owned())
                        .unwrap_or_default();
                    if element == "TimeCreated" && key.as_ref() == "SystemTime" {
                        event.time = value;
                    } else if element == "Data" && key.as_ref() == "Name" {
                        data_name = Some(value);
                    }
                }
            }
            Ok(Event::Text(text)) => {
                let value = text.to_string();
                if element == "EventID" {
                    event.id = value.parse().unwrap_or(0);
                } else if element == "Data"
                    && let Some(name) = &data_name
                {
                    event.data.entry(name.clone()).or_default().push_str(&value);
                }
            }
            // Characters such as `&amp;` arrive as their own event between two pieces of text.
            Ok(Event::GeneralRef(reference)) => {
                if element == "Data"
                    && let Some(name) = &data_name
                {
                    let decoded = match &*reference {
                        "amp" => "&",
                        "lt" => "<",
                        "gt" => ">",
                        "quot" => "\"",
                        "apos" => "'",
                        _ => "",
                    };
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
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `event_xml.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "event_xml_tests.rs"]
mod tests;
