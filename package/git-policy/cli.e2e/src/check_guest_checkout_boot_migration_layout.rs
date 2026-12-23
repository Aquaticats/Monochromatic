//! What:
//!  The migration layout script and its shared shell header.
//! Why:
//!  The page moves a real Git history with a linked worktree on a disposable home dataset.

/// Import the migration fixture names the layout script spells.
/// What:
///     `MIGRATION_POOL`,
///     `MIGRATION_IMAGE`,
///     `MIGRATION_HOME_DATASET` and `MIGRATION_HOME_PATH` are the disposable migration pool,
///     its file-backed image and the home dataset mounted from it;
///     `MIGRATION_CHECKOUT`,
///     `MIGRATION_STAGING` and `MIGRATION_NESTED` are the checkout folder the migration moves,
///     its staging folder and the nested dataset inside it;
///     `FIXTURE_ROOT` is the guest's fixture folder the image lives under;
///     `OPEN_ZFS_PATH` and `OPEN_ZFS_LIBRARY` are the guest's OpenZFS program and library folders.
/// Why:
///     The script creates those datasets and prints the checkout path,
///     and `the_nested_mount_path` builds the nested mountpoint from the checkout,
///     so all the names come from the captured fixture constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixtureRoot, migrationCheckout, migrationHomeDataset, migrationHomePath, migrationImage, migrationNested, migrationPool, migrationStaging, openZfsLibrary, openZfsPath } from './migration-layout-names.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    FIXTURE_ROOT,
    MIGRATION_CHECKOUT,
    MIGRATION_HOME_DATASET,
    MIGRATION_HOME_PATH,
    MIGRATION_IMAGE,
    MIGRATION_NESTED,
    MIGRATION_POOL,
    MIGRATION_STAGING,
    OPEN_ZFS_LIBRARY,
    OPEN_ZFS_PATH,
};
/// Import the fresh-pool refusal the layout runs before it creates anything.
/// What:
///     `require_fresh_pool(name, paths)` answers shell lines that refuse a pool already listed and any of the paths that
///     already exists or is a dangling link.
/// Why:
///     The migration layout must not reuse another run's pool or image,
///     so it starts with the same refusal the guest layout uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireFreshPool } from './layout.ts';
/// ```
use crate::check_guest_checkout_boot_layout_scripts::require_fresh_pool;

/// The nested mount path inside the migrated checkout.
pub fn the_nested_mount_path() -> String {
    return format!("{MIGRATION_CHECKOUT}/package/vm-builder-output");
}

/// The environment every migration step starts with.
pub fn shell_header() -> Vec<String> {
    return vec![
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        String::from("set -eu"),
    ];
}

/// The commands that ask the manager which checkout the gate requires.
pub fn require_loaded_checkout(checkout: &str) -> Vec<String> {
    return vec![
        String::from(
            "loaded_checkout=$(systemctl show --value --property=RequiresMountsFor reconcile-git-worktree-clone-mounts.service)",
        ),
        format!("test \"$loaded_checkout\" = \"{checkout}\""),
    ];
}

/// The guest script that lays out the disposable home dataset.
pub fn lay_out_disposable_home_script() -> String {
    let nested_mount: String = the_nested_mount_path();
    let mut lines: Vec<String> = shell_header();
    lines.push(String::from("set -x"));
    lines.extend(require_fresh_pool(
        MIGRATION_POOL,
        &[MIGRATION_IMAGE, MIGRATION_HOME_PATH, MIGRATION_STAGING],
    ));
    lines.extend([
        format!("if ! test -d {FIXTURE_ROOT} || test -L {FIXTURE_ROOT}; then"),
        format!(
            "  echo 'The boot fixture needs its own directory at {FIXTURE_ROOT}. Inspect the layout step.' >&2"
        ),
        String::from("  exit 1"),
        String::from("fi"),
        format!("mkdir {MIGRATION_HOME_PATH}"),
        format!("(set -C; : > {MIGRATION_IMAGE})"),
        format!("truncate --size 1G {MIGRATION_IMAGE}"),
        format!("zpool create -O mountpoint=none {MIGRATION_POOL} {MIGRATION_IMAGE}"),
        format!("zfs create -o mountpoint=none {MIGRATION_POOL}/ROOT"),
        format!("zfs create -o mountpoint=none {MIGRATION_POOL}/ROOT/cos"),
        format!("zfs create -o mountpoint={MIGRATION_HOME_PATH} {MIGRATION_HOME_DATASET}"),
        format!("mkdir --parents {MIGRATION_CHECKOUT}"),
        format!("git -C {MIGRATION_CHECKOUT} init --quiet --initial-branch=main"),
        format!("printf 'a tracked line\\n' > {MIGRATION_CHECKOUT}/tracked.txt"),
        format!("mkdir --parents {MIGRATION_CHECKOUT}/.claude/worktrees"),
        format!("git -C {MIGRATION_CHECKOUT} add tracked.txt"),
        format!("git -C {MIGRATION_CHECKOUT} -c user.name=step19 -c user.email=step19@example.invalid commit --quiet -m 'the tree the migration moves'"),
        format!("git -C {MIGRATION_CHECKOUT} worktree add --quiet --detach .claude/worktrees/linked"),
        format!("printf '/.ignored-local\\n' >> {MIGRATION_CHECKOUT}/.git/info/exclude"),
        format!("printf 'ignored local copy\\n' > {MIGRATION_CHECKOUT}/.ignored-local"),
        format!("printf 'uncommitted edit\\n' >> {MIGRATION_CHECKOUT}/tracked.txt"),
        format!("printf 'linked edit\\n' >> {MIGRATION_CHECKOUT}/.claude/worktrees/linked/tracked.txt"),
        format!("zfs create -o canmount=noauto -o mountpoint={nested_mount} {MIGRATION_NESTED}"),
        format!("zfs mount {MIGRATION_NESTED}"),
        format!("printf 'the nested dataset answers\\n' > {MIGRATION_CHECKOUT}/package/vm-builder-output/cli-output.txt"),
        format!("zfs unmount {MIGRATION_NESTED}"),
        format!("git -C {MIGRATION_CHECKOUT} status --porcelain=v1 --untracked-files=all --ignored=matching"),
        format!("zfs list -H -o name,mountpoint,mounted -r {MIGRATION_POOL}"),
        format!("echo \"STEP19-MIGRATION laid-out={MIGRATION_CHECKOUT}\""),
    ]);
    return lines.join("\n");
}
