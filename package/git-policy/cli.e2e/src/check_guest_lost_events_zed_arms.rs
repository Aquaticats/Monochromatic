//! What:
//!  The lost-event guest's fixture and its case scripts.
//! Why:
//!  The case markers,
//!  judge command and detached arm step are the durable oracle the driver judges against,
//!  and other tests reuse the script builders without starting a guest.

/// Import the resolved backend target record.
/// What:
///     `AdoptionGuestTarget` pairs a `GuestBackend` with the guest-name words and hostname rule.
/// Why:
///     `pull_arm_log` and `case_script` hand that target to the shared detached and script helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './adoption-guest-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the shared detached step and single guest script helpers.
/// What:
///     `detached_step` starts a long guest script detached and waits for its status line;
///     `guest_script` runs one bounded script in the guest and answers its log text.
/// Why:
///     `pull_arm_log` runs the cases script through the first and `case_script` runs the judge command through the
///     second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep, guestScript } from './detached-step.ts';
/// ```
use crate::check_guest_adoption_detached::{
    detached_step,
    guest_script,
};
/// Import the lost-event fixture names and marker list.
/// What:
///     `ARM_BOUND_MILLISECONDS` and `PULL_MARGIN_MILLISECONDS` are the case script's bound and the pull margin;
///     `ARM_LOG` is the log name the detached step writes;
///     `GUEST_VARIABLE` is the variable the judge reads;
///     `JUDGE_TEST` and `ZEDLET_TEST` are the two exact test names;
///     `OPEN_ZFS_PATH` and `POOL` are the guest's OpenZFS tool path and pool name;
///     and `expected_arm_markers` returns the case markers as owned strings.
/// Why:
///     The case script and the judge command export those exact names and run those tests,
///     and `pull_arm_log` requires the markers through that function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ARM_BOUND_MILLISECONDS, ARM_LOG, GUEST_VARIABLE, JUDGE_TEST, OPEN_ZFS_PATH, POOL, PULL_MARGIN_MILLISECONDS, ZEDLET_TEST, expectedArmMarkers } from './check-guest-lost-events-fixture.ts';
/// ```
use crate::check_guest_lost_events_fixture::{
    ARM_BOUND_MILLISECONDS,
    ARM_LOG,
    GUEST_VARIABLE,
    JUDGE_TEST,
    OPEN_ZFS_PATH,
    POOL,
    PULL_MARGIN_MILLISECONDS,
    ZEDLET_TEST,
    expected_arm_markers,
};
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     `pull_arm_log` and `case_script` are generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the milliseconds in one second.
/// What:
///     `MILLISECONDS_PER_SECOND` is 1,000,
///     the factor `case_script` multiplies its whole-second bound by to get the step's milliseconds.
/// Why:
///     The judge's bound is given in seconds,
///     while the guest step helper takes milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MILLISECONDS_PER_SECOND } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::MILLISECONDS_PER_SECOND;
/// Import the shared pulled-log marker check.
/// What:
///     `require_markers(text, markers, subject, because)` refuses with a sentence naming the first marker the log lacks,
///     its subject and the reason a missing marker matters.
/// Why:
///     `pull_arm_log` requires every case marker in the pulled log,
///     so an arm that printed none of them refuses instead of passing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireMarkers } from './mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     `pull_arm_log` and `case_script` take one to name their guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `pull_arm_log` and `case_script` answer `Result<String, GuestScriptRefusal>`,
///     so a refused script or missing marker keeps its class and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the pulled lost-event case log lacks ...; the guest ran the cases without performing one of them');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made.
/// Why:
///     `pull_arm_log` passes its caller's preparation state to the shared detached step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// The case script:
///  the fixture,
///  then one case per delivery the plan names.
pub fn cases_script() -> String {
    // The lines are joined with newlines and carry no trailing newline.
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        String::from("export LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib"),
        String::from("built=$(cat /opt/lost-events/binary)"),
        String::from(
            "case \"$built\" in /*) test -x \"$built\" ;; *) echo \"the test path must be absolute\" >&2; exit 1 ;; esac",
        ),
        format!(
            "\"$built\" --list --exact {ZEDLET_TEST} | grep --fixed-strings --line-regexp \"{ZEDLET_TEST}: test\""
        ),
        format!(
            "\"$built\" --list --exact {JUDGE_TEST} | grep --fixed-strings --line-regexp \"{JUDGE_TEST}: test\""
        ),
        String::from("INTENT=org.monochromatic:git-worktree-clone-mount-desired-state"),
        String::from("NUDGE=org.monochromatic:git-worktree-clone-mount-sweep-nonce"),
        String::from("zedlets=/etc/zfs/zed.d"),
        String::from(
            "if test -x /opt/openzfs-2.4.4/sbin/zed; then zedlets=/opt/openzfs-2.4.4/etc/zfs/zed.d; fi",
        ),
        String::from("test -d \"$zedlets\""),
        String::from("handler=$zedlets/history_event-mount_git_worktree_clone_datasets"),
        String::from(
            "for path in \"$handler\" /opt/lost-events/pool.img /opt/lost-events/zedlet /opt/lost-events/delivery.log /opt/lost-events/pass.log /run/git-worktree-clone-mount-results /run/git-worktree-clone-mount-sweeps; do",
        ),
        String::from(
            "  if test -e \"$path\" || test -L \"$path\"; then echo \"the fixture needs a clean guest, found $path\" >&2; exit 1; fi",
        ),
        String::from("done"),
        String::from("existing=$(zpool list -H -o name)"),
        String::from(
            "if test -n \"$existing\"; then echo \"the fixture needs an empty guest, found $existing\" >&2; exit 1; fi",
        ),
        String::from("systemctl start zfs-zed.service"),
        String::from("truncate --size 1G /opt/lost-events/pool.img"),
        format!("zpool create {POOL} /opt/lost-events/pool.img"),
        format!("zfs create {POOL}/clones"),
        format!("zfs create {POOL}/clones/one"),
        format!("zfs create {POOL}/elsewhere"),
        format!("printf '%s\\n' {POOL}/clones > /opt/lost-events/parent"),
        format!("guid=$(zfs get -H -p -o value guid {POOL}/clones/one)"),
        String::from("echo \"LOST-EVENT fixture-pool=$guid\""),
        String::from("systemctl stop zfs-zed.service"),
        // What: forget the pool's own setup events while nothing reads them.
        // Why:  a ZED that stopped before it had read them all is handed the rest at its next start, so the setup's
        //  `elsewhere` counted as a third dropped event, and the backlog's pass answered the caller of case 3.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await run('zpool', ['events', '-c']);
        // ```
        String::from("zpool events -c"),
        format!(
            "printf '#!/bin/sh\\nexec \"$(cat /opt/lost-events/binary)\" --exact {ZEDLET_TEST}\\n' > /opt/lost-events/zedlet"
        ),
        String::from("chmod 0755 /opt/lost-events/zedlet"),
        String::from("ln --symbolic --no-target-directory /opt/lost-events/zedlet \"$handler\""),
        String::from("systemctl start zfs-zed.service"),
        String::from(
            "echo \"LOST-EVENT zedlet-installed=$(systemctl is-active zfs-zed.service)\"",
        ),
        String::from("nonce() { od -An -tx1 -N16 /dev/urandom | tr -d \" \\n\"; }"),
        String::from(
            "passes() { if test -f /opt/lost-events/pass.log; then wc --lines < /opt/lost-events/pass.log; else echo 0; fi; }",
        ),
        String::from(
            "deliveries() { if test -f /opt/lost-events/delivery.log; then grep --count \"^end$\" /opt/lost-events/delivery.log || test \"$?\" -eq 1; else echo 0; fi; }",
        ),
        String::from(
            "wait_for_deliveries() { i=0; while test $i -lt 150; do if test \"$(deliveries)\" -ge \"$1\"; then return 0; fi; i=$((i+1)); sleep 0.2; done; echo \"the delivery did not arrive\" >&2; return 1; }",
        ),
        String::from(
            "wait_for_receipt() { i=0; while test $i -lt 150; do if grep --quiet --fixed-strings \"$1\" /run/git-worktree-clone-mount-results/* 2>/dev/null; then echo answered > \"$2\"; return 0; fi; i=$((i+1)); sleep 0.2; done; echo absent > \"$2\"; return 0; }",
        ),
        String::from(
            "request() { printf \"%s %s %s %s\\n\" \"$1\" \"$2\" \"$3\" \"$4\" > /opt/lost-events/request; }",
        ),
        String::from(
            "# 1. An event a ZED start replays: the intent is written while ZED is stopped, then ZED starts and delivers it.",
        ),
        String::from("systemctl stop zfs-zed.service"),
        String::from("sleep 1"),
        String::from("replayed=$(nonce)"),
        format!("request \"$replayed\" mount {POOL}/clones/one \"$guid\""),
        String::from("delivered=$(deliveries)"),
        format!("zfs set $INTENT=\"v1:$replayed:mount\" {POOL}/clones/one"),
        String::from("systemctl start zfs-zed.service"),
        String::from("wait_for_deliveries $((delivered + 1))"),
        String::from("wait_for_receipt \"$replayed\" /opt/lost-events/count-replay"),
        String::from("echo \"LOST-EVENT replay=$(cat /opt/lost-events/count-replay)\""),
        String::from(
            "# 2. A dropped event with nobody waiting: another dataset of the same pool changes, and no pass may run.",
        ),
        String::from("before=$(passes)"),
        String::from("delivered=$(deliveries)"),
        format!("zfs set $NUDGE=\"$(nonce)\" {POOL}/elsewhere"),
        String::from("wait_for_deliveries $((delivered + 1))"),
        String::from("after=$(passes)"),
        String::from(
            "if test \"$before\" = \"$after\"; then dropped_without=equal; else dropped_without=grew; fi",
        ),
        String::from("echo \"LOST-EVENT dropped-without-a-caller=$dropped_without\""),
        String::from(
            "# 3. The same drop with a live caller: a waiter polls for the clone's receipt while the other dataset changes.",
        ),
        String::from("waited=$(nonce)"),
        format!("request \"$waited\" mount {POOL}/clones/one \"$guid\""),
        String::from(
            "( i=0; while test $i -lt 60; do if grep --quiet --fixed-strings \"$waited\" /run/git-worktree-clone-mount-results/* 2>/dev/null; then echo receipt > /opt/lost-events/waiter; exit 0; fi; i=$((i+1)); sleep 0.2; done; echo no-receipt > /opt/lost-events/waiter ) &",
        ),
        String::from("waiter=$!"),
        String::from("delivered=$(deliveries)"),
        format!("zfs set $NUDGE=\"$(nonce)\" {POOL}/elsewhere"),
        String::from("wait_for_deliveries $((delivered + 1))"),
        String::from("wait $waiter"),
        String::from("echo \"LOST-EVENT dropped-with-a-caller=$(cat /opt/lost-events/waiter)\""),
        String::from("after_live=$(passes)"),
        String::from(
            "if test \"$before\" = \"$after_live\"; then echo equal > /opt/lost-events/passes-around-dropped; else echo grew > /opt/lost-events/passes-around-dropped; fi",
        ),
        String::from(
            "# 4. Zedlets run at once: two property changes in flight give ZED two deliveries to fork at once.",
        ),
        format!("request \"$(nonce)\" mount {POOL}/clones/one \"$guid\""),
        String::from("delivered=$(deliveries)"),
        format!("zfs set $NUDGE=\"$(nonce)\" {POOL}/clones/one &"),
        format!("zfs set $NUDGE=\"$(nonce)\" {POOL}/clones/one &"),
        String::from("wait"),
        String::from("wait_for_deliveries $((delivered + 2))"),
        String::from("echo \"LOST-EVENT overlap-deliveries=$(($(deliveries) - delivered))\""),
        String::from(
            "# 5. A stale receipt: an older nonce's receipt is on disk when a fresh request's event is delivered.",
        ),
        String::from("stale=$(nonce)"),
        format!("request \"$stale\" mount {POOL}/clones/one \"$guid\""),
        String::from("delivered=$(deliveries)"),
        format!("zfs set $NUDGE=\"$(nonce)\" {POOL}/clones/one"),
        String::from("wait_for_deliveries $((delivered + 1))"),
        String::from("wait_for_receipt \"$stale\" /opt/lost-events/stale-old"),
        String::from("test \"$(cat /opt/lost-events/stale-old)\" = answered"),
        String::from("fresh=$(nonce)"),
        format!("request \"$fresh\" mount {POOL}/clones/one \"$guid\""),
        String::from("delivered=$(deliveries)"),
        format!("zfs set $NUDGE=\"$(nonce)\" {POOL}/clones/one"),
        String::from("wait_for_deliveries $((delivered + 1))"),
        String::from("wait_for_receipt \"$fresh\" /opt/lost-events/stale-new"),
        String::from("test \"$(cat /opt/lost-events/stale-new)\" = answered"),
        String::from(
            "grep --fixed-strings \"$stale\" /run/git-worktree-clone-mount-results/* >/dev/null && exit 1 || test \"$?\" -eq 1",
        ),
        String::from("echo replaced > /opt/lost-events/stale"),
        String::from("echo \"LOST-EVENT stale-receipt=$(cat /opt/lost-events/stale)\""),
        String::from(
            "# 6. A pending unmount across a restart: the unmount is written while ZED is down and replayed when it starts.",
        ),
        String::from("systemctl stop zfs-zed.service"),
        String::from("sleep 1"),
        String::from("unmounting=$(nonce)"),
        format!("request \"$unmounting\" unmount {POOL}/clones/one \"$guid\""),
        String::from("delivered=$(deliveries)"),
        format!("zfs set $INTENT=\"v1:$unmounting:unmount\" {POOL}/clones/one"),
        String::from("systemctl start zfs-zed.service"),
        String::from("wait_for_deliveries $((delivered + 1))"),
        String::from("wait_for_receipt \"$unmounting\" /opt/lost-events/pending-unmount"),
        String::from(
            "echo \"LOST-EVENT pending-unmount=$(cat /opt/lost-events/pending-unmount)\"",
        ),
        String::from("echo \"LOST-EVENT cases-done\""),
        String::from("cat /opt/lost-events/delivery.log"),
    ];
    // The script text has newlines between lines and no final newline.
    return lines.join("\n");
}

