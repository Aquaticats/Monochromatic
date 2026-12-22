//! Sidecar tests for the guest script text helpers.

use super::*;
use crate::guest_script_backend_words::GuestHostnameRule;

const GUEST: &str = "issue-6612-guest";

fn words(items: &[&str]) -> Vec<String> {
    return items
        .iter()
        .map(|item| return String::from(*item))
        .collect();
}

fn libvirt() -> GuestScriptBackendWords {
    return GuestScriptBackendWords {
        mvm_argument_words: words(&["--backend", "libvirt"]),
        root_words: Vec::new(),
        action_words: None,
        guest_shared_folder: String::from("/mnt/shared"),
        push_destination_prefix: String::from("/shared/"),
        makes_the_shared_folder: None,
        hostname_rule: GuestHostnameRule::TheNameItself,
    };
}

fn ovh() -> GuestScriptBackendWords {
    return GuestScriptBackendWords {
        mvm_argument_words: words(&["--backend", "ovh"]),
        root_words: words(&["sudo", "--non-interactive", "--"]),
        action_words: None,
        guest_shared_folder: String::from("/mnt/shared"),
        push_destination_prefix: String::from("/mnt/shared/"),
        makes_the_shared_folder: Some(words(&["install"])),
        hostname_rule: GuestHostnameRule::PrefixedWithMvm,
    };
}

#[test]
fn turns_a_whole_number_of_seconds_into_itself() {
    assert_eq!(seconds_of(2_400_000), 2_400);
}

#[test]
fn rounds_a_part_of_a_second_down_as_a_shell_timeout_cannot_take_it() {
    assert_eq!(seconds_of(1_500), 1);
    assert_eq!(seconds_of(999), 0);
}

#[test]
fn wraps_a_script_in_one_pair_of_single_quotes() {
    assert_eq!(shell_quote("zpool list"), "'zpool list'");
}

#[test]
fn closes_escapes_and_reopens_each_quote_the_script_holds() {
    assert_eq!(shell_quote("echo 'hi'"), "'echo '\\''hi'\\'''");
}

#[test]
fn leaves_a_script_with_no_quote_as_one_word() {
    assert_eq!(shell_quote(""), "''");
}

#[test]
fn leaves_dollars_backticks_and_backslashes_for_the_guest_shell_to_read() {
    assert_eq!(
        shell_quote("echo $HOME `id` a\\b"),
        "'echo $HOME `id` a\\b'"
    );
}

#[test]
fn keeps_a_newline_inside_the_one_word_it_hands_the_guest() {
    assert_eq!(shell_quote("set -eu\ntrue"), "'set -eu\ntrue'");
}

#[test]
fn subtracts_the_margin_from_the_whole_seconds_of_the_bound() {
    assert_eq!(guest_seconds_of(3_600_000), 3_600 - 60);
}

#[test]
fn guest_seconds_round_a_part_second_down_so_the_guest_never_outwaits_the_host() {
    assert_eq!(guest_seconds_of(120_900), 120 - 60);
}

#[test]
fn gives_a_bound_no_longer_than_the_margin_the_guest_no_time_to_run() {
    assert_eq!(guest_seconds_of(60_000), 0);
}

#[test]
fn checks_the_guest_hostname_first_then_runs_the_script_under_the_guest_timeout() {
    let backend: GuestScriptBackendWords = libvirt();
    assert_eq!(
        guest_command_line(GUEST, 1_800_000, "zpool list", &backend),
        "test \"$(hostname)\" = issue-6612-guest && timeout 1740 sh -ec 'zpool list'"
    );
}

#[test]
fn quotes_the_script_so_a_second_shell_reads_it_as_one_word() {
    let backend: GuestScriptBackendWords = libvirt();
    assert_eq!(
        guest_command_line(GUEST, 120_000, "echo 'a b'", &backend),
        "test \"$(hostname)\" = issue-6612-guest && timeout 60 sh -ec 'echo '\\''a b'\\'''"
    );
}

#[test]
fn asks_for_root_and_names_the_instance_hostname_on_a_backend_reached_over_ssh() {
    let backend: GuestScriptBackendWords = ovh();
    assert_eq!(
        guest_command_line(GUEST, 1_800_000, "zpool list", &backend),
        "test \"$(hostname)\" = mvm-issue-6612-guest && sudo --non-interactive -- timeout 1740 sh -ec 'zpool list'"
    );
}

#[test]
fn sizes_the_guest_timeout_from_a_bound_not_a_whole_number_of_seconds() {
    let backend: GuestScriptBackendWords = libvirt();
    let line: String = guest_command_line(GUEST, 900_999, "true", &backend);
    assert!(line.contains(" timeout 840 sh -ec "), "{line}");
}

#[test]
fn sizes_the_guest_timeout_even_when_the_bound_is_below_the_margin() {
    let backend: GuestScriptBackendWords = libvirt();
    let line: String = guest_command_line(GUEST, 30_000, "true", &backend);
    assert!(line.contains(" timeout -30 sh -ec "), "{line}");
}
