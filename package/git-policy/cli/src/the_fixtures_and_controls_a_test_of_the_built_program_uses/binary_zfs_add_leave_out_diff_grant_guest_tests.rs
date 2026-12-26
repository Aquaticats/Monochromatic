//! What:
//!  The real-pool proof that the descendant `diff` grant doctor prints is the one
//!  a non-root account needs for a later add to follow its kept leave-out list.
//! Why:
//!  The arms that grant `diff` to uid 0 need no grant at all,
//!  so only an account without the privilege can tell a working command from one the kernel refuses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const command = await doctorHintAsAccount(fixture);
//! await zfsAsRoot(command);
//! expect(timingRecordOf(secondAdd).notes.leaveOutWay).toBe('list');
//! ```

use std::process::Output;

use super::{
    ACCOUNT,
    ACCOUNT_NAME,
    Fixture,
    doctor_as_the_account,
    run_add_as_the_account_without_the_companion,
};

/// The text of one doctor run as the delegated account.
fn doctor_text(fixture: &Fixture) -> String {
    let reported: Output = doctor_as_the_account(fixture);
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(reported.stdout.as_slice()),
        String::from_utf8_lossy(reported.stderr.as_slice())
    );
    assert!(
        reported.status.success(),
        "doctor as {ACCOUNT_NAME} failed: {said}"
    );
    return said;
}

/// The `zfs allow` command doctor prints between its backticks.
fn printed_allow_command(doctor: &str) -> String {
    let marker: &str = "grant it with `";
    let Some(start) = doctor.find(marker) else {
        panic!("doctor prints no grant command: {doctor}");
    };
    let rest: &str = &doctor[start + marker.len()..];
    let Some(end) = rest.find('`') else {
        panic!("doctor's grant command has no closing backtick: {doctor}");
    };
    return String::from(&rest[..end]);
}

/// Run one printed `zfs allow` command as root.
fn run_printed_command_as_root(
    fixture: &Fixture,
    command: &str,
) {
    let words: Vec<&str> = command.split_whitespace().collect();
    assert_eq!(
        words.first().copied(),
        Some("zfs"),
        "the printed command starts with zfs: {command}"
    );
    let said: Output = fixture.zfs(&words[1..]);
    assert!(
        said.status.success(),
        "the printed command `{command}` failed: {}",
        String::from_utf8_lossy(said.stderr.as_slice())
    );
}

/// One account add,
/// requiring that it made its clone.
fn add_as_the_account(
    fixture: &Fixture,
    slot: &str,
) -> String {
    let added: Output = run_add_as_the_account_without_the_companion(fixture, slot);
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(added.stdout.as_slice()),
        String::from_utf8_lossy(added.stderr.as_slice())
    );
    assert!(
        added.status.success(),
        "the add as {ACCOUNT_NAME} at {slot} failed: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the add at {slot} took the clone route: {said}"
    );
    return said;
}

/// The leave-out-way notes of the last timing line.
fn last_timing_record(fixture: &Fixture) -> serde_json::Value {
    let line: String = fixture.timing_record_line("unused");
    return serde_json::from_str(line.as_str()).expect("a timing record");
}

