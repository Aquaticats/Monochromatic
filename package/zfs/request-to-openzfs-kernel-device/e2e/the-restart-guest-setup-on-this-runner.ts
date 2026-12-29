// The fixture, container and phase scripts one restarted guest test runs on this GitHub runner.
//
// What:  the paths, the rootfs the container boots from, the layout that makes the step 19 pool, the container start
//        and restart, and the test phase commands.
// Why here: the check that drives the reboot arm reads one place for every path and shell line, so the layout and the
//        phases cannot drift from the constants the boot test asserts.

import {
  OPENZFS_PREFIX,
} from './the-guest-and-openzfs-paths.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';

//region The names one restarted module reads

/**
 The full library test name of the boot arm that orders a real boot in a guest.
 */
export const RESTART_GUEST_TEST: string = [
  'the_programs_a_machine_start_runs_and_the_dataset_it_reads',
  '::the_boot_units_that_reconcile_zfs_clones::guest_tests::reboot_tests',
  '::the_plan_the_setup_writes_orders_a_real_boot_in_a_guest',
].join('',);

/**
 The podman container the guest's systemd boots in.
 */
export const GUEST_CONTAINER: string = 'zfs-restart-guest';

/**
 The exploded rootfs folder the container boots from.
 */
export const GUEST_ROOTFS: string = '/var/lib/zfs-restart-guest';

/**
 The host folder the container reads the built test and release binaries from.
 */
export const GUEST_RUNNER_FOLDER: string = '/opt/zfs-restart-runner';

/**
 The library test binary inside the container.
 */
export const GUEST_TEST_BINARY: string = `${GUEST_RUNNER_FOLDER}/lib-test-binary`;

/**
 The built release binary inside the container.
 */
export const GUEST_RELEASE_BINARY: string = `${GUEST_RUNNER_FOLDER}/monochromatic-git-policy-cli`;

/**
 The root-owned handler path every boot plan unit names.
 */
export const INSTALLED_PROGRAM: string =
  '/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets';

/**
 The fixture root the pool image and key live under.
 */
export const FIXTURE_ROOT: string = '/var/lib/zfs-step19-fixture';

/**
 The pool the boot arm's layout builds.
 */
export const POOL: string = 'zfsstep19';

/**
 The checkout dataset the pool serves.
 */
export const CHECKOUT_DATASET: string = `${POOL}/ROOT/home/monochromatic-git-checkout`;

/**
 The unmounted clone container.
 */
export const CONTAINER_DATASET: string = `${POOL}/ROOT/home/monochromatic-git-worktree-clone-datasets`;

/**
 The dataset whose mountpoint lies inside the checkout.
 */
export const NESTED_DATASET: string = `${POOL}/ROOT/home/vm-builder-output`;

/**
 The second nested dataset whose mountpoint is a direct child of the checkout.
 */
export const DIRECT_CHILD_DATASET: string = `${POOL}/ROOT/home/nested-output`;

/**
 The checkout path the pool serves.
 */
export const CHECKOUT_PATH: string = `${FIXTURE_ROOT}/home-underlay/monochromatic-git-checkout`;

/**
 The folder the checkout path falls through to while unmounted.
 */
export const UNDERLAY: string = `${FIXTURE_ROOT}/home-underlay`;

/**
 The nested dataset's mountpoint inside the checkout.
 */
export const NESTED_MOUNTPOINT: string = `${CHECKOUT_PATH}/package/vm-builder/cli/output`;

/**
 The direct child dataset's mountpoint.
 */
export const DIRECT_CHILD_MOUNTPOINT: string = `${CHECKOUT_PATH}/nested-output`;

/**
 The stand-in key provider unit name.
 */
export const KEY_UNIT: string = 'zfs-key-provider-stand-in.service';

/**
 The pool cache file the import unit reads.
 */
export const POOL_CACHE_FILE: string = `${OPENZFS_PREFIX}/etc/zfs/zpool.cache`;

/**
 The hostname the guest container answers on.
 */
export const GUEST_HOSTNAME: string = 'guest-a';

