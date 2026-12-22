//! Tests for reading refused connections.

use super::*;

/// An inbound refusal as the security log reports it.
fn event(time: &str) -> WindowsEvent {
    let pairs = [
        ("Application", r"\device\harddiskvolume3\sshd.exe"),
        ("Direction", "%%14592"),
        ("SourceAddress", "192.0.2.7"),
        ("SourcePort", "50000"),
        ("DestAddress", "192.0.2.1"),
        ("DestPort", "6739"),
        ("Protocol", "6"),
    ];
    return WindowsEvent {
        id: 5157,
        time: time.to_string(),
        data: pairs
            .iter()
            .map(|(k, v)| return ((*k).to_string(), (*v).to_string()))
            .collect(),
    };
}

#[test]
fn an_inbound_refusal_names_the_local_port_and_the_caller() {
    let list = summarize(
        &[event("b"), event("a")],
        &|path| return path.to_string(),
        &|address| return address == "192.0.2.1",
    );
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].times, 2);
    assert_eq!(list[0].last, "b");
    assert_eq!(list[0].port, "6739");
    assert_eq!(list[0].remote_address, "192.0.2.7");
}

#[test]
fn many_addresses_of_one_program_make_one_entry() {
    let mut other = event("a");
    other
        .data
        .insert("SourceAddress".to_string(), "192.0.2.8".to_string());
    let list = summarize(
        &[event("b"), other],
        &|path| return path.to_string(),
        &|address| return address == "192.0.2.1",
    );
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].addresses, 2);
}

#[test]
fn the_ends_are_told_apart_even_when_the_fields_are_the_other_way_round() {
    let mut swapped = event("a");
    for (field, value) in [
        ("SourceAddress", "192.0.2.1"),
        ("SourcePort", "6739"),
        ("DestAddress", "192.0.2.7"),
        ("DestPort", "50000"),
    ] {
        swapped.data.insert(field.to_string(), value.to_string());
    }
    let list = summarize(&[swapped], &|path| return path.to_string(), &|address| {
        return address == "192.0.2.1";
    });
    assert_eq!(list[0].port, "6739");
    assert_eq!(list[0].remote_address, "192.0.2.7");
}
