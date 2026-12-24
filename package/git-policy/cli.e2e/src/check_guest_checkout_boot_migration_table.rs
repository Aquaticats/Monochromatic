//! What:
//!  The migration page's step table in its own order.
//! Why:
//!  Each step is one guest command with its section,
//!  optional markers and log,
//!  and the readings sit between the switch and the rollback.

/// Import the migration fixture names the step table's commands spell.
/// What:
///     `CHECKOUT_PATH` and `CHECKOUT_RECORD` are the original checkout mountpoint and its root-mode record;
///     `CONFIGURATION_PATH` is the handler configuration the migration rewrites;
///     `INSTALLED_PROGRAM` is the root-owned handler the route's files and units are written through;
///     `MIGRATION_CHECKOUT`,
///     `MIGRATION_CHECKOUT_DATASET`,
///     `MIGRATION_HOME_DATASET`,
///     `MIGRATION_NESTED` and `MIGRATION_POOL` are the migrated checkout,
///     its dataset,
///     the home dataset it starts on,
///     the nested dataset and the disposable pool;
///     `MIGRATION_SNAPSHOT_PREFIX` is the prefix of the backup snapshot's name.
/// Why:
///     The table's before-anything,
///     dataset,
///     copy,
///     switch,
///     root-files and rollback commands name those exact folders and datasets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutPath, checkoutRecord, configurationPath, installedProgram, migrationCheckout, migrationCheckoutDataset, migrationHomeDataset, migrationNested, migrationPool, migrationSnapshotPrefix } from './migration-layout-names.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    CHECKOUT_PATH,
    CHECKOUT_RECORD,
    CONFIGURATION_PATH,
    INSTALLED_PROGRAM,
    MIGRATION_CHECKOUT,
    MIGRATION_CHECKOUT_DATASET,
    MIGRATION_HOME_DATASET,
    MIGRATION_NESTED,
    MIGRATION_POOL,
    MIGRATION_SNAPSHOT_PREFIX,
};
/// Import the boot-plan save and restore the table runs before and after the migration.
/// What:
///     `save_boot_plan` answers the lines that protect the existing drop-in,
///     copy the config,
///     record and gate units into a backup folder and read the live propagation dependency;
///     `restore_boot_plan` answers the lines that put each file and the live dependency back and compare them.
/// Why:
///     The `before-anything` step saves the plan and the `roll-back` step restores it,
///     so the migration can be undone from the driven runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { restoreBootPlan, saveBootPlan } from './migration-boot-plan.ts';
/// ```
use crate::check_guest_checkout_boot_migration_boot_plan::{
    restore_boot_plan,
    save_boot_plan,
};
/// Import the builder of the doctor-report reading step.
/// What:
///     `doctor_report_step(fault)` answers the `MigrationStep` that runs the doctor after the migration and judges its
///     report,
///     with one planted fault when a fault word is given.
/// Why:
///     The step table puts that reading between the units step and the unmounted-entry reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { doctorReportStep } from './migration-doctor-report.ts';
/// ```
use crate::check_guest_checkout_boot_migration_doctor::doctor_report_step;
/// Import two commands of the migration layout.
/// What:
///     `require_loaded_checkout(checkout)` answers the lines that ask the manager which checkout the gate requires and
///     assert it is that path;
///     `the_nested_mount_path` builds the nested mountpoint inside the migrated checkout.
/// Why:
///     The before-anything,
///     units and rollback steps assert the manager still requires the checkout they expect,
///     and the nested-mount marker and inventory name the nested path it mounts at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireLoadedCheckout, theNestedMountPath } from './migration-layout.ts';
/// ```
use crate::check_guest_checkout_boot_migration_layout::{
    require_loaded_checkout,
    the_nested_mount_path,
};
/// Import the record of one named migration step.
/// What:
///     `MigrationStep` holds a step's name,
///     section heading,
///     command lines,
///     optional markers,
///     optional log name and optional timeout.
/// Why:
///     `migration_steps` builds the whole ordered table out of these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MigrationStep { name: string; section: string; commands: string[]; markers?: string[]; log?: string; timeoutMilliseconds?: number }
/// ```
use crate::check_guest_checkout_boot_migration_step::MigrationStep;
/// Import the checkout switch and rollback command builders.
/// What:
///     `the_checkout_switch_step` is the whole switch step with its two markers;
///     `restore_the_original` answers the commands that exchange the original directory back,
///     check the staged copy and the nested dataset and print the restored marker.
/// Why:
///     The step table places the switch step between the verification and the root-files step,
///     and chains the restore commands into its rollback step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { restoreTheOriginal, theCheckoutSwitchStep } from './migration-checkout-switch.ts';
/// ```
use crate::check_guest_checkout_boot_migration_switch::{
    restore_the_original,
    the_checkout_switch_step,
};
/// Import the builder of the unmounted covered-entry reading step.
/// What:
///     `unmounted_entry_step(fault)` answers the `MigrationStep` that unmounts the checkout,
///     runs the doctor's boot-protection check on the underlay,
///     and puts the mount back,
///     with the cleared-flag fault when it is named.
/// Why:
///     The step table puts that reading between the doctor report and the rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unmountedEntryStep } from './migration-unmounted-entry.ts';
/// ```
use crate::check_guest_checkout_boot_migration_unmounted::unmounted_entry_step;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `migration_steps` answers `Result<Vec<MigrationStep>, GuestScriptRefusal>`,
///     so an unknown doctor or unmounted fault word refuses the whole table before any command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("'no-such-fault' names no fault this reading can plant; it plants ...");
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Milliseconds one migration step may take.
pub const MIGRATION_STEP_TIMEOUT_MILLISECONDS: i64 = 900_000;