/**
 The OpenZFS program and library paths inside the container.
 */
export const OPEN_ZFS_PATH: string =
  `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;

/**
 The OpenZFS library folder inside the container.
 */
export const OPEN_ZFS_LIBRARY: string = `${OPENZFS_PREFIX}/lib`;

//endregion The names one restarted module reads

//region Building the rootfs and container

/**
 The script that builds the container's exploded rootfs from this runner's own Ubuntu userspace.

 @returns the shell script text

 @example
 ```ts
 rootfsScript();
 ```
 */
export function rootfsScript(): string {
  return [
    'set -eu',
    `rm --recursive --force ${GUEST_ROOTFS}`,
    `mkdir --parents ${GUEST_ROOTFS}/etc ${GUEST_ROOTFS}/var ${GUEST_ROOTFS}/run ${GUEST_ROOTFS}/tmp ${GUEST_ROOTFS}/root ${GUEST_ROOTFS}/opt ${GUEST_ROOTFS}/home ${GUEST_ROOTFS}/proc ${GUEST_ROOTFS}/sys ${GUEST_ROOTFS}/dev ${GUEST_ROOTFS}/usr`,
    `chmod 0777 ${GUEST_ROOTFS}/tmp`,
    `ln --symbolic usr/lib ${GUEST_ROOTFS}/lib`,
    `ln --symbolic usr/bin ${GUEST_ROOTFS}/bin`,
    `ln --symbolic usr/sbin ${GUEST_ROOTFS}/sbin`,
    `ln --symbolic usr/lib64 ${GUEST_ROOTFS}/lib64`,
    `cp --archive /etc/. ${GUEST_ROOTFS}/etc/`,
    `rm --force ${GUEST_ROOTFS}/etc/machine-id`,
    `: > ${GUEST_ROOTFS}/etc/machine-id`,
    `rm --recursive --force ${GUEST_ROOTFS}/etc/systemd/system ${GUEST_ROOTFS}/etc/systemd/user`,
    `mkdir --parents ${GUEST_ROOTFS}/etc/systemd/system ${GUEST_ROOTFS}/etc/systemd/system/multi-user.target.wants`,
    `: > ${GUEST_ROOTFS}/etc/fstab`,
    `: > ${GUEST_ROOTFS}/etc/crypttab`,
    `echo ${GUEST_HOSTNAME} > ${GUEST_ROOTFS}/etc/hostname`,
    `mkdir --parents ${GUEST_ROOTFS}/var/lib/monochromatic-git-policy-cli ${GUEST_ROOTFS}/var/log/journal`,
    `mkdir --parents ${GUEST_ROOTFS}/etc/monochromatic-git-policy-cli`,
    `mkdir --parents ${FIXTURE_ROOT} ${FIXTURE_ROOT}/home-underlay`,
    `chmod 0755 ${FIXTURE_ROOT} ${FIXTURE_ROOT}/home-underlay`,
    `rm --recursive --force ${FIXTURE_ROOT}/pool.img ${FIXTURE_ROOT}/checkout-key`,
    `rm --force ${POOL_CACHE_FILE}`,
    `mkdir --parents $(dirname ${POOL_CACHE_FILE})`,
    `rm --recursive --force ${GUEST_RUNNER_FOLDER}`,
    `mkdir --parents ${GUEST_RUNNER_FOLDER}`,
    `install --directory --mode=0755 /usr/libexec/monochromatic-git-policy-cli`,
    `install --directory --mode=0755 /etc/zfs/zed.d`,
    `mkdir --parents /opt/mvm-dev-tools`,
  ].join('\n',);
}

/**
 The podman arguments that start the container with its own systemd and this fixture mounted in it.

 @returns the argument words

 @example
 ```ts
 containerRunArguments();
 ```
 */
export function containerRunArguments(): readonly string[] {
  return [
    '--detach',
    '--name',
    GUEST_CONTAINER,
    '--rootfs',
    '--privileged',
    '--systemd=always',
    '--hostname',
    GUEST_HOSTNAME,
    '--volume',
    '/usr:/usr:ro',
    '--volume',
    `/root/zfs-2.4.4:/root/zfs-2.4.4:ro`,
    '--volume',
    `${OPENZFS_PREFIX}:${OPENZFS_PREFIX}:rw`,
    '--volume',
    '/opt/mvm-dev-tools:/opt/mvm-dev-tools:ro',
    '--volume',
    `${GUEST_RUNNER_FOLDER}:${GUEST_RUNNER_FOLDER}:ro`,
    '--volume',
    `${FIXTURE_ROOT}:${FIXTURE_ROOT}:rw`,
    '--volume',
    '/sys:/sys:ro',
    '--device',
    '/dev/zfs',
    GUEST_ROOTFS,
    '/bin/sh',
    '-ec',
    'mount --make-rprivate /; exec /usr/lib/systemd/systemd --system',
  ];
}

/**
 The script that waits until the container's systemd finished starting, or gives up after the bound.

 @param label - the line prefix the wait prints

 @returns the shell script text

 @example
 ```ts
 waitForBootScript('boot-1');
 ```
 */
export function waitForBootScript(label: string): string {
  return [
    'set -eu',
    'state=',
    'for i in $(seq 1 90); do',
    `  state=$(podman exec ${GUEST_CONTAINER} systemctl is-system-running 2>/dev/null || true)`,
    `  case "$state" in running|degraded|maintenance) break ;; esac`,
    '  sleep 1',
    'done',
    `echo "${label} state=$state"`,
  ].join('\n',);
}

//endregion Building the rootfs and container

//region The guest layout and phases

/**
 The layout script run inside the container before the boot arm's install phase.

 @returns the shell script text

 @example
 ```ts
 layoutScript();
 ```
 */
export function layoutScript(): string {
  return [
    'set -eu',
    'mount --make-rprivate /',
    `export PATH=${OPEN_ZFS_PATH}`,
    `export LD_LIBRARY_PATH=${OPEN_ZFS_LIBRARY}`,
    `truncate --size 2G ${FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${FIXTURE_ROOT}/checkout-key`,
    `sync ${FIXTURE_ROOT}/pool.img ${FIXTURE_ROOT}/checkout-key`,
    `cache_path=$(readlink --canonicalize ${POOL_CACHE_FILE})`,
    `zpool create -o cachefile="$cache_path" -O mountpoint=none ${POOL} ${FIXTURE_ROOT}/pool.img`,
    `cp --force ${POOL_CACHE_FILE} ${POOL_CACHE_FILE}.restart`,
    `zfs create -o mountpoint=none ${POOL}/ROOT`,
    `zfs create -o mountpoint=none ${POOL}/ROOT/home`,
    `zfs create -o mountpoint=${CHECKOUT_PATH} -o snapdir=disabled -o encryption=aes-256-gcm -o keyformat=raw -o keylocation=file://${FIXTURE_ROOT}/checkout-key ${CHECKOUT_DATASET}`,
    `mount --make-rprivate ${CHECKOUT_PATH}`,
    `zfs create -o mountpoint=legacy -o canmount=off -o setuid=off -o devices=off -o snapdir=disabled ${CONTAINER_DATASET}`,
    `zfs create -o mountpoint=${NESTED_MOUNTPOINT} -o canmount=noauto ${NESTED_DATASET}`,
    `zfs unmount ${NESTED_DATASET} || true`,
    `zfs create -o mountpoint=${DIRECT_CHILD_MOUNTPOINT} -o canmount=noauto ${DIRECT_CHILD_DATASET}`,
    `zfs unmount ${DIRECT_CHILD_DATASET} || true`,
    `zfs create -o mountpoint=/var/lib/monochromatic-git-policy-cli ${POOL}/store`,
    `install --directory --owner=root --group=root --mode=0755 /var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities`,
    `zfs create -o mountpoint=legacy -o canmount=off ${POOL}/nosnap`,
    `zfs create -o mountpoint=legacy -o canmount=off ${POOL}/nosnap/git-worktree-probe`,
    `zfs snapshot ${POOL}/nosnap/git-worktree-probe@ready`,
    `mkdir --parents ${NESTED_MOUNTPOINT.slice(
      0,
      NESTED_MOUNTPOINT.lastIndexOf('/',)
    )}`,
    `git -C ${CHECKOUT_PATH} init --quiet --initial-branch=main`,
    String.raw`git -C ${CHECKOUT_PATH} -c user.name=step19 -c user.email=step19@example.invalid commit --quiet --allow-empty -m 'the step 19 guest layout'`,
    `mkdir --parents ${CHECKOUT_PATH}/.claude/worktrees`,
    `chmod 0755 ${CHECKOUT_PATH}/.claude ${CHECKOUT_PATH}/.claude/worktrees`,
    `zfs allow -l -u 0 snapshot ${CHECKOUT_DATASET}`,
    `zfs allow -d -u 0 clone,mount,destroy ${CHECKOUT_DATASET}`,
    `zfs allow -l -u 0 create,mount ${CONTAINER_DATASET}`,
    `zfs allow -d -u 0 mount,destroy,userprop ${CONTAINER_DATASET}`,
    'mkdir --parents /etc/monochromatic-git-policy-cli',
    `cat > /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc <<'JSONC'`,
    '{',
    '  // written by the restart check on this runner',
    '  "cloneMounts": {',
    `    "checkout": "${CHECKOUT_PATH}",`,
    `    "checkoutDataset": "${CHECKOUT_DATASET}",`,
    `    "parent": "${CONTAINER_DATASET}"`,
    '  }',
    '}',
    'JSONC',
    'chmod 0644 /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc',
    'chown root:root /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc',
    `systemd_units=$(dirname "$(find /opt/openzfs-2.4.4 /root/zfs-2.4.4 /usr/lib/systemd/system /lib/systemd/system -name zfs-mount.service -print -quit 2>/dev/null || true)")`,
    'test -n "$systemd_units"',
    `install --mode=0644 "$systemd_units/zfs-mount.service" /etc/systemd/system/zfs-mount.service`,
    `install --mode=0644 "$systemd_units/zfs-import-cache.service" /etc/systemd/system/zfs-import-cache.service`,
    `install --mode=0644 "$systemd_units/zfs-import.target" /etc/systemd/system/zfs-import.target`,
    `install --mode=0644 "$systemd_units/zfs.target" /etc/systemd/system/zfs.target`,
    String.raw`printf "zfs\n" > /etc/modules-load.d/zfs.conf`,
    String.raw`printf '%s\n' '# The key provider this guest has, standing in for the packaged zfs-load-key.service.' '[Unit]' 'Description=Load the ZFS keys this boot can load (stand-in for the packaged unit)' 'DefaultDependencies=no' 'After=zfs-import.target' 'Before=zfs-mount.service' 'ConditionPathIsDirectory=/sys/module/zfs' '' '[Service]' 'Type=oneshot' 'RemainAfterExit=yes' 'ExecStart=/opt/openzfs-2.4.4/sbin/zfs load-key -a' '' '[Install]' 'WantedBy=zfs.target' > /etc/systemd/system/` + KEY_UNIT,
    `chmod 0644 /etc/systemd/system/${KEY_UNIT}`,
    'systemctl daemon-reload',
    `systemctl enable zfs.target zfs-import.target zfs-import-cache.service ${KEY_UNIT} zfs-mount.service`,
    `test -s ${POOL_CACHE_FILE}`,
    `if test "$(zfs get -H -o value keystatus ${CHECKOUT_DATASET})" = unavailable; then zfs load-key ${CHECKOUT_DATASET}; fi`,
  ].join('\n',);
}

