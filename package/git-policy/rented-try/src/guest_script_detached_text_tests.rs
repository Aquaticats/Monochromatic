//! Sidecar tests for detached guest script file text.

use super::*;
use crate::guest_script_backend_words::GuestHostnameRule;
use crate::guest_script_time_bounds::HOST_COMMAND_TIMEOUT_MS;
use crate::guest_script_time_bounds::STEP_START_RECORD_WAIT_SECONDS;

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

fn beam_with_action_words() -> GuestScriptBackendWords {
    return GuestScriptBackendWords {
        mvm_argument_words: words(&["--backend", "beam"]),
        root_words: Vec::new(),
        action_words: Some(words(&["runuser", "--user", "ubuntu", "--"])),
        guest_shared_folder: String::from("/mnt/shared"),
        push_destination_prefix: String::from("/mnt/shared/"),
        makes_the_shared_folder: Some(words(&["install"])),
        hostname_rule: GuestHostnameRule::PrefixedWithMvm,
    };
}

#[test]
fn puts_the_naming_check_in_the_launcher_which_refuses_a_wrong_guest_before_the_script_starts() {
    let backend: GuestScriptBackendWords = libvirt();
    let files: DetachedScriptFiles = detached_script_files(
        GUEST,
        "echo one",
        "arm.log",
        900_000,
        GuestNameCheck::Launcher,
        &backend,
    );
    assert!(
        files
            .launch
            .starts_with("test \"$(hostname)\" = issue-6612-guest || exit 1\n")
    );
    assert!(!files.step.contains("hostname"));
}

#[test]
fn keeps_both_files_in_the_guests_shared_folder_and_starts_them_as_root_on_a_backend_without_a_share()
 {
    let backend: GuestScriptBackendWords = ovh();
    let files: DetachedScriptFiles = detached_script_files(
        GUEST,
        "echo one",
        "arm.log",
        900_000,
        GuestNameCheck::Launcher,
        &backend,
    );
    assert!(
        files
            .launch
            .contains("setsid nohup sudo --non-interactive -- sh /mnt/shared/arm.log.step.sh")
    );
    assert!(
        files
            .step
            .contains("sudo --non-interactive -- timeout 840 sh -ec")
    );
    assert!(files.step.contains("> /mnt/shared/arm.log 2>&1"));
}

#[test]
fn keeps_the_launcher_as_root_and_drops_only_the_action_when_action_words_are_separate() {
    let backend: GuestScriptBackendWords = beam_with_action_words();
    let files: DetachedScriptFiles = detached_script_files(
        GUEST,
        "echo one",
        "arm.log",
        900_000,
        GuestNameCheck::Launcher,
        &backend,
    );
    assert!(
        files
            .launch
            .contains("setsid nohup sh /mnt/shared/arm.log.step.sh")
    );
    assert!(!files.launch.contains("runuser"));
    assert!(
        files
            .step
            .contains("runuser --user ubuntu -- timeout 840 sh -ec")
    );
}

#[test]
fn puts_a_check_that_refuses_and_its_status_line_in_the_step_when_the_launcher_carries_none() {
    let backend: GuestScriptBackendWords = libvirt();
    let files: DetachedScriptFiles = detached_script_files(
        GUEST,
        "echo one",
        "arm.log",
        900_000,
        GuestNameCheck::Step,
        &backend,
    );
    assert!(
        files
            .step
            .starts_with("echo \"$$\" > /mnt/shared/arm.log.started\n")
    );
    assert!(files.step.contains(
        "test \"$(hostname)\" = issue-6612-guest || { echo \"DONE=1\" >> /mnt/shared/arm.log; exit 1; }\n"
    ));
    assert!(!files.launch.contains("hostname"));
}

