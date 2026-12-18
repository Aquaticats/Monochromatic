/**
 The root-copy changeover rehearsal in a guest: two published archives, the old root copy's private checkout, the
 four ordered commands, an add and a removal under a post-changeover follower, the root run after, a real reboot, and
 the way back to the old root copy.

 The arm uses the two published release archives so it proves the changeover of the binaries a person has, not a build
 of this worktree. It runs after `layout` has made the pool and checkout, and it leaves the guest with the new root copy
 installed and the checkout shared so a later arm finds the layout healthy.

 @example
 ```ts
 await theChangeover({ chosen });
 ```
 */

import {
  requireMarkers,
} from '../../bin/mvm-guest-arm-log.ts';
import type {
  GuestFacts,
} from '../../bin/mvm-guest-guest-facts.ts';
import { guest, } from '../../bin/mvm-guest-script.ts';

import { rebootTheGuest, } from './boot.ts';
import {
  checkoutPath,
  expectedChangeoverAfterMarkers,
  expectedChangeoverBeforeMarkers,
  openZfsLibrary,
  openZfsPath,
  pool,
  rebootTimeoutMilliseconds,
} from './fixture.ts';

/**
 The first published release whose root copy makes the checkout private.
 */
const oldRelease = '0.6.1-alpha.106';

/**
 The release whose removal unmounts at the slot and needs the checkout shared.
 */
const newRelease = '0.6.1-alpha.110';

/**
 The installation prefix of the source-built OpenZFS whose ZED scans its own zedlet folder.
 */
const zedPrefix = '/opt/openzfs-2.4.4';

/**
 The root-owned program every boot and ZED event starts.
 */
const handler = '/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets';

/**
 The saved old copy beside the handler, which the way back restores.
 */
const oldCopy = '/usr/libexec/monochromatic-git-policy-cli/.provider-before-0.6.1-alpha.110';

/**
 The release's GitHub download URL for the x86_64 archive.
 
 @param release - the release name after `v`
 
 @returns the archive URL
 */
function archiveUrl({ release, }: { readonly release: string; },): string {
  return `https://github.com/Aquaticats/Monochromatic/releases/download/monochromatic-git-policy-cli-v${release}/monochromatic-git-policy-cli-${release}-x86_64-unknown-linux-gnu.tar.gz`;
}

/**
 The release's GitHub download URL for its checksum file.
 
 @param release - the release name after `v`
 
 @returns the checksum URL
 */
function checksumUrl({ release, }: { readonly release: string; },): string {
  return `https://github.com/Aquaticats/Monochromatic/releases/download/monochromatic-git-policy-cli-v${release}/monochromatic-git-policy-cli-${release}-sha256sums.txt`;
}

/**
 The environment the account wrapper commands read inside the guest.
 */
const accountEnvironment = [
  'export HOME=/root',
  'export XDG_RUNTIME_DIR=/root/runtime',
  'export GIT_CONFIG_NOSYSTEM=1',
  'export GIT_CONFIG_GLOBAL=/nonexistent-global-config',
  'export PATH=/root/changeover/account/bin:$PATH',
].join('\n',);

/**
 The script before the reboot: setup, the old root copy, the four changeover steps, one removal under a follower, and
 the root run afterwards.

 @returns the guest shell script
 */
