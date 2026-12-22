//! Tests for reading targets.

use super::*;

#[test]
fn ports_take_a_protocol_and_default_to_tcp() {
    assert_eq!(
        Target::parse("6739").expect("port"),
        Target::Port {
            port: 6739,
            protocol: PROTOCOL_TCP
        }
    );
    assert_eq!(
        Target::parse("53/udp").expect("port"),
        Target::Port {
            port: 53,
            protocol: PROTOCOL_UDP
        }
    );
}

#[test]
fn folders_and_programs_are_told_apart() {
    assert!(matches!(
        Target::parse(r"C:\Windows").expect("folder"),
        Target::Folder(_)
    ));
    assert!(matches!(
        Target::parse(r"C:\Windows\notepad.exe").expect("program"),
        Target::Program(_)
    ));
}

#[test]
fn something_else_is_refused_with_the_accepted_forms() {
    let error = Target::parse("nonsense").expect_err("refused");
    assert!(error.to_string().contains("53/udp"));
}