/// The shell command that runs the judge,
/// which reads the deliveries and the receipts back.
pub fn judge_arguments() -> String {
    // The judge runs only in the guest its hostname names.
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        String::from("export LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib"),
        // A file in `/proc` reports size zero whatever it holds,
        // so the name itself is tested and not the file's size.
        String::from("test -n \"$(cat /proc/sys/kernel/hostname)\""),
        format!("export {GUEST_VARIABLE}=$(cat /proc/sys/kernel/hostname)"),
        String::from("built=$(cat /opt/lost-events/binary)"),
        format!("\"$built\" --exact {JUDGE_TEST} --nocapture"),
    ];
    return lines.join("\n");
}

/// Run the cases in the guest and pull the log they wrote.
pub fn pull_arm_log<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<String, GuestScriptRefusal> {
    // The cases script is the detached step's script text.
    let script: String = cases_script();
    // The detached step waits for the guest's status line and pulls its log.
    let pulled: String = detached_step(
        runner,
        prepared,
        target,
        chosen,
        script.as_str(),
        ARM_LOG,
        ARM_BOUND_MILLISECONDS,
        ARM_BOUND_MILLISECONDS + PULL_MARGIN_MILLISECONDS,
    )?;
    // Every case marker must be present or the run did not perform a case.
    require_markers(
        pulled.as_str(),
        &expected_arm_markers(),
        "the pulled lost-event case log",
        "the guest ran the cases without performing one of them",
    )?;
    return Ok(pulled);
}

/// Run one bounding shell script in the guest and answer what it printed.
pub fn case_script<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    seconds: i64,
) -> Result<String, GuestScriptRefusal> {
    // The host bound is the whole-second bound in milliseconds.
    let timeout_milliseconds: i64 = seconds * MILLISECONDS_PER_SECOND;
    return guest_script(
        runner,
        target,
        chosen,
        script,
        log,
        timeout_milliseconds,
    );
}

/// The lines a judge runs before its test,
/// run for real.
#[cfg(test)]
#[path = "check_guest_lost_events_judge_tests.rs"]
mod judge_tests;