function beforeRebootScript(): string {
  return [
    'set -eu',
    `export PATH=${openZfsPath}`,
    `export LD_LIBRARY_PATH=${openZfsLibrary}`,
    'mkdir --parents /root/changeover /root/runtime /root/rehearsal-state',
    'chmod 0700 /root/runtime',
    // Download both published archives and check each against the release's own checksum file.
    'cd /root/changeover',
    `if ! test -f monochromatic-git-policy-cli-${oldRelease}-x86_64-unknown-linux-gnu.tar.gz; then curl --fail --location --retry 3 --max-time 600 --output monochromatic-git-policy-cli-${oldRelease}-x86_64-unknown-linux-gnu.tar.gz ${archiveUrl({ release: oldRelease, },)}; fi`,
    `if ! test -f alpha106-sums.txt; then curl --fail --location --retry 3 --max-time 600 --output alpha106-sums.txt ${checksumUrl({ release: oldRelease, },)}; fi`,
    `if ! test -f monochromatic-git-policy-cli-${newRelease}-x86_64-unknown-linux-gnu.tar.gz; then curl --fail --location --retry 3 --max-time 600 --output monochromatic-git-policy-cli-${newRelease}-x86_64-unknown-linux-gnu.tar.gz ${archiveUrl({ release: newRelease, },)}; fi`,
    `if ! test -f alpha110-sums.txt; then curl --fail --location --retry 3 --max-time 600 --output alpha110-sums.txt ${checksumUrl({ release: newRelease, },)}; fi`,
    `grep 'x86_64-unknown-linux-gnu.tar.gz' alpha106-sums.txt > alpha106-check.sum`,
    'sha256sum --check --strict alpha106-check.sum',
    `grep 'x86_64-unknown-linux-gnu.tar.gz' alpha110-sums.txt > alpha110-check.sum`,
    'sha256sum --check --strict alpha110-check.sum',
    'mkdir --parents alpha106 alpha110',
    `tar --extract --gzip --file monochromatic-git-policy-cli-${oldRelease}-x86_64-unknown-linux-gnu.tar.gz --directory alpha106 --strip-components=1`,
    `tar --extract --gzip --file monochromatic-git-policy-cli-${newRelease}-x86_64-unknown-linux-gnu.tar.gz --directory alpha110 --strip-components=1`,
    'b106=/root/changeover/alpha106/monochromatic-git-policy-cli',
    'b110=/root/changeover/alpha110/monochromatic-git-policy-cli',
    `"$b106" monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '${oldRelease}'`,
    `"$b110" monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '${newRelease}'`,
    'mkdir --parents /root/changeover/account/bin',
    'ln --symbolic --force "$b106" /root/changeover/account/bin/git',
    // Install the old root copy, make ZED find the handler under the source-built prefix, and start event delivery.
    'install --directory --mode=0755 /usr/libexec/monochromatic-git-policy-cli /etc/zfs/zed.d',
    `install --directory --mode=0755 ${zedPrefix}/etc/zfs/zed.d`,
    `install --mode=0755 --owner=root --group=root "$b106" ${handler}`,
    `ln --symbolic --force ${handler} /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets`,
    `ln --symbolic --force ${handler} ${zedPrefix}/etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets`,
    'systemctl enable zfs-zed.service',
    'systemctl restart zfs-zed.service',
    `"${handler}" monochromatic-git-policy-cli zfs-root record-checkout --checkout ${checkoutPath}`,
    `"${handler}" monochromatic-git-policy-cli zfs-root write-boot-units --checkout ${checkoutPath} --replace`,
    'systemctl daemon-reload',
    'systemctl enable --now reconcile-git-worktree-clone-mounts.service',
    'grep --quiet "^before private$" /run/git-worktree-clone-mount-propagation/result',
    'grep --quiet "^after private$" /run/git-worktree-clone-mount-propagation/result',
    'grep --quiet "^outcome already-private$" /run/git-worktree-clone-mount-propagation/result',
    'echo "STEP19-CHANGEOVER before=private"',
    // A base commit and two old worktrees: one dirty, one clean.
    `printf 'base\\n' > ${checkoutPath}/base.txt`,
    `printf '/.claude/\\n' > ${checkoutPath}/.gitignore`,
    `git -C ${checkoutPath} add base.txt .gitignore`,
    `git -C ${checkoutPath} -c user.name=step19 -c user.email=step19@example.invalid commit --quiet -m 'base for the changeover'`,
    accountEnvironment,
    `git -C ${checkoutPath} worktree add --quiet --detach .claude/worktrees/wt-dirty`,
    `git -C ${checkoutPath} worktree add --quiet --detach .claude/worktrees/wt-other`,
    `printf 'uncommitted rehearsal work\\n\\nuncommitted edit\\n' > ${checkoutPath}/.claude/worktrees/wt-dirty/work-in-progress.txt`,
    `printf 'uncommitted edit\\n' >> ${checkoutPath}/.claude/worktrees/wt-dirty/base.txt`,
    `test -d ${checkoutPath}/.claude/worktrees/wt-dirty/.git || test -f ${checkoutPath}/.claude/worktrees/wt-dirty/.git`,
    `echo "STEP19-CHANGEOVER old=${oldRelease} new=${newRelease}"`,
    // Save the old units and compare their exact text later.
    'mkdir --parents /root/rehearsal-state/units-before',
    'cp --recursive /etc/systemd/system/checkout-propagation.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service.d /etc/systemd/system/zfs-mount.service.d /root/rehearsal-state/units-before/',
    // Step 1: replace root's copy, keeping the old one beside it.
    `cp --preserve=mode,ownership ${handler} ${oldCopy}`,
    `cmp ${handler} ${oldCopy}`,
    `install --mode=0755 --owner=root --group=root "$b110" /usr/libexec/monochromatic-git-policy-cli/.exchange-0.6.1-alpha.110`,
    `cmp "$b110" /usr/libexec/monochromatic-git-policy-cli/.exchange-0.6.1-alpha.110`,
    `mv --force /usr/libexec/monochromatic-git-policy-cli/.exchange-0.6.1-alpha.110 ${handler}`,
    `cmp "$b110" ${handler}`,
    `"${handler}" monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '${newRelease}'`,
    `${oldCopy} monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '${oldRelease}'`,
    'echo "STEP19-CHANGEOVER step1=root-copy-replaced"',
    // Step 2: non-root refuses, then root rewrites the one differing unit.
    'set +e',
    `su --shell /bin/sh ubuntu --command '"${handler}" monochromatic-git-policy-cli zfs-root write-boot-units --checkout ${checkoutPath} --replace' > /root/changeover/nonroot.log 2>&1`,
    'nonroot=$?',
    'set -e',
    'test "$nonroot" = 2',
    'grep --quiet "write-boot-units mode runs as root" /root/changeover/nonroot.log',
    `"${handler}" monochromatic-git-policy-cli zfs-root write-boot-units --checkout ${checkoutPath} --replace`,
    'mkdir --parents /root/rehearsal-state/units-after',
    'cp --recursive /etc/systemd/system/checkout-propagation.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service.d /etc/systemd/system/zfs-mount.service.d /root/rehearsal-state/units-after/',
    'diff --brief --recursive /root/rehearsal-state/units-before /root/rehearsal-state/units-after > /root/changeover/units.diff || true',
    'test "$(grep --count . /root/changeover/units.diff)" = 1',
    'grep --quiet "differ" /root/changeover/units.diff',
    'grep --quiet "checkout-propagation.service" /root/changeover/units.diff',
    'echo "STEP19-CHANGEOVER step2=nonroot-refused units=one-changed"',
    // Step 3: reload the manager.
    'systemctl daemon-reload',
    'test "$(systemctl show --property=NeedDaemonReload --value checkout-propagation.service)" = no',
    'systemctl show --property=Description --value checkout-propagation.service | grep --quiet "shared propagation"',
    'echo "STEP19-CHANGEOVER step3=manager-reloaded"',
    // Step 4: make the checkout and its mounted clones shared.
    `mount --make-rshared ${checkoutPath}`,
    `findmnt --target ${checkoutPath} --noheadings --output PROPAGATION | grep --quiet shared`,
    `findmnt --target ${checkoutPath}/.claude/worktrees/wt-dirty --noheadings --output PROPAGATION | grep --quiet shared`,
    'echo "STEP19-CHANGEOVER step4=shared"',
    // Step 5: add via the new wrapper, a post-changeover follower, the cache pin, and a removal.
    'ln --symbolic --force "$b110" /root/changeover/account/bin/git',
    `git -C ${checkoutPath} worktree add --quiet --detach .claude/worktrees/wt-after`,
    `findmnt --target ${checkoutPath}/.claude/worktrees/wt-after --noheadings --output SOURCE | grep --quiet 'wt-after'`,
    `setsid unshare --user --map-root-user --mount --propagation slave sleep 300 </dev/null >/dev/null 2>&1 & echo $! > /root/changeover/follower.pid`,
    'follower=$(cat /root/changeover/follower.pid)',
    'tries=0; until grep --quiet "worktrees/wt-after " /proc/$follower/mountinfo 2>/dev/null; do tries=$((tries+1)); test "$tries" -lt 100 || exit 1; sleep 0.2; done',
    `if ! zfs list -H -o name ${pool}/user-cache >/dev/null 2>&1; then zfs create -o mountpoint=/root/.cache ${pool}/user-cache; fi`,
    'mount --make-shared /root/.cache 2>/dev/null || true',
    'inode=$(stat --format=%i /root/.cache)',
    'device=$(stat --format=%d /root/.cache)',
    `printf '{"version":"v1","kind":"user-cache-pin","source":"${pool}/user-cache","root-inode":"%s","device":"%s"}\\n' "$inode" "$device" > /var/lib/monochromatic-git-policy-cli/user-cache-pin`,
    'chmod 0644 /var/lib/monochromatic-git-policy-cli/user-cache-pin',
    `git -C ${checkoutPath} worktree remove ${checkoutPath}/.claude/worktrees/wt-after > /root/changeover/remove.log 2>&1`,
    `if zfs list -H -o name ${pool}/ROOT/home/monochromatic-git-worktree-clone-datasets/wt-after >/dev/null 2>&1; then cat /root/changeover/remove.log; exit 1; fi`,
    `if grep --quiet "worktrees/wt-after " /proc/$follower/mountinfo 2>/dev/null; then cat /root/changeover/remove.log; exit 1; fi`,
    'echo "STEP19-CHANGEOVER step5=add-remove-done"',
    // Step 6: the root run after the changeover records an already-shared checkout.
    'systemctl reload reconcile-git-worktree-clone-mounts.service',
    'grep --quiet "^before shared$" /run/git-worktree-clone-mount-propagation/result',
    'grep --quiet "^after shared$" /run/git-worktree-clone-mount-propagation/result',
    'grep --quiet "^outcome already-shared$" /run/git-worktree-clone-mount-propagation/result',
    'echo "STEP19-CHANGEOVER step6=root-run-already-shared"',
    'echo "STEP19-CHANGEOVER before-done"',
  ].join('\n',);
}

