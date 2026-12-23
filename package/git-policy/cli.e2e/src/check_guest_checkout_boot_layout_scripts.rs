//! What:
//!  The guest scripts the layout and program steps run.
//! Why:
//!  `guestLayout`,
//!  `installTheProgram` and `recordTheCheckout` generate one shell script each,
//!  and the captured calls pin every line.

/// Import the fixture paths the layout,
/// program and record scripts spell.
/// What:
///     `CHECKOUT_PATH` and `CHECKOUT_DATASET` are the encrypted checkout mountpoint and its dataset;
///     `CHECKOUT_RECORD` and `STORE_FOLDER` are the root-mode checkout record and the slot-record folder;
///     `CONFIGURATION_PATH` is the root-owned handler configuration file;
///     `CONTAINER_DATASET` is the unmounted clone container;
///     `NESTED_DATASET`,
///     `NESTED_MOUNTPOINT`,
///     `DIRECT_CHILD_DATASET` and `DIRECT_CHILD_MOUNTPOINT` are the two nested datasets and their mountpoints;
///     `FIXTURE_ROOT` is the folder the file-backed pool image and key live in;
///     `INSTALLED_PROGRAM` is the root-owned handler path every unit names;
///     `KEY_UNIT` is the stand-in key-provider unit name;
///     `OPEN_ZFS_PATH`,
///     `OPEN_ZFS_LIBRARY` and `OPEN_ZFS_SOURCE` are the guest's OpenZFS program folders,
///     its library folder and the source folder its unit files are installed from;
///     `POOL` and `POOL_CACHE_FILE` are the pool name and its cache file;
///     `SLOT` is the slot word one managed clone stands at.
/// Why:
///     The layout creates and prints these datasets and the program and record scripts act on them,
///     so they read the same names the guest tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutDataset, checkoutPath, checkoutRecord, configurationPath, containerDataset, directChildDataset, directChildMountpoint, fixtureRoot, installedProgram, keyUnit, nestedDataset, nestedMountpoint, openZfsLibrary, openZfsPath, openZfsSource, pool, poolCacheFile, slot, storeFolder } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    CHECKOUT_DATASET,
    CHECKOUT_PATH,
    CHECKOUT_RECORD,
    CONFIGURATION_PATH,
    CONTAINER_DATASET,
    DIRECT_CHILD_DATASET,
    DIRECT_CHILD_MOUNTPOINT,
    FIXTURE_ROOT,
    INSTALLED_PROGRAM,
    KEY_UNIT,
    NESTED_DATASET,
    NESTED_MOUNTPOINT,
    OPEN_ZFS_LIBRARY,
    OPEN_ZFS_PATH,
    OPEN_ZFS_SOURCE,
    POOL,
    POOL_CACHE_FILE,
    SLOT,
    STORE_FOLDER,
};
/// Import the shell word quoter.
/// What:
///     `shell_quote` wraps a text in single quotes and turns each inner single quote into `'\''`,
///     so a guest's `sh -ec` reads the text as one word.
/// Why:
///     `require_fresh_pool` compares the pool listing against a newline-wrapped name and tests each existing path,
///     and both texts need the quoting the shared helper already uses everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from '../../bin/mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;

/// Refuse to reuse another run's pool or files,
/// including a dangling link.
pub fn require_fresh_pool(
    name: &str,
    paths: &[&str],
) -> Vec<String> {
    let match_word: String = shell_quote(format!("\n{name}\n").as_str());
    let quoted_paths: Vec<String> = paths
        .iter()
        .map(|path| return shell_quote(path))
        .collect();
    return vec![
        String::from("names=$(zpool list -H -o name)"),
        format!("case \"\n$names\n\" in *{match_word}*)"),
        format!(
            "  echo {} >&2",
            shell_quote(
                format!(
                    "Pool {name} already exists. Inspect it with zpool status -P and use a fresh guest."
                )
                .as_str()
            )
        ),
        String::from("  exit 1 ;;"),
        String::from("esac"),
        format!("for place in {}; do", quoted_paths.join(" ")),
        String::from("  if test -e \"$place\" || test -L \"$place\"; then"),
        String::from(
            "    echo \"Keeping existing path $place. Inspect the fixture and use a fresh guest.\" >&2",
        ),
        String::from("    exit 1"),
        String::from("  fi"),
        String::from("done"),
    ];
}