#[test]
fn bounds_the_script_sends_both_streams_to_the_shared_log_and_appends_its_status() {
    let backend: GuestScriptBackendWords = libvirt();
    let files: DetachedScriptFiles = detached_script_files(
        GUEST,
        "true",
        "build.log",
        70_000,
        GuestNameCheck::Step,
        &backend,
    );
    assert_eq!(
        files.step,
        "echo \"$$\" > /mnt/shared/build.log.started\ntest \"$(hostname)\" = issue-6612-guest || { echo \"DONE=1\" >> /mnt/shared/build.log; exit 1; }\ntimeout 10 sh -ec 'true' > /mnt/shared/build.log 2>&1\nstatus=$?\necho \"DONE=$status\" >> /mnt/shared/build.log\n"
    );
}

#[test]
fn refuses_the_launcher_when_the_step_file_never_records_that_its_own_shell_ran() {
    let backend: GuestScriptBackendWords = libvirt();
    let files: DetachedScriptFiles = detached_script_files(
        GUEST,
        "true",
        "build.log",
        70_000,
        GuestNameCheck::Step,
        &backend,
    );
    assert_eq!(
        files.launch,
        format!(
            "rm --force /mnt/shared/build.log.started\nsetsid nohup sh /mnt/shared/build.log.step.sh < /dev/null > /dev/null 2>&1 &\nlooks=0\nwhile [ ! -e /mnt/shared/build.log.started ] && [ \"$looks\" -lt {} ]; do\nsleep 1\nlooks=$((looks+1))\ndone\n[ -e /mnt/shared/build.log.started ] || exit 3\nexit 0\n",
            STEP_START_RECORD_WAIT_SECONDS
        )
    );
}

#[test]
fn forgets_an_earlier_attempts_start_record_before_it_starts_the_step_file() {
    let backend: GuestScriptBackendWords = libvirt();
    let files: DetachedScriptFiles = detached_script_files(
        GUEST,
        "true",
        "build.log",
        70_000,
        GuestNameCheck::Launcher,
        &backend,
    );
    let lines: Vec<&str> = files.launch.split('\n').collect();
    let removal: usize = lines
        .iter()
        .position(|line| return *line == "rm --force /mnt/shared/build.log.started")
        .expect("removal line exists");
    let start: usize = lines
        .iter()
        .position(|line| return line.starts_with("setsid nohup "))
        .expect("start line exists");
    assert!(removal < start);
}

#[test]
fn sizes_its_wait_for_the_start_record_so_the_launcher_answers_before_the_hosts_bound() {
    const {
        assert!(STEP_START_RECORD_WAIT_SECONDS < HOST_COMMAND_TIMEOUT_MS / 1_000);
    }
}

#[test]
fn carries_no_name_check_at_all_for_a_driver_whose_host_names_the_guest() {
    let backend: GuestScriptBackendWords = libvirt();
    let files: DetachedScriptFiles = detached_script_files(
        GUEST,
        "echo one",
        "arm.log",
        900_000,
        GuestNameCheck::None,
        &backend,
    );
    assert!(!files.step.contains("hostname"));
    assert!(!files.launch.contains("hostname"));
    assert!(
        files
            .step
            .split('\n')
            .nth(1)
            .expect("second line")
            .starts_with("timeout ")
    );
}

#[test]
fn quotes_a_script_holding_its_own_quotes_so_the_guest_reads_it_whole() {
    let backend: GuestScriptBackendWords = libvirt();
    let files: DetachedScriptFiles = detached_script_files(
        GUEST,
        "grep --quiet --fixed-strings 'ARM done' /root/arm.log",
        "arm.log",
        900_000,
        GuestNameCheck::Launcher,
        &backend,
    );
    assert!(files.step.contains(
        "sh -ec 'grep --quiet --fixed-strings '\\''ARM done'\\'' /root/arm.log' > /mnt/shared/arm.log 2>&1"
    ));
}

#[test]
fn names_the_record_one_logs_step_file_writes_in_the_guests_shared_folder() {
    assert_eq!(
        step_start_record_path_of("build.log", &libvirt()),
        "/mnt/shared/build.log.started"
    );
    assert_eq!(
        step_start_record_path_of("build.log", &ovh()),
        "/mnt/shared/build.log.started"
    );
}