/**
 The script after the reboot: read the boot, add a worktree, exercise the way back, and leave the new root copy shared.

 @returns the guest shell script
 */
function afterRebootScript(): string {
  return [
    'set -eu',
    `export PATH=${openZfsPath}`,
    `export LD_LIBRARY_PATH=${openZfsLibrary}`,
    `b110=/root/changeover/alpha110/monochromatic-git-policy-cli`,
    'boot=$(cat /proc/sys/kernel/random/boot_id)',
    'echo "STEP19-CHANGEOVER boot=$boot"',
    // Step 7: a real boot kept the new root copy, the shared checkout and the dirty worktree.
    `"${handler}" monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '${newRelease}'`,
    'systemctl is-active --quiet zfs-zed.service',
    'systemctl is-active --quiet reconcile-git-worktree-clone-mounts.service',
    'grep --quiet "^before shared$" /run/git-worktree-clone-mount-propagation/result',
    'grep --quiet "^after shared$" /run/git-worktree-clone-mount-propagation/result',
    'grep --quiet "^outcome already-shared$" /run/git-worktree-clone-mount-propagation/result',
    `findmnt --target ${checkoutPath} --noheadings --output PROPAGATION | grep --quiet shared`,
    `findmnt --target ${checkoutPath}/.claude/worktrees/wt-dirty --noheadings --output PROPAGATION | grep --quiet shared`,
    accountEnvironment,
    `git -C ${checkoutPath}/.claude/worktrees/wt-dirty status --porcelain=v1 --untracked-files=all > /root/changeover/dirty.status`,
    'grep --quiet " M base.txt" /root/changeover/dirty.status',
    'grep --quiet "?? work-in-progress.txt" /root/changeover/dirty.status',
    `grep --quiet "uncommitted rehearsal work" ${checkoutPath}/.claude/worktrees/wt-dirty/work-in-progress.txt`,
    `git -C ${checkoutPath} worktree add --quiet --detach .claude/worktrees/wt-afterreboot`,
    `findmnt --target ${checkoutPath}/.claude/worktrees/wt-afterreboot --noheadings --output SOURCE,PROPAGATION | grep --quiet shared`,
    'echo "STEP19-CHANGEOVER step7=postboot-shared-dirty-intact"',
    // Step 8: the way back with the saved old copy and the old units.
    `install --mode=0755 --owner=root --group=root ${oldCopy} /usr/libexec/monochromatic-git-policy-cli/.exchange-restore-0.6.1-alpha.106`,
    `cmp ${oldCopy} /usr/libexec/monochromatic-git-policy-cli/.exchange-restore-0.6.1-alpha.106`,
    `mv --force /usr/libexec/monochromatic-git-policy-cli/.exchange-restore-0.6.1-alpha.106 ${handler}`,
    `"${handler}" monochromatic-git-policy-cli zfs-root --version | grep --fixed-strings '${oldRelease}'`,
    `"${handler}" monochromatic-git-policy-cli zfs-root write-boot-units --checkout ${checkoutPath} --replace`,
    'mkdir --parents /root/rehearsal-state/units-restored',
    'cp --recursive /etc/systemd/system/checkout-propagation.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service /etc/systemd/system/reconcile-git-worktree-clone-mounts.service.d /etc/systemd/system/zfs-mount.service.d /root/rehearsal-state/units-restored/',
    'diff --recursive /root/rehearsal-state/units-before /root/rehearsal-state/units-restored',
    'systemctl daemon-reload',
    `mount --make-rprivate ${checkoutPath}`,
    `findmnt --target ${checkoutPath} --noheadings --output PROPAGATION | grep --quiet private`,
    `findmnt --target ${checkoutPath}/.claude/worktrees/wt-dirty --noheadings --output PROPAGATION | grep --quiet private`,
    'systemctl reload reconcile-git-worktree-clone-mounts.service',
    'grep --quiet "^before private$" /run/git-worktree-clone-mount-propagation/result',
    'grep --quiet "^after private$" /run/git-worktree-clone-mount-propagation/result',
    'grep --quiet "^outcome already-private$" /run/git-worktree-clone-mount-propagation/result',
    `git -C ${checkoutPath}/.claude/worktrees/wt-dirty status --porcelain=v1 --untracked-files=all > /root/changeover/dirty-after-wayback.status`,
    'grep --quiet " M base.txt" /root/changeover/dirty-after-wayback.status',
    'grep --quiet "?? work-in-progress.txt" /root/changeover/dirty-after-wayback.status',
    'echo "STEP19-CHANGEOVER step8=way-back-old-private"',
    // Leave the guest with the new root copy and a shared checkout for any later arm.
    `install --mode=0755 --owner=root --group=root "$b110" ${handler}`,
    `"${handler}" monochromatic-git-policy-cli zfs-root write-boot-units --checkout ${checkoutPath} --replace`,
    'systemctl daemon-reload',
    `mount --make-rshared ${checkoutPath}`,
    `findmnt --target ${checkoutPath} --noheadings --output PROPAGATION | grep --quiet shared`,
    'echo "STEP19-CHANGEOVER restored=shared"',
    'echo "STEP19-CHANGEOVER done"',
  ].join('\n',);
}