/// The guest script that lays the design's layout on a file-backed pool.
pub fn guest_layout_script() -> String {
    let nested_tree: String = match NESTED_MOUNTPOINT.rfind('/') {
        Some(at) => NESTED_MOUNTPOINT[..at].to_owned(),
        None => String::new(),
    };
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
    ];
    lines.extend(require_fresh_pool(POOL, &[FIXTURE_ROOT]));
    lines.extend([
        format!("mkdir {FIXTURE_ROOT} {FIXTURE_ROOT}/home-underlay"),
        format!("chmod 0755 {FIXTURE_ROOT} {FIXTURE_ROOT}/home-underlay"),
        format!("truncate --size 2G {FIXTURE_ROOT}/pool.img"),
        format!("head --bytes 32 /dev/urandom > {FIXTURE_ROOT}/checkout-key"),
        format!("sync {FIXTURE_ROOT}/pool.img {FIXTURE_ROOT}/checkout-key"),
        format!("cache_path=$(readlink --canonicalize {POOL_CACHE_FILE})"),
        format!("zpool create -o cachefile=\"$cache_path\" -O mountpoint=none {POOL} {FIXTURE_ROOT}/pool.img"),
        format!("zfs create -o mountpoint=none {POOL}/ROOT"),
        format!("zfs create -o mountpoint=none {POOL}/ROOT/home"),
        format!("zfs create -o mountpoint={CHECKOUT_PATH} -o snapdir=disabled -o encryption=aes-256-gcm -o keyformat=raw -o keylocation=file://{FIXTURE_ROOT}/checkout-key {CHECKOUT_DATASET}"),
        format!("mount --make-rprivate {CHECKOUT_PATH}"),
        format!("zfs create -o mountpoint=legacy -o canmount=off -o setuid=off -o devices=off -o snapdir=disabled {CONTAINER_DATASET}"),
        format!("zfs create -o mountpoint={NESTED_MOUNTPOINT} -o canmount=noauto {NESTED_DATASET}"),
        format!("zfs unmount {NESTED_DATASET} || true"),
        format!("zfs create -o mountpoint={DIRECT_CHILD_MOUNTPOINT} -o canmount=noauto {DIRECT_CHILD_DATASET}"),
        format!("zfs unmount {DIRECT_CHILD_DATASET} || true"),
        format!("zfs create -o mountpoint=/var/lib/monochromatic-git-policy-cli {POOL}/store"),
        format!("install --directory --owner=root --group=root --mode=0755 {STORE_FOLDER}"),
        format!("zfs create -o mountpoint=legacy -o canmount=off {POOL}/nosnap"),
        format!("zfs create -o mountpoint=legacy -o canmount=off {POOL}/nosnap/git-worktree-probe"),
        format!("zfs snapshot {POOL}/nosnap/git-worktree-probe@ready"),
        format!("mkdir --parents {nested_tree}"),
        format!("git -C {CHECKOUT_PATH} init --quiet --initial-branch=main"),
        format!("git -C {CHECKOUT_PATH} -c user.name=step19 -c user.email=step19@example.invalid commit --quiet --allow-empty -m 'the step 19 guest layout'"),
        format!("mkdir --parents {CHECKOUT_PATH}/.claude/worktrees"),
        format!("chmod 0755 {CHECKOUT_PATH}/.claude {CHECKOUT_PATH}/.claude/worktrees"),
        format!("zfs allow -l -u 0 snapshot {CHECKOUT_DATASET}"),
        format!("zfs allow -d -u 0 clone,mount,destroy {CHECKOUT_DATASET}"),
        format!("zfs allow -l -u 0 create,mount {CONTAINER_DATASET}"),
        format!("zfs allow -d -u 0 mount,destroy,userprop {CONTAINER_DATASET}"),
        String::from("mkdir --parents /etc/monochromatic-git-policy-cli"),
        format!("cat > {CONFIGURATION_PATH} <<'JSONC'"),
        String::from("{"),
        String::from("  // written by plan step 19's guest layout"),
        String::from("  \"cloneMounts\": {"),
        format!("    \"checkout\": \"{CHECKOUT_PATH}\","),
        format!("    \"checkoutDataset\": \"{CHECKOUT_DATASET}\","),
        format!("    \"parent\": \"{CONTAINER_DATASET}\""),
        String::from("  }"),
        String::from("}"),
        String::from("JSONC"),
        format!("chmod 0644 {CONFIGURATION_PATH}"),
        format!("chown root:root {CONFIGURATION_PATH}"),
        format!("install --mode=0644 {OPEN_ZFS_SOURCE}/etc/systemd/system/zfs-mount.service /etc/systemd/system/zfs-mount.service"),
        format!("install --mode=0644 {OPEN_ZFS_SOURCE}/etc/systemd/system/zfs-import-cache.service /etc/systemd/system/zfs-import-cache.service"),
        format!("install --mode=0644 {OPEN_ZFS_SOURCE}/etc/systemd/system/zfs-import.target /etc/systemd/system/zfs-import.target"),
        format!("install --mode=0644 {OPEN_ZFS_SOURCE}/etc/systemd/system/zfs.target /etc/systemd/system/zfs.target"),
        String::from("printf \"zfs\\n\" > /etc/modules-load.d/zfs.conf"),
        String::from("modules=/lib/modules/$(uname --kernel-release)"),
        String::from("mkdir --parents \"$modules/updates\""),
        String::from("cp \"$modules/extra/zfs.ko\" \"$modules/updates/zfs.ko\""),
        String::from("cp \"$modules/extra/spl.ko\" \"$modules/updates/spl.ko\""),
        String::from("depmod --all"),
        String::from("test \"$(modinfo --field filename zfs)\" = \"$modules/updates/zfs.ko\""),
        String::from("test \"$(modinfo --field filename spl)\" = \"$modules/updates/spl.ko\""),
        String::from("module=\"$modules/updates/zfs.ko\""),
        String::from("spl=\"$modules/updates/spl.ko\""),
        String::from("if test \"$(cat /sys/module/zfs/version 2>/dev/null)\" != \"$(modinfo --field version \"$module\")\"; then"),
        String::from("  modprobe --remove zfs 2>/dev/null || true"),
        String::from("  modprobe --quiet spl 2>/dev/null || insmod \"$spl\""),
        String::from("  insmod \"$module\""),
        String::from("fi"),
        String::from("test \"$(cat /sys/module/zfs/version)\" = \"$(modinfo --field version \"$module\")\""),
        String::from(r#"printf '%s\n' '# The key provider this guest has, standing in for the packaged zfs-load-key.service.' '[Unit]' 'Description=Load the ZFS keys this boot can load (stand-in for the packaged unit)' 'DefaultDependencies=no' 'After=zfs-import.target' 'Before=zfs-mount.service' 'ConditionPathIsDirectory=/sys/module/zfs' '' '[Service]' 'Type=oneshot' 'RemainAfterExit=yes' 'ExecStart=/opt/openzfs-2.4.4/sbin/zfs load-key -a' '' '[Install]' 'WantedBy=zfs.target' > /etc/systemd/system/"#).to_owned() + KEY_UNIT,
        format!("chmod 0644 /etc/systemd/system/{KEY_UNIT}"),
        String::from("systemctl daemon-reload"),
        format!("systemctl enable zfs.target zfs-import.target zfs-import-cache.service {KEY_UNIT} zfs-mount.service"),
        format!("test -s {POOL_CACHE_FILE}"),
        format!("zfs list -H -o name,mountpoint,mounted,canmount -r {POOL}"),
        format!("zfs get -H -o property,value,source snapdir {CONTAINER_DATASET} {CHECKOUT_DATASET}"),
        format!("findmnt --list --noheadings --output TARGET,SOURCE --type zfs | grep --fixed-strings \"{CHECKOUT_PATH}\""),
        format!("echo \"STEP19-LAYOUT pool-cache-file={POOL_CACHE_FILE}\""),
        String::from("echo \"STEP19-LAYOUT modules zfs-version=$(cat /sys/module/zfs/version) zfs-file=$(modinfo --field filename zfs) spl-file=$(modinfo --field filename spl)\""),
        format!("echo \"STEP19-LAYOUT checkout={CHECKOUT_PATH} container={CONTAINER_DATASET} nested={NESTED_MOUNTPOINT} slot={SLOT}\""),
        format!("echo \"STEP19-LAYOUT direct={DIRECT_CHILD_MOUNTPOINT}\""),
    ]);
    return lines.join("\n");
}

