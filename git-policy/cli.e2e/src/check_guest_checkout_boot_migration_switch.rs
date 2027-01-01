//! What:
//!  The migration's checkout switch and rollback command lists.
//! Why:
//!  The page exchanges two directories at the same path and proves work on both sides survives the exchange.

/// Import the migration fixture names the switch and restore commands spell.
/// What:
///     `MIGRATION_CHECKOUT` and `MIGRATION_CHECKOUT_DATASET` are the checkout path and the dataset the migration makes for it;
///     `MIGRATION_HOME_DATASET` and `MIGRATION_HOME_PATH` are the home dataset the original checkout sits on and its path;
///     `MIGRATION_NESTED` is the nested dataset inside the checkout;
///     `MIGRATION_STAGING` is the staging folder the switched copy sits at.
/// Why:
///     Every command asserts its mount source against these exact dataset names and switches between those folders,
///     so the switch and its rollback name the same fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { migrationCheckout, migrationCheckoutDataset, migrationHomeDataset, migrationHomePath, migrationNested, migrationStaging } from './migration-layout-names.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    MIGRATION_CHECKOUT,
    MIGRATION_CHECKOUT_DATASET,
    MIGRATION_HOME_DATASET,
    MIGRATION_HOME_PATH,
    MIGRATION_NESTED,
    MIGRATION_STAGING,
};
/// Import the record of one named migration step.
/// What:
///     `MigrationStep` holds a step's name,
///     its section heading,
///     its command lines,
///     its optional marker lines,
///     its optional log name and its optional timeout.
/// Why:
///     `the_checkout_switch_step` packages the switch commands and its two markers as one such step for the migration arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MigrationStep { name: string; section: string; commands: string[]; markers?: string[]; log?: string; timeoutMilliseconds?: number }
/// ```
use crate::check_guest_checkout_boot_migration_step::MigrationStep;

/// The private recovery folder inside the home dataset.
pub fn recovery() -> String {
    return format!("{MIGRATION_HOME_PATH}/.before-checkout-migration");
}

/// The original checkout's new place inside the recovery folder.
pub fn original() -> String {
    return format!("{}/original", recovery());
}

/// Files ordinary Git status leaves out that must survive the exchange.
pub fn verify_the_files() -> Vec<String> {
    return vec![
        format!(
            "grep --fixed-strings --line-regexp 'ignored local copy' {MIGRATION_CHECKOUT}/.ignored-local"
        ),
        format!(
            "grep --fixed-strings --line-regexp 'uncommitted edit' {MIGRATION_CHECKOUT}/tracked.txt"
        ),
        format!(
            "grep --fixed-strings --line-regexp 'linked edit' {MIGRATION_CHECKOUT}/.claude/worktrees/linked/tracked.txt"
        ),
        format!(
            "test \"$(git -C {MIGRATION_CHECKOUT}/.claude/worktrees/linked rev-parse --show-toplevel)\" = {MIGRATION_CHECKOUT}/.claude/worktrees/linked"
        ),
        format!(
            "git -C {MIGRATION_CHECKOUT} worktree list --porcelain > /root/step19-current-worktrees.txt"
        ),
        String::from(
            "diff --unified /root/step19-migration-source-worktrees.txt /root/step19-current-worktrees.txt",
        ),
    ];
}

/// Refuse a missing entry,
/// different mount,
/// inode swap or hidden file.
pub fn require_the_empty_directory() -> Vec<String> {
    let recovery_folder: String = recovery();
    let original_path: String = original();
    return vec![
        format!(
            "test \"$(findmnt --noheadings --output SOURCE --target {MIGRATION_CHECKOUT})\" = {MIGRATION_HOME_DATASET}"
        ),
        format!("test -d {MIGRATION_CHECKOUT} && test ! -L {MIGRATION_CHECKOUT} || exit 1"),
        format!("test -d {original_path} && test ! -L {original_path} || exit 1"),
        format!(
            "test \"$(stat --format='%d:%i:%u:%g:%a' {MIGRATION_CHECKOUT})\" = \"$(cat {recovery_folder}/empty)\""
        ),
        format!(
            "test \"$(stat --format='%d:%i:%u:%g:%a' {original_path})\" = \"$(cat {recovery_folder}/before)\""
        ),
        format!("contents=$(find {MIGRATION_CHECKOUT} -mindepth 1 -maxdepth 1 -printf x -quit)"),
        String::from("test -z \"$contents\""),
    ];
}

