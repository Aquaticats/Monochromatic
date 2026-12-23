//! Controls for reading event number,
//! time and named data from event XML.

/// What:
///     `use super::*;` pulls `WindowsEvent` and `parse_event_xml` out of `event_xml.rs` into this test module,
///     its private helpers included.
/// Why:
///     The controls below feed XML text to the parser and read the parsed fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as eventXml from './event_xml.ts';
/// ```
use super::*;

/// The measured 5157 event XML yields its number,
/// time and data fields.
#[test]
fn refused_connection_event_xml_is_read() {
    let xml: &str = "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'>\
<System><EventID>5157</EventID>\
<TimeCreated SystemTime='2026-12-22T19:29:47.0878197Z'/></System>\
<EventData>\
<Data Name='Application'>\\device\\harddiskvolume2\\windows\\system32\\cmd.exe</Data>\
<Data Name='Direction'>%%14593</Data>\
<Data Name='SourcePort'>49790</Data>\
<Data Name='DestPort'>81</Data>\
<Data Name='DestAddress'>192.0.2.1</Data>\
<Data Name='Protocol'>6</Data>\
</EventData></Event>";
    let event: WindowsEvent = parse_event_xml(xml);
    assert_eq!(event.id, 5157);
    assert_eq!(event.time, "2026-12-22T19:29:47.0878197Z");
    // What:     `.get("Application")` looks a field name up and returns `Option<&String>`;
    //           `.map(String::as_str)` turns the inner value into a string slice,
    //           and `Some(...)` wraps the expected slice for the `assert_eq!`.
    // Why:      The field map is an `Option` lookup because a missing data name must show as `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(event.data.get('Application'), '\\device\\...');
    // ```
    assert_eq!(
        event.data.get("Application").map(String::as_str),
        Some(r"\device\harddiskvolume2\windows\system32\cmd.exe")
    );
    assert_eq!(
        event.data.get("Direction").map(String::as_str),
        Some("%%14593")
    );
    assert_eq!(event.data.get("DestPort").map(String::as_str), Some("81"));
}

/// An XML entity in a data value is decoded into the character it stands for.
#[test]
fn xml_entity_is_decoded_in_data() {
    let xml: &str = "<Event><System><EventID>5157</EventID></System>\
<EventData><Data Name='Path'>a&amp;b</Data></EventData></Event>";
    let event: WindowsEvent = parse_event_xml(xml);
    assert_eq!(event.data.get("Path").map(String::as_str), Some("a&b"));
}

/// Empty or malformed text yields an event with no number and no data.
#[test]
fn empty_and_malformed_xml_yield_empty_event() {
    // `WindowsEvent::default()` builds the all-zero event the parser returns on bad input.
    assert_eq!(parse_event_xml(""), WindowsEvent::default());
    let broken: WindowsEvent = parse_event_xml("<Event><System>");
    assert_eq!(broken.id, 0);
    // `.is_empty()` checks the field map has no entries.
    assert!(broken.data.is_empty());
}
