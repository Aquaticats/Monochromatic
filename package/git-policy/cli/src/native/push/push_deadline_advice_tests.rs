//! Controls for the words that say how to change the push deadline.

use super::*;

/// In a terminal the variable is the remedy;
/// in the service the stop and the variable set for the command that starts the service are,
/// and the
///  service text never tells a person to set a variable in another terminal.
#[test]
fn the_service_advice_reaches_the_service_and_the_terminal_advice_names_the_variable() {
    let terminal: String = extend_clause_for(false);
    assert_eq!(
        terminal,
        format!("set {PUSH_DEADLINE_VARIABLE} to allow longer")
    );
    let service: String = extend_clause_for(true);
    assert!(
        service.contains(format!("set `{PUSH_DEADLINE_VARIABLE}=").as_str()),
        "the variable is named for the command that starts the service: {service}"
    );
    assert!(service.contains(STOP_THE_SERVICE_COMMAND), "{service}");
    assert!(
        !service.contains("systemctl"),
        "no service manager command reaches a person: {service}"
    );
    assert!(
        !service.contains(format!("set {PUSH_DEADLINE_VARIABLE} to allow longer").as_str()),
        "{service}"
    );
    assert_eq!(
        limit_clause_for(false),
        format!("{PUSH_DEADLINE_VARIABLE} sets the limit")
    );
    assert_eq!(limit_clause_for(true), service);
}

/// The test program is not the service,
/// so the running program's advice is the terminal's.
#[test]
fn a_program_that_is_not_the_service_gets_the_terminal_advice() {
    assert_eq!(extend_clause(), extend_clause_for(false));
    assert_eq!(limit_clause(), limit_clause_for(false));
}
