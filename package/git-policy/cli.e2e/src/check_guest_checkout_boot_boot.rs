//! What:
//!  The boot plan arms:
//!  install,
//!  clone,
//!  reboot,
//!  read the boot and the three failing-provider boots.
//! Why:
//!  Each failing provider is restored before the next is broken and a reading judges its own boot markers.

/// Import the two boot questions the clone step and the reboot step call.
/// What:
///     `a_managed_clone_stands` asks the guest whether the clone container's slot dataset exists;
///     `answer_of_the_boot` reads the boot id before a reboot,
///     sends the request,
///     waits for a different boot id and prints the `STEP19-REBOOT` lines.
/// Why:
///     A healthy boot reading asks whether a managed clone stands before it is pulled,
///     and the reboot step is the answer-of-the-boot call itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aManagedCloneStands, answerOfTheBoot } from './boot-answer.ts';
/// ```
use crate::check_guest_checkout_boot_boot_answer::{
    a_managed_clone_stands,
    answer_of_the_boot,
};
/// Import the boot arm's shared export list and failing-provider scripts.
/// What:
///     `boot_environment(hostname, names_the_slot)` returns the export lines every boot phase writes,
///     adding `CLI_GIT_ZFS_STEP19_SLOT` only when a clone is expected;
///     `FAILING_PROVIDER_NAMES` is the three providers in their break order (`import`,
///     `key`,
///     `checkout-mount`);
///     `failing_half(lines, header)` wraps one provider's lines in a script with the guest's OpenZFS paths and the half's header;
///     `failing_provider(name)` answers the break and restore line lists of one provider.
/// Why:
///     Each boot phase exports the same fixture environment,
///     and the failing boots break one provider,
///     reboot,
///     read the failure,
///     restore that provider and move to the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bootEnvironment, failingHalf, failingProvider, failingProviderNames } from './boot-the-boot-steps.ts';
/// ```
use crate::check_guest_checkout_boot_boot_scripts::{
    FAILING_PROVIDER_NAMES,
    boot_environment,
    failing_half,
    failing_provider,
};
/// Import the boot arm's time bound,
/// test name and expected marker lines.
/// What:
///     `ARM_TIMEOUT_MILLISECONDS` is the 900-second bound one boot-phase guest test may take;
///     `REBOOT_TEST` is the exact guest test name the install,
///     clone,
///     remove and read phases run;
///     `EXPECTED_HEALTHY_BOOT_MARKERS` and `EXPECTED_FAILED_BOOT_MARKERS` are the marker lines a healthy and a failed boot reading must print;
///     `owned_markers` copies a borrowed static marker list into the owned strings `require_markers` takes.
/// Why:
///     Each phase runs that one boot test with a phase variable and then judges its pulled log against the captured markers of what the boot was expected to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armTimeoutMilliseconds, expectedFailedBootMarkers, expectedHealthyBootMarkers, rebootTest } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    ARM_TIMEOUT_MILLISECONDS,
    EXPECTED_FAILED_BOOT_MARKERS,
    EXPECTED_HEALTHY_BOOT_MARKERS,
    REBOOT_TEST,
    owned_markers,
};
/// Import the shared handle of one checkout boot guest run.
/// What:
///     `CheckoutBootGuest` holds the runner,
///     the resolved backend target,
///     the chosen guest name and log folder,
///     the prepared-folder state,
///     the package root and the reporter.
/// Why:
///     Every boot phase here runs its guest test or script through the one handle the driver passed to the arm,
///     so each phase uses the same runner,
///     guest name and backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
/// Import the injectable program boundary every guest command runs through.
/// What:
///     `ProgramRunner` is the trait a guest runner implements to run one step with both streams in its log,
///     run a quiet step and run a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     Every boot phase is generic in `Runner: ProgramRunner` so tests pass a recording stand-in and run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared pulled-log marker check.
/// What:
///     `require_markers` answers a `GuestScriptRefusal` naming the first captured marker a log lacks,
///     the log's subject and the reason a missing marker matters,
///     and passes when every marker appears somewhere in the text.
/// Why:
///     A guest test that skipped exits zero,
///     so `read_the_boot` proves the reading happened by requiring the markers the TypeScript arm required.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireMarkers } from '../../bin/mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     Every boot phase answers `Result<_, GuestScriptRefusal>`,
///     so a failed pull or a boot whose markers are missing reaches the caller with the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('the pulled failed boot log lacks ...; the reading after the reboot did not reach the state it is named for');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Write every file of the plan and enable its units.
pub fn install_the_plan<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let hostname: String = guest
        .target
        .words
        .hostname_of(guest.chosen.name.as_str());
    let mut environment: Vec<String> = boot_environment(hostname.as_str(), false);
    environment.push(String::from("export CLI_GIT_ZFS_STEP19_PHASE=install"));
    return guest.run_one_guest_test(
        REBOOT_TEST,
        environment.as_slice(),
        "guest-step19-boot-install.log",
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// Make one managed clone with durable intent at its slot.
pub fn make_the_clone<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let hostname: String = guest
        .target
        .words
        .hostname_of(guest.chosen.name.as_str());
    let mut environment: Vec<String> = boot_environment(hostname.as_str(), true);
    environment.push(String::from("export CLI_GIT_ZFS_STEP19_PHASE=clone"));
    return guest.run_one_guest_test(
        REBOOT_TEST,
        environment.as_slice(),
        "guest-step19-boot-clone.log",
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// Leave the plan's files and take its units out of the boot.
pub fn remove_the_plan<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<String, GuestScriptRefusal> {
    let hostname: String = guest
        .target
        .words
        .hostname_of(guest.chosen.name.as_str());
    let mut environment: Vec<String> = boot_environment(hostname.as_str(), false);
    environment.push(String::from("export CLI_GIT_ZFS_STEP19_PHASE=remove"));
    return guest.run_one_guest_test(
        REBOOT_TEST,
        environment.as_slice(),
        "guest-step19-boot-remove.log",
        ARM_TIMEOUT_MILLISECONDS,
    );
}

/// Ask the guest to reboot and prove the boot id changed.
pub fn reboot_the_guest<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<(), GuestScriptRefusal> {
    return answer_of_the_boot(guest);
}

/// Read what the boot did with the plan and judge its markers.
pub fn read_the_boot<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
    expect: &str,
) -> Result<String, GuestScriptRefusal> {
    let log: String = format!("guest-step19-boot-read-{expect}.log");
    let clone_stands: bool = if expect == "healthy" {
        a_managed_clone_stands(guest)?
    } else {
        false
    };
    let hostname: String = guest
        .target
        .words
        .hostname_of(guest.chosen.name.as_str());
    let mut environment: Vec<String> =
        boot_environment(hostname.as_str(), clone_stands);
    environment.push(String::from("export CLI_GIT_ZFS_STEP19_PHASE=read"));
    environment.push(format!("export CLI_GIT_ZFS_STEP19_BOOT_EXPECT={expect}"));
    let pulled: String = guest.run_one_guest_test(
        REBOOT_TEST,
        environment.as_slice(),
        log.as_str(),
        600_000,
    )?;
    let markers: Vec<String> = if expect == "healthy" {
        let mut list: Vec<String> = owned_markers(EXPECTED_HEALTHY_BOOT_MARKERS);
        if !clone_stands {
            list.retain(|marker| return marker != "STEP19-BOOT clone-attached=");
        }
        list
    } else {
        owned_markers(EXPECTED_FAILED_BOOT_MARKERS)
    };
    require_markers(
        pulled.as_str(),
        markers.as_slice(),
        format!("the pulled {expect} boot log").as_str(),
        "the reading after the reboot did not reach the state it is named for",
    )?;
    return Ok(pulled);
}

/// Break one provider,
/// reboot,
/// read,
/// restore,
/// then the next one.
pub fn the_failing_boots<Runner: ProgramRunner>(
    guest: &mut CheckoutBootGuest<'_, Runner>,
) -> Result<Vec<String>, GuestScriptRefusal> {
    let mut said: Vec<String> = Vec::new();
    for name in FAILING_PROVIDER_NAMES {
        let (breaks, restores) = failing_provider(name);
        let broke: String = guest.guest(
            failing_half(breaks.as_slice(), format!("break-{name}").as_str()).as_str(),
            format!("guest-step19-break-{name}.log").as_str(),
            300_000,
        )?;
        reboot_the_guest(guest)?;
        let read: String = read_the_boot(guest, "failed")?;
        let restored: String = guest.guest(
            failing_half(
                restores.as_slice(),
                format!("restore-{name}").as_str(),
            )
            .as_str(),
            format!("guest-step19-restore-{name}.log").as_str(),
            300_000,
        )?;
        said.push(broke);
        said.push(read);
        said.push(restored);
    }
    return Ok(said);
}
