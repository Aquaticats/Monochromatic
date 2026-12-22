//! What:
//!  The boot plan arms:
//!  install,
//!  clone,
//!  reboot,
//!  read the boot and the three failing-provider boots.
//! Why:
//!  Each failing provider is restored before the next is broken and a reading
//!  judges its own boot markers.

use crate::check_guest_checkout_boot_boot_answer::{
    a_managed_clone_stands,
    answer_of_the_boot,
};
use crate::check_guest_checkout_boot_boot_scripts::{
    FAILING_PROVIDER_NAMES,
    boot_environment,
    failing_half,
    failing_provider,
};
use crate::check_guest_checkout_boot_constants::{
    ARM_TIMEOUT_MILLISECONDS,
    EXPECTED_FAILED_BOOT_MARKERS,
    EXPECTED_HEALTHY_BOOT_MARKERS,
    REBOOT_TEST,
    owned_markers,
};
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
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