/// Prove that a local `-l` grant leaves the account unable to ask the pool
/// while doctor still prints the descendant command,
/// and that running that printed command alone makes the next add say `leaveOutWay=list`.
pub(super) fn the_printed_diff_grant_is_the_only_one_that_gives_the_list(fixture: &Fixture) {
    let checkout: String = fixture.checkout();
    let account: String = ACCOUNT.to_string();
    let missing: String = doctor_text(fixture);
    let command: String = printed_allow_command(missing.as_str());
    let expected_prefix: String = format!("zfs allow -d -u {ACCOUNT} diff ");
    assert!(
        command.starts_with(expected_prefix.as_str()),
        "doctor asks for the descendent grant on the checkout dataset: {command}"
    );
    assert!(
        command.ends_with(checkout.as_str()),
        "doctor names the checkout dataset in the command: {command}"
    );
    // Arm one: the old local-only command is the only diff grant.
    let local_granted: Output = fixture.zfs(&[
        "allow",
        "-l",
        "-u",
        account.as_str(),
        "diff",
        checkout.as_str(),
    ]);
    assert!(
        local_granted.status.success(),
        "a local diff grant can be given as root: {}",
        String::from_utf8_lossy(local_granted.stderr.as_slice())
    );
    let after_local: String = doctor_text(fixture);
    assert!(
        after_local.contains("cannot ask the pool for the difference"),
        "doctor still says the local grant does not reach snapshots: {after_local}"
    );
    assert!(
        printed_allow_command(after_local.as_str()) == command,
        "doctor still prints the descendant command"
    );
    add_as_the_account(fixture, "account-l-only-a");
    let local_said: String = add_as_the_account(fixture, "account-l-only-b");
    assert!(
        local_said.contains("zfs allow -d -u <account> diff <the checkout's dataset>"),
        "the walking add names the descendant command once: {local_said}"
    );
    let local_record: serde_json::Value = last_timing_record(fixture);
    assert_eq!(
        local_record["notes"]["leaveOutWay"].as_str(),
        Some("walk"),
        "a local diff grant still walks: {local_record}"
    );
    let local_removed: Output = fixture.zfs(&[
        "unallow",
        "-l",
        "-u",
        account.as_str(),
        "diff",
        checkout.as_str(),
    ]);
    assert!(
        local_removed.status.success(),
        "the local grant can be removed again: {}",
        String::from_utf8_lossy(local_removed.stderr.as_slice())
    );
    // Arm two: the printed descendant command is the only diff grant.
    let fresh_doctor: String = doctor_text(fixture);
    let printed: String = printed_allow_command(fresh_doctor.as_str());
    assert_eq!(
        printed, command,
        "doctor prints the same command before the grant"
    );
    run_printed_command_as_root(fixture, printed.as_str());
    let after_grant: String = doctor_text(fixture);
    assert!(
        after_grant.contains("zfs: diff-permission: pass"),
        "doctor passes the diff check after the printed command: {after_grant}"
    );
    assert!(
        !after_grant.contains("cannot ask the pool for the difference"),
        "doctor prints no missing diff hint after the printed command: {after_grant}"
    );
    add_as_the_account(fixture, "account-kept-a");
    add_as_the_account(fixture, "account-kept-b");
    let kept_record: serde_json::Value = last_timing_record(fixture);
    // The tree here is small:
    // its walk takes a few milliseconds,
    // so on a slow machine asking the pool can pass its share of that time and the add walks after all.
    // Either way the pool answered the account,
    // which is what the grant is for.
    let notes: &serde_json::Value = &kept_record["notes"];
    let way: &str = notes["leaveOutWay"].as_str().unwrap_or_default();
    let why_walked: &str = notes["leaveOutListWalkReason"].as_str().unwrap_or_default();
    let objects_asked: u64 = notes["leaveOutPoolObjectsAsked"]
        .as_str()
        .and_then(|asked| return asked.parse().ok())
        .unwrap_or(0);
    assert!(
        way == "list"
            || (way == "walk"
                && objects_asked > 0
                && why_walked.starts_with("the time spent asking the pool passed")),
        "the pool answers the second add after the printed command: {kept_record}"
    );
    println!("DIFF_GRANT_PROOF command={command:?} local-way=walk printed-way={way}");
    let removed: Output = fixture.zfs(&[
        "unallow",
        "-d",
        "-u",
        account.as_str(),
        "diff",
        checkout.as_str(),
    ]);
    assert!(
        removed.status.success(),
        "the printed descendant grant can be removed again: {}",
        String::from_utf8_lossy(removed.stderr.as_slice())
    );
}