/// The compiler fallback for a `mv` without `--exchange`.
pub fn prepare_directory_exchange() -> Vec<String> {
    let recovery_folder: String = recovery();
    return vec![
        format!("mv --help > {recovery_folder}/move-options"),
        format!(
            "if ! grep --fixed-strings --quiet -- '--exchange' {recovery_folder}/move-options; then"
        ),
        format!("  cc -x c -o {recovery_folder}/exchange - <<'SWAP_DIRECTORIES'"),
        String::from("#define _GNU_SOURCE"),
        String::from("#include <fcntl.h>"),
        String::from("#include <stdio.h>"),
        String::from("#include <stdlib.h>"),
        String::from("int main(int argc, char **argv) {"),
        String::from("    if (argc != 3) return EXIT_FAILURE;"),
        String::from(
            "    if (renameat2(AT_FDCWD, argv[1], AT_FDCWD, argv[2], RENAME_EXCHANGE) == 0) return EXIT_SUCCESS;",
        ),
        String::from("    perror(\"renameat2(RENAME_EXCHANGE)\");"),
        String::from("    return EXIT_FAILURE;"),
        String::from("}"),
        String::from("SWAP_DIRECTORIES"),
        String::from("fi"),
    ];
}

/// One exchange of the original checkout and the empty mount directory.
pub fn exchange() -> Vec<String> {
    let recovery_folder: String = recovery();
    let original_path: String = original();
    return vec![
        format!("if test -x {recovery_folder}/exchange; then"),
        format!("  {recovery_folder}/exchange {original_path} {MIGRATION_CHECKOUT}"),
        String::from("else"),
        format!(
            "  mv --exchange --no-copy --no-target-directory -- {original_path} {MIGRATION_CHECKOUT}"
        ),
        String::from("fi"),
    ];
}

/// The commands that switch the mounts at the same path.
pub fn switch_to_the_copy() -> Vec<String> {
    let recovery_folder: String = recovery();
    let original_path: String = original();
    let mut lines: Vec<String> = vec![
        format!(
            "test \"$(findmnt --noheadings --output SOURCE --mountpoint {MIGRATION_STAGING})\" = {MIGRATION_CHECKOUT_DATASET}"
        ),
        format!(
            "test \"$(findmnt --noheadings --output SOURCE --target {MIGRATION_CHECKOUT})\" = {MIGRATION_HOME_DATASET}"
        ),
        format!("test \"$(zfs get -H -o value mounted {MIGRATION_NESTED})\" = no"),
        format!("test \"$(zfs get -H -o value canmount {MIGRATION_CHECKOUT_DATASET})\" = noauto"),
        format!("mkdir --mode=0700 {recovery_folder}"),
    ];
    lines.extend(prepare_directory_exchange());
    lines.extend([
        format!("mkdir --mode=0755 {original_path}"),
        format!("stat --format='%d:%i:%u:%g:%a' {MIGRATION_CHECKOUT} > {recovery_folder}/before"),
        format!("stat --format='%d:%i:%u:%g:%a' {original_path} > {recovery_folder}/empty"),
        format!("test \"$(stat --format=%d {MIGRATION_CHECKOUT})\" = \"$(stat --format=%d {original_path})\""),
        format!("zfs unmount {MIGRATION_CHECKOUT_DATASET}"),
    ]);
    lines.extend(exchange());
    lines.extend(require_the_empty_directory());
    lines.extend([
        format!("chattr +i {MIGRATION_CHECKOUT}"),
        format!("lsattr -d {MIGRATION_CHECKOUT} > {recovery_folder}/attributes"),
        format!("grep --extended-regexp '^[^ ]*i' {recovery_folder}/attributes"),
        format!("test -f {original_path}/.git/HEAD"),
        String::from("echo \"STEP19-MIGRATION protected=yes\""),
        format!("zfs set mountpoint={MIGRATION_CHECKOUT} {MIGRATION_CHECKOUT_DATASET}"),
        format!("test \"$(zfs get -H -o value mounted {MIGRATION_CHECKOUT_DATASET})\" = no"),
        format!("zfs mount {MIGRATION_CHECKOUT_DATASET}"),
        // The runbook's own step (`doc/runbook/zfs-checkout-migration-and-boot-setup.md`):
        // the route takes no checkout whose mount is private.
        format!("mount --make-rshared {MIGRATION_CHECKOUT}"),
        format!("zfs set canmount=on {MIGRATION_CHECKOUT_DATASET}"),
        format!("test \"$(findmnt --noheadings --output SOURCE --mountpoint {MIGRATION_CHECKOUT})\" = {MIGRATION_CHECKOUT_DATASET}"),
        format!("test \"$(findmnt --noheadings --output PROPAGATION --mountpoint {MIGRATION_CHECKOUT})\" = shared"),
    ]);
    lines.extend(verify_the_files());
    lines.push(String::from("echo \"STEP19-MIGRATION switched=yes\""));
    return lines;
}

