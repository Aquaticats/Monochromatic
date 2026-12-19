/**
 The guest side of the step 19 layout: the design's two datasets on a file-backed pool, the dataset whose mountpoint lies
 inside the checkout, the store the clone records live in, the root-owned configuration, the grants the add route's
 preflight reads, one Git history at the checkout path, and the provider units a boot imports and mounts the pool with.

 The boot image and migration backup share a directory. Neither setup may clear an earlier run's files.

 The provider units are the OpenZFS release's own texts, from the tree the recipe built: the design's provider is
 `zfs-mount.service` (V1), and a boot that never ran it is what the failed-boot arms are about.

 @example
 ```ts
 await guestLayout({ chosen });
 ```
 */

import { shellQuote, } from '../../bin/mvm-guest-command-line.ts';
import type { GuestFacts, } from '../../bin/mvm-guest-guest-facts.ts';
import { guest, } from '../../bin/mvm-guest-script.ts';

import { buildInGuest, } from './build.ts';
import {
  releaseBinary as theReleaseBinary,
  checkoutDataset,
  checkoutPath,
  containerDataset,
  directChildDataset,
  directChildMountpoint,
  keyUnit,
  fixtureRoot,
  nestedDataset,
  nestedMountpoint,
  openZfsLibrary,
  openZfsPath,
  openZfsSbin,
  openZfsSource,
  pool,
  slot
} from './fixture.ts';


/**
 The prefix OpenZFS 2.4.4 is installed under, which the provider units' own `ExecStart`, `ExecStartPre` and
 `ConditionFileNotEmpty` lines name.
 */
export const installedOpenZfsPrefix: string = openZfsSbin.endsWith('/sbin',)
  ? openZfsSbin.slice(
    0,
    -'/sbin'.length,
  )
  : openZfsSbin;

/**
 The tree above the nested dataset's mountpoint, which the mode that mounts it never makes.
 */
const nestedMountpointTree: string = nestedMountpoint.slice(
  0,
  nestedMountpoint.lastIndexOf('/'),
);

/**
 The pool's cache file, at the path the release's own `zfs-import-cache.service` reads.

 Why here and not the build tree: the unit this file installs is the one `configure` generated, whose
 `ConditionFileNotEmpty=` and `ExecStart=` both name the installed prefix. A cache file written anywhere else leaves
 that service skipped, so the boot imports no pool, mounts no checkout, and the gate's probe refuses the whole
 reconciliation (`the probe's checkout could not be told: no mount in this process's own mount table is an instance of
 the checkout dataset`).
 */
export const poolCacheFile: string = `${installedOpenZfsPrefix}/etc/zfs/zpool.cache`;

/**
 The folder the store's slots recorded inside the guest, which the add route writes.
 */
export const storeFolder = '/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities';

/**
 The checkout record the root mode writes, which the descendant mode reads.
 */
export const checkoutRecord = '/var/lib/monochromatic-git-policy-cli/git-worktree-clone-checkout.json';

/**
 The root-owned handler configuration.
 */
export const configurationPath = '/etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc';

/**
 Refuse to reuse another run's pool or files, including a dangling link.
 Both callers use `set -eu` so a failed inventory stops setup before it creates anything.

 @param name - exact pool name this step would create

 @param paths - guest paths which must be absent before a new run

 @returns shell lines to run before reserving the new fixture directory

 @example
 ```ts
 const checks = requireFreshPool({ name: pool, paths: [fixtureRoot] });
 ```
 */
export function requireFreshPool({
  name,
  paths,
}: {
  readonly name: string;
  readonly paths: readonly string[];
},): readonly string[] {
  /**
   Match a whole line even when the boot name is a prefix of the migration pool.
   */
  const match = shellQuote(`\n${name}\n`,);
  /**
   A path can be in use even when the pool is exported or its creation failed.
   */
  const words = paths.map(function quotePath(path,) {
    return shellQuote(path,);
  },);
  return [
    'names=$(zpool list -H -o name)',
    `case "\n$names\n" in *${match}*)`,
    `  echo ${shellQuote(`Pool ${name} already exists. Inspect it with zpool status -P and use a fresh guest.`,)} >&2`,
    '  exit 1 ;;',
    'esac',
    `for place in ${words.join(' ',)}; do`,
    '  if test -e "$place" || test -L "$place"; then',
    '    echo "Keeping existing path $place. Inspect the fixture and use a fresh guest." >&2',
    '    exit 1',
    '  fi',
    'done',
  ];
}

/**
 Build the design's layout on the guest's own disk, leaving any earlier run intact.

 @param chosen - the run's guest and log folder

 @throws GuestDriverError naming the step that refused

 @example
 ```ts
 await guestLayout({ chosen });
 ```
 */
