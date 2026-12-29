// The paths, container arguments, install script and phase scripts the shutdown stop-line test runs with on this
// GitHub runner.

import {
  OPENZFS_PREFIX,
} from './the-guest-and-openzfs-paths.ts';
import {
  CHECKOUT_DATASET,
  CHECKOUT_PATH,
  CONTAINER_DATASET,
  FIXTURE_ROOT,
  GUEST_CONTAINER,
  GUEST_HOSTNAME,
  GUEST_ROOTFS,
  GUEST_RUNNER_FOLDER,
  GUEST_TEST_BINARY,
  INSTALLED_PROGRAM,
  OPEN_ZFS_LIBRARY,
  OPEN_ZFS_PATH,
  POOL,
  rootfsScript,
  waitForBootScript,
} from './the-restart-guest-setup-on-this-runner.ts';

//region The names the stop-line test reads

/**
 The exact library test name of the shutdown stop-line arm.
 */
export const STOP_LINE_GUEST_TEST: string = 'zfs_shutdown_stop_line_guest::the_shutdown_stop_line_guest_arm';

/**
 The host folder holding the randomized boot id and the persistent journal volume.
 */
export const STOP_LINE_HOST_FOLDER: string = '/var/lib/zfs-stop-line-guest';

/**
 The backing file bind-mounted over the container's kernel boot id at each start.
 */
export const STOP_LINE_BOOT_ID_FILE: string = `${STOP_LINE_HOST_FOLDER}/boot-id`;

/**
 The host folder bind-mounted over the container's persistent journal.
 */
export const STOP_LINE_JOURNAL_FOLDER: string = `${STOP_LINE_HOST_FOLDER}/journal`;

/**
 The gate unit whose ExecStopPost runs the shutdown pass.
 */
export const STOP_LINE_GATE_UNIT: string = 'reconcile-git-worktree-clone-mounts.service';

/**
 How many seconds podman waits after SIGTERM before killing the container, longer than the unit's stop bound.
 */
const CONTAINER_STOP_SECONDS = 90;

//endregion The names the stop-line test reads

//region Building the randomized boot id and container

/**
 The script that builds the rootfs and the host files the container mounts over its boot id and journal.

 @returns the shell script text

 @example
 ```ts
 stopLineRootfsScript();
 ```
 */
export function stopLineRootfsScript(): string {
  return [
    rootfsScript(),
    `rm --recursive --force ${STOP_LINE_HOST_FOLDER}`,
    `mkdir --parents ${STOP_LINE_JOURNAL_FOLDER}`,
    `chown root:systemd-journal ${STOP_LINE_JOURNAL_FOLDER}`,
    `chmod 2755 ${STOP_LINE_JOURNAL_FOLDER}`,
    `cat /proc/sys/kernel/random/uuid > ${STOP_LINE_BOOT_ID_FILE}`,
    `chmod 0444 ${STOP_LINE_BOOT_ID_FILE}`,
  ].join('\n',);
}

/**
 The podman arguments that start the container with a randomized boot id and a persistent journal volume.

 @returns the argument words

 @example
 ```ts
 stopLineContainerArguments();
 ```
 */
export function stopLineContainerArguments(): readonly string[] {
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
    '/root/zfs-2.4.4:/root/zfs-2.4.4:ro',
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
    '--volume',
    `${STOP_LINE_BOOT_ID_FILE}:/proc/sys/kernel/random/boot_id:ro`,
    '--volume',
    `${STOP_LINE_JOURNAL_FOLDER}:/var/log/journal:rw`,
    '--device',
    '/dev/zfs',
    GUEST_ROOTFS,
    '/bin/sh',
    '-ec',
    'mount --make-rprivate /; exec /usr/lib/systemd/systemd --system',
  ];
}

/**
 The script that installs the boot gate plan inside the container and enables the gate.

 @returns the container shell script

 @example
 ```ts
 installGatePlanScript();
 ```
 */