/// What:
///     `fn the_nested_mount_marker() -> String` builds the one marker line the before-anything step must print:
///     `STEP19-MIGRATION nested-mount=<dataset> at=<path> type=zfs`.
/// Why:
///     The marker names the nested dataset and the mountpoint inside the migrated checkout,
///     so a green step proves the nested mount was asked about at the right place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNestedMountMarker(): string { return `STEP19-MIGRATION nested-mount=${migrationNested} at=${theNestedMountPath()} type=zfs`; }
/// ```
fn the_nested_mount_marker() -> String {
    return format!(
        "STEP19-MIGRATION nested-mount={MIGRATION_NESTED} at={} type=zfs",
        the_nested_mount_path()
    );
}

/// What:
///     `fn require_the_nested_mount_inventory() -> Vec<String>` answers the shell lines that mount `MIGRATION_NESTED`,
///     write the host's JSON mount table and require exactly that one zfs mount under the checkout,
///     then unmount it and require no mount under the checkout.
/// Why:
///     The migrated checkout must see one nested dataset mounted at its own mountpoint and nothing else beneath it;
///     the `jq` assertions refuse with a nonzero status when the table differs,
///     so the before-anything step fails before anything is migrated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireTheNestedMountInventory(): string[] { /* zfs mount; findmnt --json; jq asserts one nested zfs mount; unmount; assert none */ }
/// ```
fn require_the_nested_mount_inventory() -> Vec<String> {
    let nested_mount: String = the_nested_mount_path();
    let select: &str =
        "[.filesystems[] | select(.target == $root or (.target | startswith($root + \"/\")))]";
    return vec![
        format!("zfs mount {MIGRATION_NESTED}"),
        String::from(
            "findmnt --list --json --output TARGET,SOURCE,FSTYPE > /root/step19-migration-mount-table.json",
        ),
        format!(
            "jq --arg root {MIGRATION_CHECKOUT} '{select}' /root/step19-migration-mount-table.json > /root/step19-migration-nested-mounts.json"
        ),
        String::from("cat /root/step19-migration-nested-mounts.json"),
        format!(
            "jq --exit-status --arg target {nested_mount} --arg source {MIGRATION_NESTED} 'length == 1 and .[0].target == $target and .[0].source == $source and .[0].fstype == \"zfs\"' /root/step19-migration-nested-mounts.json"
        ),
        format!(
            "jq --exit-status --arg root {nested_mount}x '[.[] | select(.target == $root or (.target | startswith($root + \"/\")))] | length == 0' /root/step19-migration-nested-mounts.json"
        ),
        format!("zfs unmount {MIGRATION_NESTED}"),
        String::from(
            "findmnt --list --json --output TARGET,SOURCE,FSTYPE > /root/step19-migration-mount-table.json",
        ),
        format!(
            "jq --exit-status --arg root {MIGRATION_CHECKOUT} '{select} | length == 0' /root/step19-migration-mount-table.json"
        ),
        format!("echo \"{}\"", the_nested_mount_marker()),
    ];
}