/**
 The script that records the checkout through the installed release binary, inside the container.

 @returns the shell script text

 @example
 ```ts
 recordCheckoutScript();
 ```
 */
export function recordCheckoutScript(): string {
  return [
    'set -eu',
    `export PATH=${OPEN_ZFS_PATH}`,
    `export LD_LIBRARY_PATH=${OPEN_ZFS_LIBRARY}`,
    `if test "$(zfs get -H -o value keystatus ${CHECKOUT_DATASET})" = unavailable; then zfs load-key ${CHECKOUT_DATASET}; fi`,
    `if ! findmnt --target ${CHECKOUT_PATH} --noheadings --output SOURCE | grep --quiet --fixed-strings "${CHECKOUT_DATASET}"; then zfs mount ${CHECKOUT_DATASET}; mount --make-rprivate ${CHECKOUT_PATH}; fi`,
    `${INSTALLED_PROGRAM} monochromatic-git-policy-cli zfs-root record-checkout --checkout ${CHECKOUT_PATH}`,
    `echo "RESTART-GUEST recorded checkout=${CHECKOUT_PATH}"`,
  ].join('\n',);
}

/**
 The variable lines one boot phase's test reads.

 @param phase - `install`, `clone`, `read` or `remove`

 @param expectation - `healthy` or `failed` for a read phase, absent otherwise

 @param slot - the clone's slot when one stands, absent otherwise

 @returns the shell export lines

 @example
 ```ts
 bootEnvironmentLines({ phase: 'install' });
 ```
 */
