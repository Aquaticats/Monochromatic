//! What:
//!  The root-copy changeover rehearsal's two guest scripts.
//! Why:
//!  The before-reboot and after-reboot halves are fixed shell text the
//!  captured calls pin byte for byte.

use crate::check_guest_checkout_boot_constants::{
    CHECKOUT_PATH,
    INSTALLED_PROGRAM,
    OPEN_ZFS_LIBRARY,
    OPEN_ZFS_PATH,
    POOL,
};

/// The old published release whose root copy makes the checkout private.
pub const OLD_RELEASE: &str = "0.6.1-alpha.106";

/// The new published release whose removal needs a shared checkout.
pub const NEW_RELEASE: &str = "0.6.1-alpha.110";

/// The source-built OpenZFS prefix whose ZED scans its zedlet folder.
pub const ZED_PREFIX: &str = "/opt/openzfs-2.4.4";

/// The saved old handler copy restored by the way back.
pub const OLD_COPY: &str =
    "/usr/libexec/monochromatic-git-policy-cli/.provider-before-0.6.1-alpha.110";

/// The account environment the wrapper commands read.
pub fn account_environment() -> String {
    return [
        String::from("export HOME=/root"),
        String::from("export XDG_RUNTIME_DIR=/root/runtime"),
        String::from("export GIT_CONFIG_NOSYSTEM=1"),
        String::from("export GIT_CONFIG_GLOBAL=/nonexistent-global-config"),
        String::from("export PATH=/root/changeover/account/bin:$PATH"),
    ]
    .join("\n");
}

/// The release archive download URL.
pub fn archive_url(release: &str) -> String {
    return format!(
        "https://github.com/Aquaticats/Monochromatic/releases/download/monochromatic-git-policy-cli-v{release}/monochromatic-git-policy-cli-{release}-x86_64-unknown-linux-gnu.tar.gz"
    );
}

/// The release checksum download URL.
pub fn checksum_url(release: &str) -> String {
    return format!(
        "https://github.com/Aquaticats/Monochromatic/releases/download/monochromatic-git-policy-cli-v{release}/monochromatic-git-policy-cli-{release}-sha256sums.txt"
    );
}