/// The guest script that installs the built release at the root-owned path.
pub fn install_the_program_script(release_binary: &str) -> String {
    return [
        String::from("set -eu"),
        String::from("install --directory --mode=0755 /usr/libexec/monochromatic-git-policy-cli"),
        String::from("install --directory --mode=0755 /etc/zfs/zed.d"),
        format!("install --mode=0755 --owner=root --group=root {release_binary} {INSTALLED_PROGRAM}"),
        format!("ln --symbolic --force {INSTALLED_PROGRAM} /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets"),
        format!("{INSTALLED_PROGRAM} monochromatic-git-policy-cli zfs-root --version"),
    ]
    .join("\n");
}

/// The guest script that records the checkout through the wrapper's root mode.
pub fn record_the_checkout_script() -> String {
    return [
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        format!("if test \"$(zfs get -H -o value keystatus {CHECKOUT_DATASET})\" = unavailable; then zfs load-key {CHECKOUT_DATASET}; fi"),
        format!("if ! findmnt --target {CHECKOUT_PATH} --noheadings --output SOURCE | grep --quiet --fixed-strings \"{CHECKOUT_DATASET}\"; then zfs mount {CHECKOUT_DATASET}; mount --make-rprivate {CHECKOUT_PATH}; fi"),
        format!("{INSTALLED_PROGRAM} monochromatic-git-policy-cli zfs-root record-checkout --checkout {CHECKOUT_PATH}"),
        format!("cat {CHECKOUT_RECORD}"),
        format!("ls -la {STORE_FOLDER} 2>/dev/null || true"),
    ]
    .join("\n");
}
