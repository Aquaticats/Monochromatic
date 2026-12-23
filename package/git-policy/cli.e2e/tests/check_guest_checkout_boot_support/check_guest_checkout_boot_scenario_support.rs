//! What:
//!  The inert capture scenario values and broad guest output.
//! Why:
//!  The recording runner replays the captured environment switches without
//!  starting Node,
//!  mvm or tar.

use serde_json::Value;
use std::collections::BTreeMap;

/// The guest output the capture stand-in printed for ordinary guest scripts.
pub const BROAD_GUEST_OUTPUT: &str = "\
STEP19-GUEST verified=/etc/systemd/system/reconcile-git-worktree-clone-mounts.service
STEP19-GUEST propagation-pair-offline-limit=
STEP19-GUEST verified=/etc/systemd/system/git-worktree-nested-output-mount.service
STEP19-GUEST gate-orders-and-bounds-read
STEP19-GUEST drop-ins-read
STEP19-GUEST nested-unit-orders-after-the-gate
STEP19-GUEST plan-written-parsed-and-removed
STEP19-UNDERLAY plain verdict=unprotected same-device-as-parent=true immutable=false attributes-reported=true
STEP19-UNDERLAY flagged verdict=protected same-device-as-parent=true immutable=true attributes-reported=true
STEP19-UNDERLAY mounted verdict=unprotected same-device-as-parent=false
STEP19-UNDERLAY unmounted-again verdict=protected
STEP19-UNDERLAY other-owner verdict=unprotected
STEP19-UNDERLAY rolled-back verdict=unprotected
STEP19-UNDERLAY done
SNAPDIR-INHERITANCE checkout=disabled local
SNAPDIR-INHERITANCE container=disabled local
SNAPDIR-INHERITANCE clone=disabled inherited-from=
SNAPDIR-INHERITANCE clone-hides-the-directory=true
SNAPDIR-INHERITANCE done
STEP19-BOOT healthy-boot read
STEP19-BOOT clone-attached=
STEP19-BOOT failed-boot read
STEP19-CHANGEOVER old=0.6.1-alpha.106 new=0.6.1-alpha.110
STEP19-CHANGEOVER before=private
STEP19-CHANGEOVER step1=root-copy-replaced
STEP19-CHANGEOVER step2=nonroot-refused units=one-changed
STEP19-CHANGEOVER step3=manager-reloaded
STEP19-CHANGEOVER step4=shared
STEP19-CHANGEOVER step5=add-remove-done
STEP19-CHANGEOVER step6=root-run-already-shared
STEP19-CHANGEOVER before-done
STEP19-CHANGEOVER step7=postboot-shared-dirty-intact
STEP19-CHANGEOVER step8=way-back-old-private
STEP19-CHANGEOVER restored=shared
STEP19-CHANGEOVER done
STEP19-MIGRATION-DOCTOR section=stands-under-the-marker
STEP19-MIGRATION-DOCTOR one-line-per-check=33
STEP19-MIGRATION-DOCTOR boot-setup-line=names-provider-bounds-files-and-datasets
STEP19-MIGRATION-DOCTOR boot-protection-line=finding-mount
STEP19-MIGRATION-DOCTOR boot-protection-checkout=/var/lib/zfs-step19-migration/Monochromatic
STEP19-MIGRATION-DOCTOR checkout-dataset=zfsstep19mig/ROOT/cos/home/monochromatic-git-checkout
STEP19-MIGRATION-DOCTOR exit-status=0
STEP19-MIGRATION nested-mount=zfsstep19mig/nosnap-vm-builder-output at=/var/lib/zfs-step19-migration/Monochromatic/package/vm-builder-output type=zfs
STEP19-MIGRATION unmounted-entry=pass-immutable-true checkout=/var/lib/zfs-step19-migration/Monochromatic
STEP19-MIGRATION empty-while-unmounted=/var/lib/zfs-step19-migration/Monochromatic
STEP19-MIGRATION unmounted-entry=left-as-found
STEP19-MIGRATION unmounted-entry=finding-immutable
STEP19-MIGRATION restored=original-and-linked-worktree preserved=copy-and-nested-dataset
STEP19-MIGRATION rolled-back=yes
STEP19-MIGRATION protected=yes
STEP19-MIGRATION switched=yes
STEP19-STOP scene=start
STEP19-STOP clone slot=one
STEP19-STOP clone slot=two
STEP19-STOP mounted slot=one
STEP19-STOP mounted slot=two
STEP19-STOP holder=started
STEP19-STOP readiness=published
STEP19-STOP journal=kept
STEP19-STOP scene=ready
STEP19-STOP read=start
STEP19-STOP stop-line=
STEP19-STOP readiness=withdrawn-by-the-stop
STEP19-STOP idle=unmounted
STEP19-STOP busy=held
STEP19-STOP counts=2-1-1-0
STEP19-STOP intent=unchanged
STEP19-STOP holder=named
STEP19-STOP holder=ended
STEP19-STOP read=done
ENCLOSED-UNIT arm=idle-copy worktree=gone clone=gone
REFUSED-REMOVAL arm=ended request=withdrawn worktree=mounted file=kept
REFUSED-REMOVAL arm=ended done
REFUSED-REMOVAL arm=killed request=refused worktree=mounted file=kept cancel=reversed
REFUSED-REMOVAL arm=killed done
BUILT-REMOVAL root-copy=answered unmount=reached clone=gone slot=unmounted
zfs_enclosed_unit_guest::zfs_enclosed_unit_guest
zfs_refused_removal_guest::zfs_refused_removal_guest_the_ended_command_leaves_the_worktree_mounted
zfs_refused_removal_guest::zfs_refused_removal_guest_the_killed_command_leaves_the_worktree_mounted
the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::guest_tests::the_plan_parses_and_reports_the_owner_s_order_in_a_guest
the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::guest_tests::reboot_tests::the_plan_the_setup_writes_orders_a_real_boot_in_a_guest
the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_verdict::guest_tests::the_verdict_reads_a_real_immutable_folder_in_a_guest
removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::sweep_one_clone::tests::an_account_owned_claim_is_answered_by_a_handler_of_another_user
";

/// Parse one case's environment object into ordered pairs.
pub fn environment_map(input: &Value) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    if let Some(members) = input["env"].as_object() {
        for (name, value) in members {
            environment.insert(
                name.clone(),
                value.as_str().unwrap_or_default().to_owned(),
            );
        }
    }
    return environment;
}