/// The script before the reboot:
/// setup,
/// changeover,
/// removal and root run.
pub fn before_reboot_script() -> String {
    let old_archive: String = archive_url(OLD_RELEASE);
    let new_archive: String = archive_url(NEW_RELEASE);
    let old_sums: String = checksum_url(OLD_RELEASE);
    let new_sums: String = checksum_url(NEW_RELEASE);
    let old_file: String = format!(
        "monochromatic-git-policy-cli-{OLD_RELEASE}-x86_64-unknown-linux-gnu.tar.gz"
    );
    let new_file: String = format!(
        "monochromatic-git-policy-cli-{NEW_RELEASE}-x86_64-unknown-linux-gnu.tar.gz"
    );
    return [
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        String::from("mkdir --parents /root/changeover /root/runtime /root/rehearsal-state"),
        String::from("chmod 0700 /root/runtime"),
        String::from("cd /root/changeover"),
        format!("if ! test -f {old_file}; then curl --fail --location --retry 3 --max-time 600 --output {old_file} {old_archive}; fi"),
        format!("if ! test -f alpha106-sums.txt; then curl --fail --location --retry 3 --max-time 600 --output alpha106-sums.txt {old_sums}; fi"),
        format!("if ! test -f {new_file}; then curl --fail --location --retry 3 --max-time 600 --output {new_file} {new_archive}; fi"),
        format!("if ! test -f alpha110-sums.txt; then curl --fail --location --retry 3 --max-time 600 --output alpha110-sums.txt {new_sums}; fi"),
        String::from("grep 'x86_64-unknown-linux-gnu.tar.gz' alpha106-sums.txt > alpha106-check.sum"),
        String::from("sha256sum --check --strict alpha106-check.sum"),
        String::from("grep 'x86_64-unknown-linux-gnu.tar.gz' alpha110-sums.txt > alpha110-check.sum"),
        String::from("sha256sum --check --strict alpha110-check.sum"),
        String::from("mkdir --parents alpha106 alpha110"),
        format!("tar --extract --gzip --file {old_file} --directory alpha106 --strip-components=1"),
        format!("tar --extract --gzip --file {new_file} --directory alpha110 --strip-components=1"),
        String::from("b106=/root/changeover/alpha106/monochromatic-git-policy-cli"),
        String::from("b110=/root/changeover/alpha110/monochromatic-git-policy-cli"),
        format!("\"$b106\" monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '{OLD_RELEASE}'"),
        format!("\"$b110\" monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '{NEW_RELEASE}'"),
        String::from("mkdir --parents /root/changeover/account/bin"),
        String::from("ln --symbolic --force \"$b106\" /root/changeover/account/bin/git"),
        String::from("install --directory --mode=0755 /usr/libexec/monochromatic-git-policy-cli /etc/zfs/zed.d"),
        format!("install --directory --mode=0755 {ZED_PREFIX}/etc/zfs/zed.d"),
        format!("install --mode=0755 --owner=root --group=root \"$b106\" {INSTALLED_PROGRAM}"),
        format!("ln --symbolic --force {INSTALLED_PROGRAM} /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets"),
        format!("ln --symbolic --force {INSTALLED_PROGRAM} {ZED_PREFIX}/etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets"),
        String::from("systemctl enable zfs-zed.service"),
        String::from("systemctl restart zfs-zed.service"),
        format!("\"{INSTALLED_PROGRAM}\" monochromatic-git-policy-cli zfs-root record-checkout --checkout {CHECKOUT_PATH}"),
        format!("\"{INSTALLED_PROGRAM}\" monochromatic-git-policy-cli zfs-root write-boot-units --checkout {CHECKOUT_PATH} --replace"),
        String::from("systemctl daemon-reload"),
        String::from("systemctl enable --now reconcile-git-worktree-clone-mounts.service"),
        String::from("grep --quiet \"^before private$\" /run/git-worktree-clone-mount-propagation/result"),
        String::from("grep --quiet \"^after private$\" /run/git-worktree-clone-mount-propagation/result"),
        String::from("grep --quiet \"^outcome already-private$\" /run/git-worktree-clone-mount-propagation/result"),
        String::from("echo \"STEP19-CHANGEOVER before=private\""),
        format!("printf 'base\\n' > {CHECKOUT_PATH}/base.txt"),
        format!("printf '/.claude/\\n' > {CHECKOUT_PATH}/.gitignore"),
        format!("git -C {CHECKOUT_PATH} add base.txt .gitignore"),
        format!("git -C {CHECKOUT_PATH} -c user.name=step19 -c user.email=step19@example.invalid commit --quiet -m 'base for the changeover'"),
        account_environment(),
        format!("git -C {CHECKOUT_PATH} worktree add --quiet --detach .claude/worktrees/wt-dirty"),
        format!("git -C {CHECKOUT_PATH} worktree add --quiet --detach .claude/worktrees/wt-other"),
        format!("printf 'uncommitted rehearsal work\\n\\nuncommitted edit\\n' > {CHECKOUT_PATH}/.claude/worktrees/wt-dirty/work-in-progress.txt"),
        format!("printf 'uncommitted edit\\n' >> {CHECKOUT_PATH}/.claude/worktrees/wt-dirty/base.txt"),
        format!("test -d {CHECKOUT_PATH}/.claude/worktrees/wt-dirty/.git || test -f {CHECKOUT_PATH}/.claude/worktrees/wt-dirty/.git"),
        format!("echo \"STEP19-CHANGEOVER old={OLD_RELEASE} new={NEW_RELEASE}\""),
        String::from("mkdir --parents /root/rehearsal-state/units-before"),
        String::from("cp --recursive /etc/systemd/system/checkout-propagation.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service.d /etc/systemd/system/zfs-mount.service.d /root/rehearsal-state/units-before/"),
        format!("cp --preserve=mode,ownership {INSTALLED_PROGRAM} {OLD_COPY}"),
        format!("cmp {INSTALLED_PROGRAM} {OLD_COPY}"),
        String::from("install --mode=0755 --owner=root --group=root \"$b110\" /usr/libexec/monochromatic-git-policy-cli/.exchange-0.6.1-alpha.110"),
        String::from("cmp \"$b110\" /usr/libexec/monochromatic-git-policy-cli/.exchange-0.6.1-alpha.110"),
        String::from("mv --force /usr/libexec/monochromatic-git-policy-cli/.exchange-0.6.1-alpha.110 /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets"),
        String::from("cmp \"$b110\" /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets"),
        format!("\"{INSTALLED_PROGRAM}\" monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '{NEW_RELEASE}'"),
        format!("{OLD_COPY} monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '{OLD_RELEASE}'"),
        String::from("echo \"STEP19-CHANGEOVER step1=root-copy-replaced\""),
        String::from("set +e"),
        format!("su --shell /bin/sh ubuntu --command '\"{INSTALLED_PROGRAM}\" monochromatic-git-policy-cli zfs-root write-boot-units --checkout {CHECKOUT_PATH} --replace' > /root/changeover/nonroot.log 2>&1"),
        String::from("nonroot=$?"),
        String::from("set -e"),
        String::from("test \"$nonroot\" = 2"),
        String::from("grep --quiet \"write-boot-units mode runs as root\" /root/changeover/nonroot.log"),
        format!("\"{INSTALLED_PROGRAM}\" monochromatic-git-policy-cli zfs-root write-boot-units --checkout {CHECKOUT_PATH} --replace"),
        String::from("mkdir --parents /root/rehearsal-state/units-after"),
        String::from("cp --recursive /etc/systemd/system/checkout-propagation.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service.d /etc/systemd/system/zfs-mount.service.d /root/rehearsal-state/units-after/"),
        String::from("diff --brief --recursive /root/rehearsal-state/units-before /root/rehearsal-state/units-after > /root/changeover/units.diff || true"),
        String::from("test \"$(grep --count . /root/changeover/units.diff)\" = 1"),
        String::from("grep --quiet \"differ\" /root/changeover/units.diff"),
        String::from("grep --quiet \"checkout-propagation.service\" /root/changeover/units.diff"),
        String::from("echo \"STEP19-CHANGEOVER step2=nonroot-refused units=one-changed\""),
        String::from("systemctl daemon-reload"),
        String::from("test \"$(systemctl show --property=NeedDaemonReload --value checkout-propagation.service)\" = no"),
        String::from("systemctl show --property=Description --value checkout-propagation.service | grep --quiet \"shared propagation\""),
        String::from("echo \"STEP19-CHANGEOVER step3=manager-reloaded\""),
        format!("mount --make-rshared {CHECKOUT_PATH}"),
        format!("findmnt --target {CHECKOUT_PATH} --noheadings --output PROPAGATION | grep --quiet shared"),
        format!("findmnt --target {CHECKOUT_PATH}/.claude/worktrees/wt-dirty --noheadings --output PROPAGATION | grep --quiet shared"),
        String::from("echo \"STEP19-CHANGEOVER step4=shared\""),
        String::from("ln --symbolic --force \"$b110\" /root/changeover/account/bin/git"),
        format!("git -C {CHECKOUT_PATH} worktree add --quiet --detach .claude/worktrees/wt-after"),
        format!("findmnt --target {CHECKOUT_PATH}/.claude/worktrees/wt-after --noheadings --output SOURCE | grep --quiet 'wt-after'"),
        String::from("setsid unshare --user --map-root-user --mount --propagation slave sleep 300 </dev/null >/dev/null 2>&1 & echo $! > /root/changeover/follower.pid"),
        String::from("follower=$(cat /root/changeover/follower.pid)"),
        String::from("tries=0; until grep --quiet \"worktrees/wt-after \" /proc/$follower/mountinfo 2>/dev/null; do tries=$((tries+1)); test \"$tries\" -lt 100 || exit 1; sleep 0.2; done"),
        format!("if ! zfs list -H -o name {POOL}/user-cache >/dev/null 2>&1; then zfs create -o mountpoint=/root/.cache {POOL}/user-cache; fi"),
        String::from("mount --make-shared /root/.cache 2>/dev/null || true"),
        String::from("inode=$(stat --format=%i /root/.cache)"),
        String::from("device=$(stat --format=%d /root/.cache)"),
        format!("printf '{{\"version\":\"v1\",\"kind\":\"user-cache-pin\",\"source\":\"{POOL}/user-cache\",\"root-inode\":\"%s\",\"device\":\"%s\"}}\\n' \"$inode\" \"$device\" > /var/lib/monochromatic-git-policy-cli/user-cache-pin"),
        String::from("chmod 0644 /var/lib/monochromatic-git-policy-cli/user-cache-pin"),
        format!("git -C {CHECKOUT_PATH} worktree remove {CHECKOUT_PATH}/.claude/worktrees/wt-after > /root/changeover/remove.log 2>&1"),
        format!("if zfs list -H -o name {POOL}/ROOT/home/monochromatic-git-worktree-clone-datasets/wt-after >/dev/null 2>&1; then cat /root/changeover/remove.log; exit 1; fi"),
        String::from("if grep --quiet \"worktrees/wt-after \" /proc/$follower/mountinfo 2>/dev/null; then cat /root/changeover/remove.log; exit 1; fi"),
        String::from("echo \"STEP19-CHANGEOVER step5=add-remove-done\""),
        String::from("systemctl reload reconcile-git-worktree-clone-mounts.service"),
        String::from("grep --quiet \"^before shared$\" /run/git-worktree-clone-mount-propagation/result"),
        String::from("grep --quiet \"^after shared$\" /run/git-worktree-clone-mount-propagation/result"),
        String::from("grep --quiet \"^outcome already-shared$\" /run/git-worktree-clone-mount-propagation/result"),
        String::from("echo \"STEP19-CHANGEOVER step6=root-run-already-shared\""),
        String::from("echo \"STEP19-CHANGEOVER before-done\""),
    ]
    .join("\n");
}

