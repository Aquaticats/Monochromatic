//! What:
//!  Saving and restoring the boot plan around the migration.
//! Why:
//!  The rollback must restore every replaced file and the live dependency.

/// Import the checkout paths and the backup root the boot-plan save and restore name.
/// What:
///     `CHECKOUT_PATH` and the checkout record `CHECKOUT_RECORD`,
///     the handler configuration `CONFIGURATION_PATH` and the migration checkout `MIGRATION_CHECKOUT`
///     are the files and folders the two plans replace and restore;
///     `FIXTURE_ROOT` is the guest fixture folder the backup folder sits under.
/// Why:
///     `replaced_files` copies those configuration and record files,
///     and the restored plan checks the migrated checkout's own `.git/HEAD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutPath, checkoutRecord, configurationPath, fixtureRoot, migrationCheckout } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    CHECKOUT_PATH,
    CHECKOUT_RECORD,
    CONFIGURATION_PATH,
    FIXTURE_ROOT,
    MIGRATION_CHECKOUT,
};
/// Import the POSIX path basename helper.
/// What:
///     `basename_posix` answers the last segment of a path the way `node:path`'s `posix.basename` does,
///     dropping trailing slashes first and answering an empty string for a path that is all slashes.
/// Why:
///     `restore_boot_plan` looks each replaced file up in the backup folder by its own basename,
///     so the saved name must match the path the way the guest's POSIX tools spell it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.basename(path);
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::basename_posix;

/// The boot gate unit the migration replaces.
pub const GATE: &str = "reconcile-git-worktree-clone-mounts.service";

/// The backup folder on the guest's root disk.
pub fn backup_folder() -> String {
    return format!("{FIXTURE_ROOT}/before-checkout-migration");
}

/// The files the two plans replace and restore.
pub fn replaced_files() -> Vec<String> {
    return vec![
        CONFIGURATION_PATH.to_owned(),
        CHECKOUT_RECORD.to_owned(),
        format!("/etc/systemd/system/{GATE}"),
        String::from("/etc/systemd/system/checkout-propagation.service"),
    ];
}

/// The commands that name the migration's mount drop-in.
pub fn migration_drop_in() -> Vec<String> {
    return vec![
        format!(
            "mounted_unit=$(systemd-escape --path --suffix=mount {MIGRATION_CHECKOUT})"
        ),
        String::from(
            "drop_in=\"/etc/systemd/system/$mounted_unit.d/10-upholds-propagation.conf\"",
        ),
    ];
}

/// The live dependency read.
pub fn read_propagation() -> String {
    return String::from(
        "systemctl show --value --property=BindsTo checkout-propagation.service",
    );
}

/// Preserve the already loaded boot plan before the migration.
pub fn save_boot_plan() -> Vec<String> {
    let backup: String = backup_folder();
    let mut lines: Vec<String> = migration_drop_in();
    lines.extend([
        String::from(
            "test ! -e \"$drop_in\" && test ! -L \"$drop_in\" || { echo \"Keeping existing drop-in $drop_in\" >&2; exit 1; }",
        ),
        format!("mkdir --mode=0700 {backup}"),
        format!(
            "cp --preserve=mode,ownership,timestamps -- {} {backup}/",
            replaced_files().join(" ")
        ),
        format!("{} > {backup}/boot-mount", read_propagation()),
        format!("test -s {backup}/boot-mount"),
    ]);
    return lines;
}

/// Restore each file and the live dependency before tearing down the mount.
pub fn restore_boot_plan() -> Vec<String> {
    let backup: String = backup_folder();
    let mut lines: Vec<String> = migration_drop_in();
    lines.extend([
        format!("mv --no-clobber -- \"$drop_in\" {backup}/"),
        String::from("test ! -e \"$drop_in\""),
        String::from("test ! -L \"$drop_in\""),
    ]);
    for path in replaced_files() {
        let saved: String = format!("{backup}/{}", basename_posix(path.as_str()));
        lines.push(format!(
            "cp --remove-destination --preserve=mode,ownership,timestamps -- {saved} {path}"
        ));
        lines.push(format!("cmp {saved} {path}"));
    }
    lines.extend([
        String::from("systemctl daemon-reload"),
        format!("{} > {backup}/restored-mount", read_propagation()),
        format!("cmp {backup}/boot-mount {backup}/restored-mount"),
        format!("test -f {CHECKOUT_PATH}/.git/HEAD"),
    ]);
    return lines;
}
