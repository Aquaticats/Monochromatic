//! Controls for the doctor,
//! offered-setup and firewall screens added later.

use super::fixture_support::*;
use super::*;

fn plain_text(
    screen: &Screen,
    width: usize,
) -> String {
    return screen.render(RenderOptions::plain(width));
}

#[test]
fn doctor_screen_lists_every_check_and_last_line() {
    let report: DoctorReport = DoctorReport {
        checks: Vec::from([
            DoctorCheck {
                name: "Windows Firewall".to_string(),
                result: DoctorResult::Fine,
                reason: "on for the networks this PC is on".to_string(),
                details: Vec::new(),
            },
            DoctorCheck {
                name: "Background service".to_string(),
                result: DoctorResult::Trouble,
                reason: "not running".to_string(),
                details: Vec::from(["Type wfwc, it offers to repair this.".to_string()]),
            },
            DoctorCheck {
                name: "Windows rules".to_string(),
                result: DoctorResult::CouldNotCheck,
                reason: "the service did not answer".to_string(),
                details: Vec::new(),
            },
        ]),
        last_line: "1 thing needs something.".to_string(),
    };
    let text: String = plain_text(&doctor_screen(&report), 80);
    assert!(text.contains("  Windows Firewall: fine, on for the networks this PC is on"));
    assert!(text.contains(
        "  Background service: trouble, not running\n    Type wfwc, it offers to repair this."
    ));
    assert!(text.contains("  Windows rules: could not check, the service did not answer"));
    assert!(text.contains("  1 thing needs something."));
}

#[test]
fn setup_offer_and_firewall_screens_say_what_happens() {
    let plan: SetupPlan = SetupPlan {
        steps: Vec::from([SetupStep::SwitchOnFirewall, SetupStep::StartService]),
    };
    let offer: String = plain_text(
        &setup_offer_screen("The background part of wfwc is not running.", &plan),
        80,
    );
    assert!(offer.contains("The background part of wfwc is not running."));
    assert!(offer.contains("switch on Windows Firewall"));
    assert!(offer.contains("programs Windows blocks by default"));
    let firewall_question: String = plain_text(&switch_firewall_confirmation_screen(), 80);
    assert!(firewall_question.contains("The rest of setup still happens if you leave it off."));
    assert!(plain_text(&setup_declined_again_screen(), 80).contains("wfwc will offer this again."));
    assert!(
        plain_text(&setup_needs_administrator_screen(), 80)
            .contains("Setting up needs an administrator.")
    );
    let nonterminal: String = plain_text(&setup_nonterminal_screen(true), 80);
    assert!(nonterminal.contains("wfwc --yes sets up what is missing."));
    assert!(nonterminal.contains("--yes does not switch Windows Firewall on."));
}

#[test]
fn firewall_and_chain_screens_say_what_is_true() {
    let off: String = plain_text(&firewall_off_screen("a public network", false), 80);
    assert!(off.contains("Windows Firewall is off for a public network"));
    assert!(off.contains("Type wfwc, it offers to repair this."));
    let policy: String = plain_text(&firewall_off_screen("a public network", true), 80);
    assert!(policy.contains("keeps Windows Firewall off"));
    assert!(!policy.contains("Type wfwc"));
    assert!(plain_text(&terminal_word_missing_screen(), 80).contains("Type wfwc"));
    assert!(plain_text(&no_setup_command_screen(), 80).contains("There is no setup command."));
    let program: ProgramMatch =
        program_match(r"C:\Program Files\Java\bin\java.exe", None, None, 0, false);
    let blocked: String = plain_text(
        &open_port_blocked_program_screen(&program, "Block Java"),
        80,
    );
    assert!(blocked.contains("a block wins over an open port"));
    assert!(blocked.contains("wfwc allow java.exe"));
}