/// The script after the reboot:
/// boot reading,
/// add,
/// way back and shared leave.
pub fn after_reboot_script() -> String {
    let account: String = account_environment();
    return [
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        String::from("b110=/root/changeover/alpha110/monochromatic-git-policy-cli"),
        String::from("boot=$(cat /proc/sys/kernel/random/boot_id)"),
        String::from("echo \"STEP19-CHANGEOVER boot=$boot\""),
        format!("\"{INSTALLED_PROGRAM}\" monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '{NEW_RELEASE}'"),
        String::from("systemctl is-active --quiet zfs-zed.service"),
        String::from("systemctl is-active --quiet reconcile-git-worktree-clone-mounts.service"),
        String::from("grep --quiet \"^before shared$\" /run/git-worktree-clone-mount-propagation/result"),
        String::from("grep --quiet \"^after shared$\" /run/git-worktree-clone-mount-propagation/result"),
        String::from("grep --quiet \"^outcome already-shared$\" /run/git-worktree-clone-mount-propagation/result"),
        format!("findmnt --target {CHECKOUT_PATH} --noheadings --output PROPAGATION | grep --quiet shared"),
        format!("findmnt --target {CHECKOUT_PATH}/.claude/worktrees/wt-dirty --noheadings --output PROPAGATION | grep --quiet shared"),
        account,
        format!("git -C {CHECKOUT_PATH}/.claude/worktrees/wt-dirty status --porcelain=v1 --untracked-files=all > /root/changeover/dirty.status"),
        String::from("grep --quiet \" M base.txt\" /root/changeover/dirty.status"),
        String::from("grep --quiet \"?? work-in-progress.txt\" /root/changeover/dirty.status"),
        format!("grep --quiet \"uncommitted rehearsal work\" {CHECKOUT_PATH}/.claude/worktrees/wt-dirty/work-in-progress.txt"),
        format!("git -C {CHECKOUT_PATH} worktree add --quiet --detach .claude/worktrees/wt-afterreboot"),
        format!("findmnt --target {CHECKOUT_PATH}/.claude/worktrees/wt-afterreboot --noheadings --output SOURCE,PROPAGATION | grep --quiet shared"),
        String::from("echo \"STEP19-CHANGEOVER step7=postboot-shared-dirty-intact\""),
        format!("install --mode=0755 --owner=root --group=root {OLD_COPY} /usr/libexec/monochromatic-git-policy-cli/.exchange-restore-0.6.1-alpha.106"),
        format!("cmp {OLD_COPY} /usr/libexec/monochromatic-git-policy-cli/.exchange-restore-0.6.1-alpha.106"),
        String::from("mv --force /usr/libexec/monochromatic-git-policy-cli/.exchange-restore-0.6.1-alpha.106 /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets"),
        format!("\"{INSTALLED_PROGRAM}\" monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '{OLD_RELEASE}'"),
        format!("\"{INSTALLED_PROGRAM}\" monochromatic-git-policy-cli zfs-root write-boot-units --checkout {CHECKOUT_PATH} --replace"),
        String::from("mkdir --parents /root/rehearsal-state/units-restored"),
        String::from("cp --recursive /etc/systemd/system/checkout-propagation.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service.d /etc/systemd/system/zfs-mount.service.d /root/rehearsal-state/units-restored/"),
        String::from("diff --recursive /root/rehearsal-state/units-before /root/rehearsal-state/units-restored"),
        String::from("systemctl daemon-reload"),
        format!("mount --make-rprivate {CHECKOUT_PATH}"),
        format!("findmnt --target {CHECKOUT_PATH} --noheadings --output PROPAGATION | grep --quiet private"),
        format!("findmnt --target {CHECKOUT_PATH}/.claude/worktrees/wt-dirty --noheadings --output PROPAGATION | grep --quiet private"),
        String::from("systemctl reload reconcile-git-worktree-clone-mounts.service"),
        String::from("grep --quiet \"^before private$\" /run/git-worktree-clone-mount-propagation/result"),
        String::from("grep --quiet \"^after private$\" /run/git-worktree-clone-mount-propagation/result"),
        String::from("grep --quiet \"^outcome already-private$\" /run/git-worktree-clone-mount-propagation/result"),
        format!("git -C {CHECKOUT_PATH}/.claude/worktrees/wt-dirty status --porcelain=v1 --untracked-files=all > /root/changeover/dirty-after-wayback.status"),
        String::from("grep --quiet \" M base.txt\" /root/changeover/dirty-after-wayback.status"),
        String::from("grep --quiet \"?? work-in-progress.txt\" /root/changeover/dirty-after-wayback.status"),
        String::from("echo \"STEP19-CHANGEOVER step8=way-back-old-private\""),
        format!("install --mode=0755 --owner=root --group=root \"$b110\" {INSTALLED_PROGRAM}"),
        format!("\"{INSTALLED_PROGRAM}\" monochromatic-git-policy-cli zfs-root write-boot-units --checkout {CHECKOUT_PATH} --replace"),
        String::from("systemctl daemon-reload"),
        format!("mount --make-rshared {CHECKOUT_PATH}"),
        format!("findmnt --target {CHECKOUT_PATH} --noheadings --output PROPAGATION | grep --quiet shared"),
        String::from("echo \"STEP19-CHANGEOVER restored=shared\""),
        String::from("echo \"STEP19-CHANGEOVER done\""),
    ]
    .join("\n");
}