export async function guestLayout({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<void> {
  /**
   The design's layout, dataset by dataset, with the provider's own units and the history a clone may be made of.
   */
  const script = [
    'set -eu',
    `export PATH=${openZfsPath}`,
    `export LD_LIBRARY_PATH=${openZfsLibrary}`,
    ...requireFreshPool({
      name: pool,
      paths: [fixtureRoot,],
    },),
    `mkdir ${fixtureRoot} ${fixtureRoot}/home-underlay`,
    `chmod 0755 ${fixtureRoot} ${fixtureRoot}/home-underlay`,
    `truncate --size 2G ${fixtureRoot}/pool.img`,
    `head --bytes 32 /dev/urandom > ${fixtureRoot}/checkout-key`,
    `sync ${fixtureRoot}/pool.img ${fixtureRoot}/checkout-key`,
    // The cachefile is the one the release's own `zfs-import-cache.service` reads, so a boot imports this pool without a
    // person naming it.
    // The cached image can expose /etc/zfs at the recipe's installation prefix.
    // The same inode named by two cache paths was left empty during pool creation.
    `cache_path=$(readlink --canonicalize ${poolCacheFile})`,
    `zpool create -o cachefile="$cache_path" -O mountpoint=none ${pool} ${fixtureRoot}/pool.img`,
    `zfs create -o mountpoint=none ${pool}/ROOT`,
    `zfs create -o mountpoint=none ${pool}/ROOT/home`,
    // The checkout dataset carries the project's own `snapdir` value (2026-11-23) and the key of the encrypted pool's
    // dataset, whose file a boot loads without a person.
    `zfs create -o mountpoint=${checkoutPath} -o snapdir=disabled -o encryption=aes-256-gcm -o keyformat=raw -o keylocation=file://${fixtureRoot}/checkout-key ${checkoutDataset}`,
    `mount --make-rprivate ${checkoutPath}`,
    `zfs create -o mountpoint=legacy -o canmount=off -o setuid=off -o devices=off -o snapdir=disabled ${containerDataset}`,
    // The dataset inside the checkout is `canmount=noauto`, which V4 sets so `zfs mount -a` leaves it to the unit that
    // runs after the gate.
    `zfs create -o mountpoint=${nestedMountpoint} -o canmount=noauto ${nestedDataset}`,
    // `canmount=noauto` already kept it unmounted, and an unmount of a dataset that is not mounted is a refusal.
    `zfs unmount ${nestedDataset} || true`,
    // The second nested dataset, whose mountpoint is a direct child of the checkout. No folder is made for it: the mode
    // creates the missing last component, and that creation is half of what the boot arm holds.
    `zfs create -o mountpoint=${directChildMountpoint} -o canmount=noauto ${directChildDataset}`,
    `zfs unmount ${directChildDataset} || true`,
    `zfs create -o mountpoint=/var/lib/monochromatic-git-policy-cli ${pool}/store`,
    // The store the root-run setup, sweep and adoption modes write their records in, which
    // `publish_parent_identity_under_root_control` refuses as `Missing { path: ... }` when it is not there. Its owner and
    // mode are the release's own terms (`slot_identity_store_control.rs`, `STORE_OWNER` and `STORE_FOLDER_MODE`): root's,
    // and writable by root alone.
    `install --directory --owner=root --group=root --mode=0755 ${storeFolder}`,
    // The start probe's own source, which the probe refuses the whole route without: it answers `blocked` and names this
    // dataset when the pool holds none (`this release carries no setup that creates it`), and a blocked record refuses
    // every managed attach.
    `zfs create -o mountpoint=legacy -o canmount=off ${pool}/nosnap`,
    `zfs create -o mountpoint=legacy -o canmount=off ${pool}/nosnap/git-worktree-probe`,
    `zfs snapshot ${pool}/nosnap/git-worktree-probe@ready`,
    // The tree above the nested dataset's mountpoint, which `mount-path-descendant` never makes: it creates the last
    // component and no tree above it (`mount_path_descendant_mode_refusals.rs`, `mountpoint-unusable`).
    `mkdir --parents ${nestedMountpointTree}`,
    `git -C ${checkoutPath} init --quiet --initial-branch=main`,
    `git -C ${checkoutPath} -c user.name=step19 -c user.email=step19@example.invalid commit --quiet --allow-empty -m 'the step 19 guest layout'`,
    `mkdir --parents ${checkoutPath}/.claude/worktrees`,
    `chmod 0755 ${checkoutPath}/.claude ${checkoutPath}/.claude/worktrees`,
    // The design's scoped delegation, which the add route's preflight refuses an add without.
    `zfs allow -l -u 0 snapshot ${checkoutDataset}`,
    `zfs allow -d -u 0 clone,mount,destroy ${checkoutDataset}`,
    `zfs allow -l -u 0 create,mount ${containerDataset}`,
    `zfs allow -d -u 0 mount,destroy,userprop ${containerDataset}`,
    'mkdir --parents /etc/monochromatic-git-policy-cli',
    `cat > ${configurationPath} <<'JSONC'`,
    '{',
    `  // written by plan step 19's guest layout`,
    '  "cloneMounts": {',
    `    "checkout": "${checkoutPath}",`,
    `    "checkoutDataset": "${checkoutDataset}",`,
    `    "parent": "${containerDataset}"`,
    '  }',
    '}',
    'JSONC',
    `chmod 0644 ${configurationPath}`,
    `chown root:root ${configurationPath}`,
    // The provider: the release's own texts, and the targets that pull them at boot.
    `install --mode=0644 ${openZfsSource}/etc/systemd/system/zfs-mount.service /etc/systemd/system/zfs-mount.service`,
    `install --mode=0644 ${openZfsSource}/etc/systemd/system/zfs-import-cache.service /etc/systemd/system/zfs-import-cache.service`,
    `install --mode=0644 ${openZfsSource}/etc/systemd/system/zfs-import.target /etc/systemd/system/zfs-import.target`,
    `install --mode=0644 ${openZfsSource}/etc/systemd/system/zfs.target /etc/systemd/system/zfs.target`,
    String.raw`printf "zfs\n" > /etc/modules-load.d/zfs.conf`,
    // The recipe installs the release it builds under `extra/`, and modprobe searches `kernel/` before `extra/`, so a
    // boot loads Ubuntu's own 2.2.2 module and the route's compatibility gate refuses every raw request. Copying the
    // built modules under `updates/` puts them first, and both of them are copied: the built `zfs` refuses to insert
    // against the image's own `spl`, whose symbols are another version (`zfs: disagrees about version of symbol
    // __cv_destroy`, then `zfs: Unknown symbol __cv_destroy (err -22)`), and `/dev/zfs` never appears.
    `modules=/lib/modules/$(uname --kernel-release)`,
    `mkdir --parents "$modules/updates"`,
    `cp "$modules/extra/zfs.ko" "$modules/updates/zfs.ko"`,
    `cp "$modules/extra/spl.ko" "$modules/updates/spl.ko"`,
    // One index write after both are there, so what a boot resolves for either name is the built module.
    'depmod --all',
    // What this boot would load is the built module, by the kernel's own index rather than by this script's folder.
    'test "$(modinfo --field filename zfs)" = "$modules/updates/zfs.ko"',
    'test "$(modinfo --field filename spl)" = "$modules/updates/spl.ko"',
    // The loaded module must be the one the recipe built: the guest's own 2.2.2 refuses `snapdir=disabled`, and the
    // route's gate refuses every raw request against a module whose layout it cannot read.
    // An in-use module can refuse removal. Setup keeps the existing pools intact.
    'module="$modules/updates/zfs.ko"',
    'spl="$modules/updates/spl.ko"',
    'if test "$(cat /sys/module/zfs/version 2>/dev/null)" != "$(modinfo --field version "$module")"; then',
    '  modprobe --remove zfs 2>/dev/null || true',
    // This build keeps `spl` in a module of its own, and `zfs` refuses to insert without it.
    '  modprobe --quiet spl 2>/dev/null || insmod "$spl"',
    '  insmod "$module"',
    'fi',
    'test "$(cat /sys/module/zfs/version)" = "$(modinfo --field version "$module")"',
    // A stand-in for the key provider a packaged OpenZFS ships (`zfs-load-key.service` on Debian and Ubuntu), under a
    // name this guest's own systemd does not mask. It is a stand-in, and no claim about a packaged unit's text rests on
    // it.
    String.raw`printf '%s\n' '# The key provider this guest has, standing in for the packaged zfs-load-key.service.' '[Unit]' 'Description=Load the ZFS keys this boot can load (stand-in for the packaged unit)' 'DefaultDependencies=no' 'After=zfs-import.target' 'Before=zfs-mount.service' 'ConditionPathIsDirectory=/sys/module/zfs' '' '[Service]' 'Type=oneshot' 'RemainAfterExit=yes' 'ExecStart=/opt/openzfs-2.4.4/sbin/zfs load-key -a' '' '[Install]' 'WantedBy=zfs.target' > /etc/systemd/system/${keyUnit}`,
    `chmod 0644 /etc/systemd/system/${keyUnit}`,
    'systemctl daemon-reload',
    // `zfs-import-cache.service` is `WantedBy=zfs-import.target` and the target is `WantedBy=zfs.target`, so both
    // symlinks are needed: enabling the service alone leaves the target, and with it the import, unpulled at boot
    // (`zfs-import.target` reads `UnitFileState=disabled` and `zfs.target` lists neither).
    `systemctl enable zfs.target zfs-import.target zfs-import-cache.service ${keyUnit} zfs-mount.service`,
    `test -s ${poolCacheFile}`,
    `zfs list -H -o name,mountpoint,mounted,canmount -r ${pool}`,
    `zfs get -H -o property,value,source snapdir ${containerDataset} ${checkoutDataset}`,
    `findmnt --list --noheadings --output TARGET,SOURCE --type zfs | grep --fixed-strings "${checkoutPath}"`,
    // The two modules a boot will load, as the kernel's own index resolves them: a reading after a reboot compares what
    // the boot loaded with the version named here.
    `echo "STEP19-LAYOUT pool-cache-file=${poolCacheFile}"`,
    `echo "STEP19-LAYOUT modules zfs-version=$(cat /sys/module/zfs/version) zfs-file=$(modinfo --field filename zfs) spl-file=$(modinfo --field filename spl)"`,
    `echo "STEP19-LAYOUT checkout=${checkoutPath} container=${containerDataset} nested=${nestedMountpoint} slot=${slot}"`,
    `echo "STEP19-LAYOUT direct=${directChildMountpoint}"`,
  ].join('\n',);
  await guest({
    chosen,
    script,
    log: 'guest-step19-layout.log',
    timeoutMilliseconds: 600_000,
  },);
}

/**
 Install the release build at the root-owned path every unit line names, link it for ZED, and print the words that carry
 no mode.

 This is the runbook's own step, run against the build this guest made, so the units are parsed and started against the
 bytes a person would install.

 @param chosen - the run's guest and log folder

 @param releaseBinary - the built release executable inside the guest

 @returns the words that carry no mode, which name the release the installed bytes came from

 @throws GuestDriverError naming the step that refused

 @example
 ```ts
 await installTheProgram({ chosen, releaseBinary: '/opt/…/target/release/monochromatic-git-policy-cli' });
 ```
 */
export async function installTheProgram({
  chosen,
  releaseBinary,
}: {
  readonly chosen: GuestFacts;
  readonly releaseBinary: string;
},): Promise<string> {
  /**
   The runbook's install step, run against the build this guest made.
   */
  const script = [
    'set -eu',
    'install --directory --mode=0755 /usr/libexec/monochromatic-git-policy-cli',
    'install --directory --mode=0755 /etc/zfs/zed.d',
    `install --mode=0755 --owner=root --group=root ${releaseBinary} /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets`,
    'ln --symbolic --force /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets',
    '/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets monochromatic-git-policy-cli zfs-root --version',
  ].join('\n',);
  return await guest({
    chosen,
    script,
    log: 'guest-step19-program.log',
    timeoutMilliseconds: 300_000,
  },);
}

/**
 Record the checkout with the wrapper's own root mode, which proves the path, dataset, GUID, container and pool against
 the kernel before it writes them.

 @param chosen - the run's guest and log folder

 @throws GuestDriverError naming the step that refused

 @example
 ```ts
 await recordTheCheckout({ chosen });
 ```
 */
export async function recordTheCheckout({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<void> {
  /**
   The root mode that proves the checkout against the kernel before it writes what it found.
   */
  const script = [
    'set -eu',
    `export PATH=${openZfsPath}`,
    `export LD_LIBRARY_PATH=${openZfsLibrary}`,
    // The checkout path must be the dataset's own mountpoint when the mode proves it: a path that fell through to the
    // home tree answers `checkout-not-on-zfs` and records nothing.
    `if test "$(zfs get -H -o value keystatus ${checkoutDataset})" = unavailable; then zfs load-key ${checkoutDataset}; fi`,
    `if ! findmnt --target ${checkoutPath} --noheadings --output SOURCE | grep --quiet --fixed-strings "${checkoutDataset}"; then zfs mount ${checkoutDataset}; mount --make-rprivate ${checkoutPath}; fi`,
    `/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets monochromatic-git-policy-cli zfs-root record-checkout --checkout ${checkoutPath}`,
    `cat ${checkoutRecord}`,
    `ls -la ${storeFolder} 2>/dev/null || true`,
  ].join('\n',);
  await guest({
    chosen,
    script,
    log: 'guest-step19-record-checkout.log',
    timeoutMilliseconds: 300_000,
  },);
}

/**
 Build the crate in the guest, then install the release program and record the checkout, which every arm after it needs.

 @param chosen - the run's guest and log folder

 @throws GuestDriverError naming the step that refused

 @example
 ```ts
 await buildAndInstall({ chosen });
 ```
 */
export async function buildAndInstall({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<void> {
  await buildInGuest({ chosen, },);
  await installTheProgram({
    chosen,
    releaseBinary: theReleaseBinary,
  },);
  await recordTheCheckout({ chosen, },);
}