/// The checkout switch step with its both markers.
pub fn the_checkout_switch_step() -> MigrationStep {
    return MigrationStep {
        name: String::from("switch-the-mounts"),
        section: String::from("Switch the mounts at the same path"),
        commands: switch_to_the_copy(),
        markers: Some(vec![
            String::from("STEP19-MIGRATION protected=yes"),
            String::from("STEP19-MIGRATION switched=yes"),
        ]),
        log: None,
        timeout_milliseconds: None,
    };
}

/// Restore the directory,
/// keep the staged dataset and prove both sides.
pub fn restore_the_original() -> Vec<String> {
    let recovery_folder: String = recovery();
    let original_path: String = original();
    let mut lines: Vec<String> = vec![
        format!(
            "test \"$(findmnt --noheadings --output SOURCE --mountpoint {MIGRATION_CHECKOUT})\" = {MIGRATION_CHECKOUT_DATASET}"
        ),
        format!("printf 'work after the switch\\n' > {MIGRATION_CHECKOUT}/only-on-the-copy"),
        format!("zfs set canmount=noauto {MIGRATION_CHECKOUT_DATASET}"),
        format!("zfs unmount {MIGRATION_CHECKOUT_DATASET}"),
    ];
    lines.extend(require_the_empty_directory());
    lines.extend([
        format!("zfs set mountpoint={MIGRATION_STAGING} {MIGRATION_CHECKOUT_DATASET}"),
        format!("test \"$(zfs get -H -o value mounted {MIGRATION_CHECKOUT_DATASET})\" = no"),
        format!("chattr -i {MIGRATION_CHECKOUT}"),
    ]);
    lines.extend(exchange());
    lines.extend([
        format!("test \"$(stat --format='%d:%i:%u:%g:%a' {MIGRATION_CHECKOUT})\" = \"$(cat {recovery_folder}/before)\""),
        format!("test \"$(stat --format='%d:%i:%u:%g:%a' {original_path})\" = \"$(cat {recovery_folder}/empty)\""),
    ]);
    lines.extend(verify_the_files());
    lines.extend([
        format!("test ! -e {MIGRATION_CHECKOUT}/only-on-the-copy"),
        format!("git --no-optional-locks -C {MIGRATION_CHECKOUT} status --porcelain=v1 --untracked-files=all --ignored=matching > {recovery_folder}/status"),
        format!("diff --unified /root/step19-migration-source-status.txt {recovery_folder}/status"),
        format!("zfs mount -o ro {MIGRATION_CHECKOUT_DATASET}"),
        format!("test \"$(findmnt --noheadings --output SOURCE --mountpoint {MIGRATION_STAGING})\" = {MIGRATION_CHECKOUT_DATASET}"),
        format!("grep --fixed-strings --line-regexp 'work after the switch' {MIGRATION_STAGING}/only-on-the-copy"),
        format!("zfs unmount {MIGRATION_CHECKOUT_DATASET}"),
        format!("zfs mount {MIGRATION_NESTED}"),
        format!("grep --fixed-strings --line-regexp 'the nested dataset answers' {MIGRATION_CHECKOUT}/package/vm-builder-output/cli-output.txt"),
        format!("zfs unmount {MIGRATION_NESTED}"),
        String::from("echo \"STEP19-MIGRATION restored=original-and-linked-worktree preserved=copy-and-nested-dataset\""),
    ]);
    return lines;
}
