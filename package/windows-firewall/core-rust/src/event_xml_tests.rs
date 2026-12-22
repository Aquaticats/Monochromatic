//! Tests for event parsing.

use super::*;

#[test]
fn the_number_time_and_named_values_are_read() {
    let xml = "<Event><System><EventID>5157</EventID><TimeCreated SystemTime='2026-12-21T10:00:00Z'/></System>\
               <EventData><Data Name='Application'>\\device\\a &amp; b.exe</Data><Data Name='DestPort'>443</Data>\
               </EventData></Event>";
    let event = parse(xml);
    assert_eq!(event.id, 5157);
    assert_eq!(event.time, "2026-12-21T10:00:00Z");
    assert_eq!(
        event.data.get("Application").map(String::as_str),
        Some(r"\device\a & b.exe")
    );
    assert_eq!(event.data.get("DestPort").map(String::as_str), Some("443"));
}
