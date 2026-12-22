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
    let list = summarize(&[event("b"), event("a")], &|path| return path.to_string());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].times, 2);
    assert_eq!(list[0].last, "b");
    assert_eq!(list[0].port, "6739");
    assert_eq!(list[0].remote_address, "192.0.2.7");
}