export function bootEnvironmentLines({
  phase,
  expectation,
  slot,
}: {
  readonly phase: string;
  readonly expectation?: string;
  readonly slot?: string;
},): readonly string[] {
  /**
   The export lines the phase's test reads from its environment.
   */
  const lines: string[] = [
    `export CLI_GIT_ZFS_STEP19_CHECKOUT=${CHECKOUT_PATH}`,
    `export CLI_GIT_ZFS_STEP19_NESTED=${NESTED_DATASET}`,
    `export CLI_GIT_ZFS_STEP19_NESTED_MOUNTPOINT=${NESTED_MOUNTPOINT}`,
    'export CLI_GIT_ZFS_STEP19_NESTED_SLUG=output',
    `export CLI_GIT_ZFS_STEP19_NESTED_DIRECT=${DIRECT_CHILD_DATASET}`,
    `export CLI_GIT_ZFS_STEP19_NESTED_DIRECT_MOUNTPOINT=${DIRECT_CHILD_MOUNTPOINT}`,
    'export CLI_GIT_ZFS_STEP19_NESTED_DIRECT_SLUG=direct-output',
    `export CLI_GIT_ZFS_STEP19_KEY_UNIT=${KEY_UNIT}`,
    `export CLI_GIT_ZFS_STEP19_UNDERLAY=${UNDERLAY}`,
    `export CLI_GIT_ZFS_STEP19_SBIN=${OPENZFS_PREFIX}/sbin`,
    `export CLI_GIT_ZFS_STEP19_CHECKOUT_DATASET=${CHECKOUT_DATASET}`,
    `export CLI_GIT_ZFS_STEP19_CONTAINER=${CONTAINER_DATASET}`,
    `export CLI_GIT_ZFS_STEP19_GUEST=${GUEST_HOSTNAME}`,
    `export CLI_GIT_ZFS_STEP19_PHASE=${phase}`,
  ];
  if (slot !== undefined)
    lines.push(`export CLI_GIT_ZFS_STEP19_SLOT=${slot}`);
  if (expectation !== undefined)
    lines.push(`export CLI_GIT_ZFS_STEP19_BOOT_EXPECT=${expectation}`);
  return lines;
}