/// The migration steps in the page's own order for the named faults.
pub fn migration_steps(
    doctor_fault: Option<&str>,
    unmounted_fault: &str,
) -> Result<Vec<MigrationStep>, GuestScriptRefusal> {
    let write_configuration: String = format!(
        "printf '{{\\n  \"cloneMounts\": {{\\n    \"checkout\": \"{MIGRATION_CHECKOUT}\",\\n    \"checkoutDataset\": \"{MIGRATION_CHECKOUT_DATASET}\",\\n    \"parent\": \"{MIGRATION_HOME_DATASET}/monochromatic-git-worktree-clone-datasets\"\\n  }}\\n}}\\n' > {CONFIGURATION_PATH}"
    );
    let write_units: String = format!(
        "{INSTALLED_PROGRAM} monochromatic-git-policy-cli zfs-root write-boot-units --checkout {MIGRATION_CHECKOUT} --replace"
    );
    let nested_marker: String = the_nested_mount_marker();
    let mut before_anything: Vec<String> = require_loaded_checkout(CHECKOUT_PATH);
    before_anything.extend(save_boot_plan());
    before_anything.extend([
        String::from("if ! command -v jq >/dev/null || ! command -v lsof >/dev/null || ! command -v rsync >/dev/null; then"),
        String::from("  apt-get --option Acquire::Retries=2 --yes install jq lsof rsync > /root/step19-migration-packages.log 2>&1"),
        String::from("fi"),
        String::from("status=0"),
        format!("holders=$(lsof +D \"{MIGRATION_CHECKOUT}\" 2>&1) || status=$?"),
        String::from("printf '%s\\n' \"$holders\""),
        String::from("test \"$status\" = 1"),
        String::from("test -z \"$holders\""),
        String::from("echo \"STEP19-MIGRATION no-holder\""),
        format!("git -C {MIGRATION_CHECKOUT} worktree list --porcelain"),
    ]);
    before_anything.extend(require_the_nested_mount_inventory());
    before_anything.extend([
        format!("zfs list -H -o name,mountpoint,used,avail -r {MIGRATION_HOME_DATASET}"),
        format!(
            "du --one-file-system --summarize --apparent-size --block-size=1 {MIGRATION_CHECKOUT}"
        ),
    ]);
    let mut verified: Vec<String> = vec![
        String::from("echo \"STEP19-MIGRATION registration-names-the-source-path=true\""),
        String::from("echo \"STEP19-MIGRATION verified=status-worktrees-and-fsck\""),
    ];
    verified.shrink_to_fit();
    let mut steps: Vec<MigrationStep> = vec![
        MigrationStep {
            name: String::from("before-anything"),
            section: String::from("Before anything"),
            commands: before_anything,
            markers: Some(vec![nested_marker]),
            log: None,
            timeout_milliseconds: None,
        },
        MigrationStep {
            name: String::from("backup"),
            section: String::from("Before anything"),
            commands: vec![
                format!("zfs snapshot \"{MIGRATION_HOME_DATASET}@{MIGRATION_SNAPSHOT_PREFIX}$(date --iso-8601=date)\""),
                format!("zfs list -H -o name,used,refer -t snapshot -r {MIGRATION_HOME_DATASET}"),
                format!("zfs list -H -o name,avail {MIGRATION_HOME_DATASET}"),
            ],
            markers: None,
            log: None,
            timeout_milliseconds: None,
        },
        MigrationStep {
            name: String::from("create-the-datasets"),
            section: String::from("Create the two datasets"),
            commands: vec![
                format!("zfs create -o canmount=noauto -o mountpoint=/mnt/checkout-migration -o snapdir=disabled {MIGRATION_CHECKOUT_DATASET}"),
                format!("zfs mount {MIGRATION_CHECKOUT_DATASET}"),
                format!("zfs create -o mountpoint=legacy -o canmount=off -o setuid=off -o devices=off -o snapdir=disabled {MIGRATION_HOME_DATASET}/monochromatic-git-worktree-clone-datasets"),
                format!("zfs get -H -o property,value,source snapdir {MIGRATION_CHECKOUT_DATASET} {MIGRATION_HOME_DATASET}/monochromatic-git-worktree-clone-datasets"),
            ],
            markers: None,
            log: None,
            timeout_milliseconds: None,
        },
        MigrationStep {
            name: String::from("copy-the-checkout"),
            section: String::from("Copy the checkout"),
            commands: vec![
                format!("rsync --archive --hard-links --acls --xattrs --numeric-ids --one-file-system --sparse {MIGRATION_CHECKOUT}/ /mnt/checkout-migration/"),
                String::from("test ! -e /mnt/checkout-migration/package/vm-builder-output/cli-output.txt"),
                format!("zfs list -H -o name,mounted -r {MIGRATION_HOME_DATASET}"),
            ],
            markers: None,
            log: None,
            timeout_milliseconds: None,
        },
        MigrationStep {
            name: String::from("verify-before-the-switch"),
            section: String::from("Verify before the switch"),
            commands: vec![
                format!("rsync --archive --hard-links --acls --xattrs --numeric-ids --one-file-system --sparse --dry-run --checksum --itemize-changes --delete {MIGRATION_CHECKOUT}/ /mnt/checkout-migration/ > /root/step19-migration-differences.txt"),
                String::from("test ! -s /root/step19-migration-differences.txt"),
                format!("git --no-optional-locks -C {MIGRATION_CHECKOUT} status --porcelain=v1 --untracked-files=all --ignored=matching > /root/step19-migration-source-status.txt"),
                String::from("git --no-optional-locks -C /mnt/checkout-migration status --porcelain=v1 --untracked-files=all --ignored=matching > /root/step19-migration-copy-status.txt"),
                String::from("diff --unified /root/step19-migration-source-status.txt /root/step19-migration-copy-status.txt"),
                String::from("git -C /mnt/checkout-migration fsck --no-progress --connectivity-only"),
                format!("git -C {MIGRATION_CHECKOUT} worktree list --porcelain > /root/step19-migration-source-worktrees.txt"),
                String::from("git -C /mnt/checkout-migration worktree list --porcelain > /root/step19-migration-copy-worktrees.txt"),
                format!("sed '1s|^worktree /mnt/checkout-migration$|worktree {MIGRATION_CHECKOUT}|' /root/step19-migration-copy-worktrees.txt > /root/step19-renamed-worktrees.txt"),
                String::from("diff --unified /root/step19-migration-source-worktrees.txt /root/step19-renamed-worktrees.txt"),
                format!("cmp {MIGRATION_CHECKOUT}/.claude/worktrees/linked/.git /mnt/checkout-migration/.claude/worktrees/linked/.git"),
                format!("cmp {MIGRATION_CHECKOUT}/.git/worktrees/linked/gitdir /mnt/checkout-migration/.git/worktrees/linked/gitdir"),
            ]
            .into_iter()
            .chain(verified)
            .collect(),
            markers: None,
            log: None,
            timeout_milliseconds: None,
        },
        the_checkout_switch_step(),
        MigrationStep {
            name: String::from("the-route-s-root-owned-files"),
            section: String::from("Write the route's root-owned files"),
            commands: vec![
                String::from("mkdir --parents /etc/monochromatic-git-policy-cli"),
                write_configuration,
                format!("chmod 0644 {CONFIGURATION_PATH}"),
                format!("chown root:root {CONFIGURATION_PATH}"),
                format!("rm --force {CHECKOUT_RECORD}"),
                format!("{INSTALLED_PROGRAM} monochromatic-git-policy-cli zfs-root record-checkout --checkout {MIGRATION_CHECKOUT}"),
                format!("cat {CHECKOUT_RECORD}"),
                format!("test \"$(zfs get -H -o value canmount {MIGRATION_NESTED})\" = noauto"),
                format!("zfs get -H -o property,value canmount,mountpoint {MIGRATION_NESTED}"),
                String::from("echo \"STEP19-MIGRATION root-files=written\""),
            ],
            markers: None,
            log: None,
            timeout_milliseconds: None,
        },
        MigrationStep {
            name: String::from("read-what-the-manager-loaded"),
            section: String::from("Write the units"),
            commands: vec![
                write_units,
                String::from("systemctl daemon-reload"),
            ]
            .into_iter()
            .chain(require_loaded_checkout(MIGRATION_CHECKOUT))
            .chain([
                String::from("systemctl show --property=TimeoutStartUSec,TimeoutStopUSec,DropInPaths,CanReload reconcile-git-worktree-clone-mounts.service"),
                String::from("systemd-analyze verify /etc/systemd/system/reconcile-git-worktree-clone-mounts.service"),
                String::from("echo \"STEP19-MIGRATION units=read-back\""),
            ])
            .collect(),
            markers: None,
            log: None,
            timeout_milliseconds: None,
        },
        doctor_report_step(doctor_fault)?,
        unmounted_entry_step(unmounted_fault)?,
        MigrationStep {
            name: String::from("roll-back"),
            section: String::from("Roll back, if a check fails"),
            commands: restore_boot_plan()
                .into_iter()
                .chain(require_loaded_checkout(CHECKOUT_PATH))
                .chain(restore_the_original())
                .chain([
                    format!("zfs list -H -o name -r {MIGRATION_POOL}"),
                ])
                .chain(require_loaded_checkout(CHECKOUT_PATH))
                .chain([String::from("echo \"STEP19-MIGRATION rolled-back=yes\"")])
                .collect(),
            markers: Some(vec![
                String::from("STEP19-MIGRATION restored=original-and-linked-worktree preserved=copy-and-nested-dataset"),
                String::from("STEP19-MIGRATION rolled-back=yes"),
            ]),
            log: None,
            timeout_milliseconds: None,
        },
    ];
    steps.shrink_to_fit();
    return Ok(steps);
}