export function installGatePlanScript(): string {
  return [
    'set -eu',
    `export PATH=${OPEN_ZFS_PATH}`,
    `export LD_LIBRARY_PATH=${OPEN_ZFS_LIBRARY}`,
    `${INSTALLED_PROGRAM} monochromatic-git-policy-cli zfs-root write-boot-units --checkout ${CHECKOUT_PATH} --replace`,
    'systemctl daemon-reload',
    `systemctl enable ${STOP_LINE_GATE_UNIT}`,
  ].join('\n',);
}

/**
 The script that waits until the enabled gate unit is active after a boot.

 @returns the container shell script

 @example
 ```ts
 waitForGateActiveScript();
 ```
 */
export function waitForGateActiveScript(): string {
  return [
    'set -eu',
    'state=',
    'for i in $(seq 1 90); do',
    `  state=$(systemctl is-active ${STOP_LINE_GATE_UNIT} 2>/dev/null || true)`,
    '  if [ "$state" = active ]; then break; fi',
    '  sleep 1',
    'done',
    `echo "STOP-LINE-GATE unit=${STOP_LINE_GATE_UNIT} state=$state"`,
    'test "$state" = active',
  ].join('\n',);
}

//endregion Building the randomized boot id and container

//region The phase environment and scripts

/**
 The export lines one stop-line phase's test reads.

 @param phase - the phase word, `scene` or `reading`

 @returns the shell export lines

 @example
 ```ts
 stopLineEnvironmentLines('scene');
 ```
 */
export function stopLineEnvironmentLines(phase: string): readonly string[] {
  return [
    `export CLI_GIT_ZFS_STEP19_GUEST=${GUEST_HOSTNAME}`,
    `export CLI_GIT_ZFS_STOP_POOL=${POOL}`,
    `export CLI_GIT_ZFS_STOP_SBIN=${OPENZFS_PREFIX}/sbin`,
    `export CLI_GIT_ZFS_STOP_CHECKOUT=${CHECKOUT_PATH}`,
    `export CLI_GIT_ZFS_STOP_CHECKOUT_DATASET=${CHECKOUT_DATASET}`,
    `export CLI_GIT_ZFS_STOP_CONTAINER=${CONTAINER_DATASET}`,
    `export CLI_GIT_ZFS_STOP_PHASE=${phase}`,
  ];
}

/**
 The command inside the container that runs one stop-line phase's test.

 @param phase - the phase word

 @returns the container shell script

 @example
 ```ts
 stopLinePhaseScript('reading');
 ```
 */
export function stopLinePhaseScript(phase: string): string {
  return [
    'set -eu',
    `export PATH=${OPEN_ZFS_PATH}`,
    `export LD_LIBRARY_PATH=${OPEN_ZFS_LIBRARY}`,
    ...stopLineEnvironmentLines(phase),
    `exec ${GUEST_TEST_BINARY} --exact ${STOP_LINE_GUEST_TEST} --nocapture`,
  ].join('\n',);
}

/**
 The host script that stops the container through its manager, exports the pool, writes a new boot id and starts it.

 @param label - the wait line prefix

 @returns the host shell script

 @example
 ```ts
 stopLineRestartScript('stop-line-boot-3');
 ```
 */
export function stopLineRestartScript(label: string): string {
  return [
    'set -eu',
    `export LD_LIBRARY_PATH=${OPEN_ZFS_LIBRARY}`,
    `export PATH=${OPEN_ZFS_PATH}`,
    `podman stop --time ${String(CONTAINER_STOP_SECONDS,)} ${GUEST_CONTAINER}`,
    `if zpool list -H -o name ${POOL} >/dev/null 2>&1; then zpool export -f ${POOL}; fi`,
    `if zpool list -H -o name ${POOL} >/dev/null 2>&1; then echo "the pool ${POOL} is still imported after the export" >&2; exit 1; fi`,
    `if test -f ${OPENZFS_PREFIX}/etc/zfs/zpool.cache.restart; then cp --force ${OPENZFS_PREFIX}/etc/zfs/zpool.cache.restart ${OPENZFS_PREFIX}/etc/zfs/zpool.cache; fi`,
    `cat /proc/sys/kernel/random/uuid > ${STOP_LINE_BOOT_ID_FILE}`,
    `podman start ${GUEST_CONTAINER}`,
    waitForBootScript(label,),
  ].join('\n',);
}

//endregion The phase environment and scripts