/**
 The command inside the container that runs one boot phase's test.

 @param phase - the boot arm's phase word

 @param expectation - `healthy` or `failed` for a read phase

 @param slot - the clone's slot when one stands

 @returns the shell script the container runs

 @example
 ```ts
 phaseScript({ phase: 'install' });
 ```
 */
export function phaseScript({
  phase,
  expectation,
  slot,
}: {
  readonly phase: string;
  readonly expectation?: string;
  readonly slot?: string;
},): string {
  return [
    'set -eu',
    `export PATH=${OPEN_ZFS_PATH}`,
    `export LD_LIBRARY_PATH=${OPEN_ZFS_LIBRARY}`,
    ...bootEnvironmentLines({
      phase,
      ...(expectation === undefined ? {} : { expectation }),
      ...(slot === undefined ? {} : { slot }),
    }),
    `exec ${GUEST_TEST_BINARY} --exact ${RESTART_GUEST_TEST} --nocapture`,
  ].join('\n',);
}

/**
 The shell quoted command one phase runs inside the container through podman.

 @param script - the phase script

 @returns the podman command text

 @example
 ```ts
 inContainerCommand('true');
 ```
 */
export function inContainerCommand(script: string): string {
  return `podman exec ${GUEST_CONTAINER} sh -ec ${shellQuote(script)}`;
}