/**
 Run the changeover rehearsal in the guest: before the reboot, reboot, and after it.

 @param chosen - the run's guest and log folder
 
 @throws GuestDriverError naming the refused step or marker
 
 @example
 ```ts
 await theChangeover({ chosen });
 ```
 */
export async function theChangeover({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<void> {
  /**
   The pulled log of the arm's first half, which must prove the old root copy and the four changeover steps.
   */
  const before: string = await guest({
    chosen,
    script: beforeRebootScript(),
    log: 'guest-step19-changeover-before.log',
    timeoutMilliseconds: rebootTimeoutMilliseconds,
  },);
  requireMarkers({
    text: before,
    markers: expectedChangeoverBeforeMarkers,
    subject: 'the pulled changeover-before log',
    because: 'the guest ran the arm without proving the old root copy and the four changeover steps',
  },);
  await rebootTheGuest({ chosen, },);
  /**
   The pulled log after the reboot, which must prove the boot after the changeover and the way back.
   */
  const after: string = await guest({
    chosen,
    script: afterRebootScript(),
    log: 'guest-step19-changeover-after.log',
    timeoutMilliseconds: rebootTimeoutMilliseconds,
  },);
  requireMarkers({
    text: after,
    markers: expectedChangeoverAfterMarkers,
    subject: 'the pulled changeover-after log',
    because: 'the guest ran the arm without proving the boot after the changeover and the way back',
  },);
}
