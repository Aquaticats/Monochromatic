/**
 The real-pool removal issue 7036 asks for, run in a guest through root's installed copy of this build:

 The build step installs this checkout's release binary as root's handler and links it for ZED.
 This arm makes the checkout shared, enables ZED, writes the account cache pin,
 adds one worktree through the built wrapper and removes it through that wrapper,
 and requires the removal to succeed with the clone gone and the slot no longer mounted,
 which only the handler's unmount reaching it can prove.

 @example
 ```ts
 await theBuiltRemovalArm({ chosen });
 ```
 */

import {
  requireMarkers,
} from '../../bin/mvm-guest-arm-log.ts';
import type {
  GuestFacts,
} from '../../bin/mvm-guest-guest-facts.ts';
import { guest, } from '../../bin/mvm-guest-script.ts';

import {
  armTimeoutMilliseconds,
  checkoutDataset,
  checkoutPath,
  installedProgram,
  openZfsLibrary,
  openZfsPath,
  pool,
  releaseBinary,
} from './fixture.ts';

/**
 The line this arm prints once the removal finished through root's copy.
 */
const builtRemovalMarker =
  'BUILT-REMOVAL root-copy=answered unmount=reached clone=gone slot=unmounted';

/**
 The guest's source-built OpenZFS prefix, whose ZED scans its own zedlet folder.
 */
const zedPrefix = '/opt/openzfs-2.4.4';

/**
 The ZED history event the handler is installed under.
 */
const zedEventName = 'history_event-mount_git_worktree_clone_datasets';

/**
 Run one removal through the built wrapper with root's installed copy of this build as the handler.

 @param chosen - the run's guest and log folder

 @returns the pulled removal log

 @throws GuestDriverError when the removal failed, the clone remains, or the slot stays mounted

 @example
 ```ts
 const pulled = await theBuiltRemovalArm({ chosen });
 ```
 */
export async function theBuiltRemovalArm({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<string> {
  /**
   The script that prepares the checkout, starts ZED on root's installed copy, and removes one worktree.
   */
  const script = [
    'set -eu',
    `export PATH=${openZfsPath}`,
    `export LD_LIBRARY_PATH=${openZfsLibrary}`,
    `if test "$(zfs get -H -o value keystatus ${checkoutDataset})" = unavailable; then zfs load-key ${checkoutDataset}; fi`,
    `if ! findmnt --target ${checkoutPath} --noheadings --output SOURCE | grep --quiet --fixed-strings "${checkoutDataset}"; then zfs mount ${checkoutDataset}; fi`,
    `mount --make-rshared ${checkoutPath}`,
    'install --directory --mode=0755 /etc/zfs/zed.d',
    `install --directory --mode=0755 ${zedPrefix}/etc/zfs/zed.d`,
    `ln --symbolic --force ${installedProgram} /etc/zfs/zed.d/${zedEventName}`,
    `ln --symbolic --force ${installedProgram} ${zedPrefix}/etc/zfs/zed.d/${zedEventName}`,
    'systemctl enable zfs-zed.service',
    'systemctl restart zfs-zed.service',
    `${installedProgram} monochromatic-git-policy-cli zfs-root start-probe > /root/built-removal/start-probe.log 2>&1`,
    `${installedProgram} monochromatic-git-policy-cli zfs-root boot-reconcile > /root/built-removal/boot-reconcile.log 2>&1`,
    'mkdir --parents /root/built-removal/bin /root/built-removal/runtime',
    'chmod 0700 /root/built-removal/runtime',
    `ln --symbolic --force ${releaseBinary} /root/built-removal/bin/git`,
    'export HOME=/root',
    'export XDG_RUNTIME_DIR=/root/built-removal/runtime',
    'export GIT_CONFIG_NOSYSTEM=1',
    'export GIT_CONFIG_GLOBAL=/nonexistent-global-config',
    `if ! /usr/bin/git -C ${checkoutPath} ls-files --error-unmatch .gitignore >/dev/null 2>&1; then printf '/.claude/\\n' > ${checkoutPath}/.gitignore; /usr/bin/git -C ${checkoutPath} add .gitignore; /usr/bin/git -C ${checkoutPath} -c user.name=step19 -c user.email=step19@example.invalid commit --quiet --message 'the built removal arm base'; fi`,
    'export PATH=/root/built-removal/bin:$PATH',
    `if ! zfs list -H -o name ${pool}/user-cache >/dev/null 2>&1; then zfs create -o mountpoint=/root/.cache ${pool}/user-cache; fi`,
    'mount --make-shared /root/.cache 2>/dev/null || true',
    'inode=$(stat --format=%i /root/.cache)',
    'device=$(stat --format=%d /root/.cache)',
    `printf '{"version":"v1","kind":"user-cache-pin","source":"${pool}/user-cache","root-inode":"%s","device":"%s"}\\n' "$inode" "$device" > /var/lib/monochromatic-git-policy-cli/user-cache-pin`,
    'chmod 0644 /var/lib/monochromatic-git-policy-cli/user-cache-pin',
    `git -C ${checkoutPath} worktree add --quiet --detach .claude/worktrees/built-removal`,
    `findmnt --target ${checkoutPath}/.claude/worktrees/built-removal --noheadings --output SOURCE | grep --quiet 'built-removal'`,
    `git -C ${checkoutPath} worktree remove ${checkoutPath}/.claude/worktrees/built-removal > /root/built-removal/remove.log 2>&1 || { cat /root/built-removal/remove.log; exit 1; }`,
    `if zfs list -H -o name ${pool}/ROOT/home/monochromatic-git-worktree-clone-datasets/built-removal >/dev/null 2>&1; then cat /root/built-removal/remove.log; exit 1; fi`,
    `if findmnt --target ${checkoutPath}/.claude/worktrees/built-removal >/dev/null 2>&1; then cat /root/built-removal/remove.log; exit 1; fi`,
    `echo "${builtRemovalMarker}"`,
  ].join('\n',);
  /**
   The whole log the guest wrote, read back out of the log folder.
   */
  const pulled = await guest({
    chosen,
    script,
    log: 'guest-step19-built-removal.log',
    timeoutMilliseconds: armTimeoutMilliseconds,
  },);
  requireMarkers({
    text: pulled,
    markers: [builtRemovalMarker],
    subject: 'the pulled built-removal log',
    because: 'the removal through root\'s installed copy did not finish with the clone gone and the slot unmounted',
  },);
  return pulled;
}