/**
 The lines that break one provider before a failing boot.

 @param provider - `import`, `key` or `checkout-mount`

 @returns the shell lines run inside the container

 @example
 ```ts
 breakProviderLines('import');
 ```
 */
export function breakProviderLines(provider: string): readonly string[] {
  if (provider === 'import') {
    return [
      `zfs unmount ${NESTED_MOUNTPOINT} > /dev/null 2>&1 || true`,
      `zfs unmount ${DIRECT_CHILD_MOUNTPOINT} > /dev/null 2>&1 || true`,
      `rm --force ${POOL_CACHE_FILE}`,
      `rm --force ${POOL_CACHE_FILE}.restart`,
    ];
  }
  if (provider === 'key') {
    return [
      `zfs unmount ${NESTED_MOUNTPOINT} > /dev/null 2>&1 || true`,
      `zfs unmount ${DIRECT_CHILD_MOUNTPOINT} > /dev/null 2>&1 || true`,
      `umount --recursive ${CHECKOUT_PATH}`,
      `mv ${FIXTURE_ROOT}/checkout-key ${FIXTURE_ROOT}/checkout-key.aside`,
    ];
  }
  return [
    `zfs unmount ${NESTED_MOUNTPOINT} > /dev/null 2>&1 || true`,
    `zfs unmount ${DIRECT_CHILD_MOUNTPOINT} > /dev/null 2>&1 || true`,
    `umount --recursive ${CHECKOUT_PATH}`,
    `zfs set canmount=off ${CHECKOUT_DATASET}`,
  ];
}

/**
 The lines that restore one provider after a failing boot.

 @param provider - `import`, `key` or `checkout-mount`

 @returns the shell lines run inside the container

 @example
 ```ts
 restoreProviderLines('import');
 ```
 */
export function restoreProviderLines(provider: string): readonly string[] {
  if (provider === 'import') {
    return [
      `zpool import -d ${FIXTURE_ROOT} ${POOL}`,
      `zpool set cachefile=${POOL_CACHE_FILE} ${POOL}`,
      `cp --force ${POOL_CACHE_FILE} ${POOL_CACHE_FILE}.restart`,
      'zfs load-key -a',
      'zfs mount -a',
      `mount --make-rprivate ${CHECKOUT_PATH}`,
    ];
  }
  if (provider === 'key') {
    return [
      `mv ${FIXTURE_ROOT}/checkout-key.aside ${FIXTURE_ROOT}/checkout-key`,
      `zfs load-key ${CHECKOUT_DATASET}`,
      `zfs mount ${CHECKOUT_DATASET}`,
      `mount --make-rprivate ${CHECKOUT_PATH}`,
    ];
  }
  return [
    `zfs set canmount=on ${CHECKOUT_DATASET}`,
    `zfs mount ${CHECKOUT_DATASET}`,
    `mount --make-rprivate ${CHECKOUT_PATH}`,
  ];
}

/**
 The packed lines, with the OpenZFS environment every zfs command in the container needs.

 @param lines - the shell lines

 @returns the script text

 @example
 ```ts
 withOpenZfs(['true']);
 ```
 */
export function withOpenZfs(lines: readonly string[]): string {
  return [
    'set -eu',
    `export PATH=${OPEN_ZFS_PATH}`,
    `export LD_LIBRARY_PATH=${OPEN_ZFS_LIBRARY}`,
    ...lines,
  ].join('\n',);
}

//endregion The guest layout and phases
