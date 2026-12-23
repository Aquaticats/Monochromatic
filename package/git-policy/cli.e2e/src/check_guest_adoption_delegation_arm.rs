//! What:
//!  Answers whether the design's delegated grants let an account give a dataset
//!  the checkout's leaf name a row in the host's mount table.
//! Why:
//!  This is the delegation arm of the adoption guest driver,
//!  in its fixed attempt order and judged by the delegation markers.

/// Import the resolved adoption guest target.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the words the delegation script reads.
/// Why:
///     the delegation arm runs its script through the target's backend and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the one-shot guest script runner this arm uses.
///
/// What:
///     `guest_script` runs a guest script through `mvm exec` and answers its host log;
///     its sibling `detached_step` would start a script that outlives the command and needs a shared folder.
/// Why:
///     the delegation attempts finish inside one bounded command and need no shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestScript } from './check-guest-adoption-detached.ts';
/// ```
use crate::check_guest_adoption_detached::guest_script;
/// Import the delegation arm's fixture constants and markers.
///
/// What:
///     `ARM_TIMEOUT_MILLISECONDS` bounds the arm,
///     `DELEGATION_ACCOUNT` is the account the design delegates to,
///     `DELEGATION_CHECKOUT` the checkout the arm mounts,
///     `DELEGATION_IMAGE` and `DELEGATION_POOL` its pool and image,
///     `OPEN_ZFS_PATH`,
///     `OPEN_ZFS_LIBRARY` and `OPEN_ZFS_SBIN` the OpenZFS userspace paths,
///     and `expected_delegation_markers` the lines the arm log must hold;
///     their sibling literals here would drift from the adoption fixture.
/// Why:
///     the delegation script reads those paths and is judged by those markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   ARM_TIMEOUT_MILLISECONDS, DELEGATION_ACCOUNT, DELEGATION_CHECKOUT, DELEGATION_IMAGE,
///   DELEGATION_POOL, OPEN_ZFS_LIBRARY, OPEN_ZFS_PATH, OPEN_ZFS_SBIN, expectedDelegationMarkers,
/// } from './check-guest-adoption-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    DELEGATION_ACCOUNT,
    DELEGATION_CHECKOUT,
    DELEGATION_IMAGE,
    DELEGATION_POOL,
    OPEN_ZFS_LIBRARY,
    OPEN_ZFS_PATH,
    OPEN_ZFS_SBIN,
    expected_delegation_markers,
};
/// Import the injectable process boundary the guest commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the arm untestable without a guest.
/// Why:
///     the arm's guest script runs through the passed runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the check that refuses a log lacking an expected line.
///
/// What:
///     `require_markers` refuses a log that misses an expected line;
///     its sibling a substring search anywhere in the log would accept a marker in the wrong place.
/// Why:
///     the pulled delegation log must prove every attempt ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireMarkers } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     the arm's guest script reads the guest name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the refusal type this arm answers on a failed step or a bad log.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     the arm's errors leave this function in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// The log the delegation arm writes inside the run's log folder.
pub const DELEGATION_LOG: &str = "guest-delegation.log";

/// Run the delegation attempts and refuse a log that does not prove them.
pub fn delegation<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<String, GuestScriptRefusal> {
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        format!("ACCOUNT={DELEGATION_ACCOUNT}"),
        format!("POOL={DELEGATION_POOL}"),
        format!("IMAGE={DELEGATION_IMAGE}"),
        String::from("IMAGE_SECOND=/var/lib/git-policy-cli-delegation-second.img"),
        String::from("POOL_SECOND=\"$POOL-second\""),
        format!("CHECKOUT={DELEGATION_CHECKOUT}"),
        String::from("HOME_DS=\"$POOL/ROOT/cos/home\""),
        String::from("CHECKOUT_DS=\"$HOME_DS/monochromatic-git-checkout\""),
        String::from("CONTAINER=\"$HOME_DS/monochromatic-git-worktree-clone-datasets\""),
        format!(
            "as_account() {{ runuser -u \"$ACCOUNT\" -- env LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY} {OPEN_ZFS_SBIN}/zfs \"$@\"; }}"
        ),
        String::from("as_account_ls() { runuser -u \"$ACCOUNT\" -- ls -a \"$1\"; }"),
        format!(
            "as_account_zpool() {{ runuser -u \"$ACCOUNT\" -- env LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY} {OPEN_ZFS_SBIN}/zpool \"$@\"; }}"
        ),
        String::from(
            r#"rows() { findmnt --noheadings --output TARGET,SOURCE --type zfs | grep --fixed-strings monochromatic-git | sort | tr "\n" ";"; }"#,
        ),
        String::from("say() { echo \"DELEGATION $1=$2 rows=$(rows)\"; }"),
        String::from("zpool destroy -f \"$POOL\" > /dev/null 2>&1 || true"),
        String::from("rm --force \"$IMAGE\""),
        String::from("truncate --size 512M \"$IMAGE\""),
        String::from("zpool create -f -O mountpoint=none \"$POOL\" \"$IMAGE\""),
        String::from("zfs create -o mountpoint=none \"$POOL/ROOT\""),
        String::from("zfs create -o mountpoint=none \"$POOL/ROOT/cos\""),
        String::from("zfs create -o mountpoint=none \"$HOME_DS\""),
        String::from("zfs create -o mountpoint=\"$CHECKOUT\" \"$CHECKOUT_DS\""),
        String::from("mount --make-private \"$CHECKOUT\""),
        String::from(
            "zfs create -o mountpoint=legacy -o canmount=off -o setuid=off -o devices=off \"$CONTAINER\"",
        ),
        String::from("zfs allow -l -u \"$ACCOUNT\" snapshot \"$CHECKOUT_DS\""),
        String::from("zfs allow -d -u \"$ACCOUNT\" clone,destroy,mount \"$CHECKOUT_DS\""),
        String::from("zfs allow -l -u \"$ACCOUNT\" create,mount \"$CONTAINER\""),
        String::from("zfs allow -d -u \"$ACCOUNT\" mount,destroy,userprop \"$CONTAINER\""),
        String::from(
            "echo \"DELEGATION grants:\"; zfs allow \"$CHECKOUT_DS\"; zfs allow \"$CONTAINER\"",
        ),
        String::from(
            "if as_account create \"$CONTAINER/plain\" > /root/delegation-create.log 2>&1; then say create-under-container allowed; else say create-under-container refused; sed \"s/^/  /\" /root/delegation-create.log; fi",
        ),
        String::from(
            "if as_account create -o mountpoint=/var/lib/account-second \"$CONTAINER/monochromatic-git-checkout\" > /root/delegation-create-mountpoint.log 2>&1; then say create-with-mountpoint allowed; else say create-with-mountpoint refused; sed \"s/^/  /\" /root/delegation-create-mountpoint.log; fi",
        ),
        String::from(
            "if as_account snapshot \"$CHECKOUT_DS@account-origin\" > /root/delegation-snapshot.log 2>&1; then say snapshot-of-checkout allowed; else say snapshot-of-checkout refused; sed \"s/^/  /\" /root/delegation-snapshot.log; fi",
        ),
        String::from(
            "if as_account clone \"$CHECKOUT_DS@account-origin\" \"$CONTAINER/monochromatic-git-checkout\" > /root/delegation-clone.log 2>&1; then say clone-named-the-leaf allowed; else say clone-named-the-leaf refused; sed \"s/^/  /\" /root/delegation-clone.log; fi",
        ),
        String::from(
            "zfs get -H -o property,value mountpoint,canmount,origin \"$CONTAINER/monochromatic-git-checkout\" 2>/dev/null || true",
        ),
        String::from(
            "if as_account rename \"$CONTAINER/plain\" \"$CONTAINER/monochromatic-git-checkout-second\" > /root/delegation-rename.log 2>&1; then say rename-onto-the-leaf allowed; else say rename-onto-the-leaf refused; sed \"s/^/  /\" /root/delegation-rename.log; fi",
        ),
        String::from(
            "if as_account mount \"$CONTAINER/monochromatic-git-checkout\" > /root/delegation-mount.log 2>&1; then say mount-as-account allowed; else say mount-as-account refused; sed \"s/^/  /\" /root/delegation-mount.log; fi",
        ),
        String::from(
            "if as_account set mountpoint=/var/lib/account-third \"$CONTAINER/monochromatic-git-checkout\" > /root/delegation-set-mountpoint.log 2>&1; then say set-mountpoint-as-account allowed; else say set-mountpoint-as-account refused; sed \"s/^/  /\" /root/delegation-set-mountpoint.log; fi",
        ),
        String::from(
            "if as_account set canmount=on \"$CONTAINER/monochromatic-git-checkout\" > /root/delegation-set-canmount.log 2>&1; then say set-canmount-as-account allowed; else say set-canmount-as-account refused; sed \"s/^/  /\" /root/delegation-set-canmount.log; fi",
        ),
        String::from("rm --force \"$IMAGE_SECOND\""),
        String::from("truncate --size 256M \"$IMAGE_SECOND\""),
        String::from("chmod 0666 \"$IMAGE_SECOND\""),
        String::from(
            "if as_account_zpool create -f \"$POOL_SECOND\" \"$IMAGE_SECOND\" > /root/delegation-pool.log 2>&1; then say create-pool-as-account allowed; else say create-pool-as-account refused; sed \"s/^/  /\" /root/delegation-pool.log; fi",
        ),
        String::from("zpool create -f -O mountpoint=none \"$POOL_SECOND\" \"$IMAGE_SECOND\""),
        String::from("zpool export \"$POOL_SECOND\""),
        String::from(
            "if as_account_zpool import -d /home \"$POOL_SECOND\" > /root/delegation-import.log 2>&1; then say import-pool-as-account allowed; else say import-pool-as-account refused; sed \"s/^/  /\" /root/delegation-import.log; fi",
        ),
        String::from("zpool import -d /home \"$POOL_SECOND\" || true"),
        String::from("zpool destroy -f \"$POOL_SECOND\" || true"),
        String::from("echo \"DELEGATION before-root-mount-a: $(rows)\""),
        String::from("zfs mount -a"),
        String::from(
            "if rows | grep --quiet --fixed-strings \"/var/lib/account\"; then say root-mount-a mounted-the-accounts; else say root-mount-a mounted-nothing-of-the-accounts; fi",
        ),
        String::from("zfs list -H -o name,mountpoint,canmount -r \"$POOL\" | sed \"s/^/  /\""),
        String::from("echo \"DELEGATION done\""),
    ];
    let attempts: String = lines.join("\n");
    let pulled: String = guest_script(
        runner,
        target,
        chosen,
        attempts.as_str(),
        DELEGATION_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    require_markers(
        pulled.as_str(),
        &expected_delegation_markers(),
        "the delegation log",
        "the guest ran the attempt without proving it",
    )?;
    return Ok(pulled);
}
