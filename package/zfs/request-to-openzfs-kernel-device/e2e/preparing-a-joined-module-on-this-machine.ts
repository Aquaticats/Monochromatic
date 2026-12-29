// Preparing one fresh GitHub runner for one joined guest module as its cli.e2e driver prepares its guest.

import {
  removeGuestPool,
  sweepPool,
} from './fixture.remove-the-guests-own-pool.ts';
import {
  JOINED_MODULES_NEEDING_FIXTURE_POOL,
  OTHER_GUEST_GRAMMAR_CHECKOUT,
  OTHER_GUEST_ROOT,
  OTHER_GUEST_SCAN_CHECKOUT,
  OTHER_GUEST_SWEEP_CHECKOUT,
  step10OpenZfsOf,
} from './the-step-10-arm-paths.ts';
import {
  DOWNLOAD_RETRIES,
  DOWNLOAD_TIMEOUT_SECONDS,
  PREPARE_TOOLCHAIN_TIMEOUT_MS,
  RECORD_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  guestRustInstallScript,
} from './fixture.rust-tools-for-guest-builds.ts';
import {
  STEP7_CLONE,
  STEP7_CLONE_SNAPSHOT,
  STEP7_FIXTURE_ROOT,
  STEP7_PARENT,
  STEP7_POOL,
  STEP7_ZEDLET,
  STEP7_ZEDLET_LOG,
} from './the-step-7-arm-a-guest-runs.ts';
import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  prepareThisMachineAsGuest,
} from './preparing-this-machine-as-the-add-suite-guest.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 The URL of the measured Sanoid release the guest driver installs.
 */
const SANOID_URL = 'https://github.com/jimsalterjrs/sanoid/archive/refs/tags/v2.3.0.tar.gz';
/**
 The sha256 the guest driver requires for the measured Sanoid release archive.
 */
const SANOID_SHA256 = '1d8735a271a34ec87ea46313a66f6f20bd38b583886924574d3c1f72ea173620';
/**
 The Ubuntu 24.04 Sanoid 2.2.0 package the guest driver keeps as its control release.
 */
const SANOID_CONTROL_URL = 'https://archive.ubuntu.com/ubuntu/pool/universe/s/sanoid/sanoid_2.2.0-1_all.deb';
/**
 The sha256 Ubuntu's package list of 24.04 names for that control package.
 */
const SANOID_CONTROL_SHA256 = '1d86ea281d5194a7d0247d67f7f4f2b2c5caab003cd820b52d4f770223e34061';

/**
 Prepare one fresh GitHub runner for one joined module as its cli.e2e driver prepares its guest: packages and the
 OpenZFS module, then the fixture pool and checkout folders only when the module reads them. It does not install the
 zed AppArmor profile, which the driver's guest does not carry.

 @param options - run options

 @param module - the joined module this share runs alone

 @example
 ```ts
 await prepareJoinedModuleOnThisMachine({ options, module: 'zfs_sweep_guest' });
 ```
 */
export async function prepareJoinedModuleOnThisMachine({
  options,
  module,
}: {
  readonly options: Options;
  readonly module: string;
},): Promise<void> {
  await prepareThisMachineAsGuest(options,);
  /**
   The shared folder this backend's push destination names.
   */
  const { pushedFolder, } = options.backend;
  /**
   The base fixtures every cli.e2e guest holds: the shared log folder and the zfs-zed unit its OpenZFS recipe installs.
   */
  const baseScript = [
    'set -eu',
    `mkdir --parents ${pushedFolder}`,
    `chmod 0777 ${pushedFolder}`,
    'if [ ! -e /lib/systemd/system/zfs-zed.service ] && [ ! -e /usr/lib/systemd/system/zfs-zed.service ] && [ ! -e /opt/openzfs-2.4.4/lib/systemd/system/zfs-zed.service ]; then',
    '  mkdir --parents /usr/lib/systemd/system',
    String.raw`  printf '[Unit]\nDescription=ZFS Event Daemon\n[Service]\nExecStart=/bin/true\n[Install]\nWantedBy=multi-user.target\n' > /usr/lib/systemd/system/zfs-zed.service`,
    'fi',
  ].join('\n',);
  await guest({
    options,
    script: baseScript,
    log: 'joined-module-base.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  if (module === 'zfs_sanoid_coverage_guest') {
    await prepareSanoidOnThisMachine(options,);
    return;
  }
  if (module === 'mount_protocol_arm_tests') {
    await prepareMountProtocolOnThisMachine(options,);
    return;
  }
  if (module === 'zfs_lost_event_triggers_guest') {
    await prepareLostEventsOnThisMachine(options,);
    return;
  }
  if (module === 'zfs_step_21_guest') {
    await prepareStep21OnThisMachine(options,);
    return;
  }
  if (!JOINED_MODULES_NEEDING_FIXTURE_POOL.includes(module,))
    return;
  /**
   The script that makes the module's fixture pool and checkout folders.
   */
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    ...removeGuestPool(sweepPool,),
    `mkdir --parents ${sweepPool.root}`,
    `chmod 0755 ${sweepPool.root}`,
    `truncate --size 1G ${sweepPool.root}/pool.img`,
    `zpool create -o cachefile=none -O mountpoint=none ${sweepPool.pool} ${sweepPool.root}/pool.img`,
    `mkdir --parents ${OTHER_GUEST_ROOT} ${OTHER_GUEST_SWEEP_CHECKOUT} ${OTHER_GUEST_SCAN_CHECKOUT} ${OTHER_GUEST_GRAMMAR_CHECKOUT}`,
    `chmod 0755 ${OTHER_GUEST_ROOT}`,
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-pool.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Install the Node tools, the Rust toolchain with cargo, and the file-backed pool the step 21 guest arms read.

 @param options - run options

 @example
 ```ts
 await prepareStep21OnThisMachine(options);
 ```
 */
async function prepareStep21OnThisMachine(options: Options,): Promise<void> {
  /**
   The script that installs Node, npm and pnpm as the step 21 driver's `tools` step does.
   */
  const tools = [
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    "timeout 600 sh -c 'while fuser /var/lib/dpkg/lock-frontend > /dev/null 2>&1; do sleep 2; done'",
    'if test ! -x /usr/bin/node; then apt-get --option Acquire::Retries=2 update > /root/step21-tools.log 2>&1; apt-get --option Acquire::Retries=2 --yes install nodejs npm >> /root/step21-tools.log 2>&1; fi',
    'if test ! -x /usr/local/bin/pnpm; then npm install --global pnpm >> /root/step21-tools.log 2>&1; fi',
    '/usr/bin/node --version',
    '/usr/local/bin/pnpm --version',
    'tail --lines=5 /root/step21-tools.log',
  ].join('\n',);
  await guest({
    options,
    script: tools,
    log: 'joined-module-step21-tools.log',
    timeout: PREPARE_TOOLCHAIN_TIMEOUT_MS,
  },);
  /**
   The script that installs the Rust toolchain and cargo at `/root/.cargo/bin/cargo`.
   */
  const rust = guestRustInstallScript({
    retries: DOWNLOAD_RETRIES,
    downloadTimeoutSeconds: DOWNLOAD_TIMEOUT_SECONDS,
  },);
  await guest({
    options,
    script: rust,
    log: 'joined-module-step21-toolchain.log',
    timeout: PREPARE_TOOLCHAIN_TIMEOUT_MS,
  },);
  /**
   The script that lays the step 21 pool and checkout mount point the module's arms read.
   */
  const pool = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    'mkdir --parents /var/lib/step21-fixture',
    'mkdir --parents /root/step21-checkout',
    'if ! zpool list -H -o name zfsstep21 > /dev/null 2>&1; then truncate --size 4G /var/lib/step21-fixture/pool.img; zpool create -f -O mountpoint=none zfsstep21 /var/lib/step21-fixture/pool.img; fi',
    'zpool list -H -o name,size zfsstep21',
  ].join('\n',);
  await guest({
    options,
    script: pool,
    log: 'joined-module-step21-pool.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Install the measured Sanoid 2.3.0 archive and the Ubuntu 24.04 Sanoid 2.2.0 control on this runner.

 @param options - run options

 @example
 ```ts
 await prepareSanoidOnThisMachine(options);
 ```
 */
async function prepareSanoidOnThisMachine(options: Options,): Promise<void> {
  /**
   The script that installs both Sanoid releases and verifies their versions.
   */
  const script = [
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    'apt-get --option Acquire::Retries=2 --yes install libconfig-inifiles-perl libcapture-tiny-perl > /root/sanoid-install.log 2>&1',
    `curl --fail --location --retry 3 --max-time 600 --output /root/sanoid-control.deb ${SANOID_CONTROL_URL} >> /root/sanoid-install.log 2>&1`,
    String.raw`printf '%s  %s\n' ${SANOID_CONTROL_SHA256} /root/sanoid-control.deb | sha256sum --check --strict - >> /root/sanoid-install.log 2>&1`,
    'rm --recursive --force /root/sanoid-control',
    'dpkg-deb --extract /root/sanoid-control.deb /root/sanoid-control',
    'install --directory --mode=0755 /usr/share/sanoid',
    'install --mode=0755 /root/sanoid-control/usr/sbin/sanoid /usr/sbin/sanoid',
    'install --mode=0644 /root/sanoid-control/usr/share/sanoid/sanoid.defaults.conf /usr/share/sanoid/sanoid.defaults.conf',
    'installed_version=$(/usr/sbin/sanoid --version)',
    'echo "installed $installed_version at /usr/sbin/sanoid" >> /root/sanoid-install.log',
    'case "$installed_version" in *2.2*) ;; *) echo "the control is not 2.2: $installed_version" >&2; exit 1;; esac',
    `curl --fail --location --retry 3 --max-time 600 --output /root/sanoid-2.3.0.tar.gz ${SANOID_URL} >> /root/sanoid-install.log 2>&1`,
    String.raw`printf '%s  %s\n' ${SANOID_SHA256} /root/sanoid-2.3.0.tar.gz | sha256sum --check --strict - >> /root/sanoid-install.log 2>&1`,
    'tar --extract --gzip --file /root/sanoid-2.3.0.tar.gz --directory /opt',
    'measured=$(perl /opt/sanoid-2.3.0/sanoid --version)',
    'case "$measured" in *2.3.0*) ;; *) echo "the archive is not 2.3.0: $measured" >&2; exit 1;; esac',
    'echo "measured $measured from the archive" >> /root/sanoid-install.log',
    'tail --lines=6 /root/sanoid-install.log',
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-sanoid.log',
    timeout: SUITE_TIMEOUT_MS,
  },);
}

/**
 Make the step 7 encrypted pool, clone and test zedlet, and start ZED on this runner.

 @param options - run options

 @example
 ```ts
 await prepareMountProtocolOnThisMachine(options);
 ```
 */
async function prepareMountProtocolOnThisMachine(options: Options,): Promise<void> {
  /**
   The script that makes the encrypted pool and clone and installs the test zedlet.
   */
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    `mkdir --parents ${STEP7_FIXTURE_ROOT}`,
    `chmod 0755 ${STEP7_FIXTURE_ROOT}`,
    `if zpool list -H -o name | grep --quiet "^${STEP7_POOL}$"; then zpool destroy -f ${STEP7_POOL}; fi`,
    `rm --recursive --force ${STEP7_FIXTURE_ROOT}/checkout`,
    `rm --force ${STEP7_FIXTURE_ROOT}/pool.img ${STEP7_FIXTURE_ROOT}/raw-key`,
    `truncate --size 1G ${STEP7_FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${STEP7_FIXTURE_ROOT}/raw-key`,
    `zpool create -o cachefile=none -O mountpoint=none -O encryption=aes-256-gcm -O keyformat=raw -O keylocation=file://${STEP7_FIXTURE_ROOT}/raw-key -O recordsize=32K -O compression=zstd-3 -O acltype=posixacl ${STEP7_POOL} ${STEP7_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=${STEP7_FIXTURE_ROOT}/checkout ${STEP7_POOL}/checkout`,
    `zfs create -o mountpoint=legacy -o canmount=off ${STEP7_PARENT}`,
    `zfs snapshot ${STEP7_CLONE_SNAPSHOT}`,
    `zfs clone -o mountpoint=legacy ${STEP7_CLONE_SNAPSHOT} ${STEP7_CLONE}`,
    `mkdir --parents $(dirname ${STEP7_ZEDLET})`,
    `printf '%s\n' '#!/bin/sh' 'printf "zedlet %s %s %s %s %s\\n" "$(date +%s%N)" "$ZEVENT_CLASS" "$ZEVENT_HISTORY_DSNAME" "$ZEVENT_POOL" "$ZEVENT_HISTORY_INTERNAL_STR" >> ${STEP7_ZEDLET_LOG}' > ${STEP7_ZEDLET}`,
    `chmod 0755 ${STEP7_ZEDLET}`,
    'systemctl stop zfs-zed.service 2>/dev/null || true',
    'systemctl start zfs-zed.service',
    'systemctl is-active zfs-zed.service',
    `rm --force ${STEP7_ZEDLET_LOG}`,
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-mount-protocol.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Make the lost-event fixture directory and the wrapper that finds the extracted native_binary test.

 @param options - run options

 @example
 ```ts
 await prepareLostEventsOnThisMachine(options);
 ```
 */
async function prepareLostEventsOnThisMachine(options: Options,): Promise<void> {
  /**
   The script that makes the lost-event fixture directory and its binary wrapper.
   */
  const script = [
    'set -eu',
    'mkdir --mode=0755 --parents /opt/lost-events',
    String.raw`printf '%s\n' '#!/bin/sh' 'binary=$(find /opt/zfs-add-tests-build/extract -type f -name "native_binary-*" | head --lines=1)' 'if test -z "$binary"; then echo "no extracted native_binary test under /opt/zfs-add-tests-build/extract" >&2; exit 1; fi' 'exec "$binary" "$@"' > /opt/lost-events/native_binary`,
    'chmod 0755 /opt/lost-events/native_binary',
    'echo /opt/lost-events/native_binary > /opt/lost-events/binary',
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-lost-events-prepare.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Run the lost-event delivery cases after the archive is installed, so the judge test reads their logs.

 @param options - run options

 @param module - the joined module this share runs alone

 @example
 ```ts
 await primeJoinedModuleOnThisMachine({ options, module: 'zfs_lost_event_triggers_guest' });
 ```
 */
export async function primeJoinedModuleOnThisMachine({
  options,
  module,
}: {
  readonly options: Options;
  readonly module: string;
},): Promise<void> {
  if (module !== 'zfs_lost_event_triggers_guest')
    return;
  /**
   The lost-event case script the driver runs before its judge test.
   */
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    'cd /opt/zfs-add-tests-build/workspace',
    '/opt/zfs-add-tests-build/cargo-nextest nextest list --archive-file /opt/zfs-add-tests-build/add-tests.tar.zst --workspace-remap /opt/zfs-add-tests-build/workspace --extract-to /opt/zfs-add-tests-build/extract --extract-overwrite --run-ignored all >/dev/null',
    'built=$(cat /opt/lost-events/binary)',
    'case "$built" in /*) test -x "$built" ;; *) echo "the test path must be absolute" >&2; exit 1 ;; esac',
    '"$built" --list --exact zfs_lost_event_triggers_guest::zfs_lost_event_zedlet_arm | grep --fixed-strings --line-regexp "zfs_lost_event_triggers_guest::zfs_lost_event_zedlet_arm: test"',
    '"$built" --list --exact zfs_lost_event_triggers_guest::zfs_lost_event_triggers_guest | grep --fixed-strings --line-regexp "zfs_lost_event_triggers_guest::zfs_lost_event_triggers_guest: test"',
    'INTENT=org.monochromatic:git-worktree-clone-mount-desired-state',
    'NUDGE=org.monochromatic:git-worktree-clone-mount-sweep-nonce',
    'zedlets=/etc/zfs/zed.d',
    'if test -x /opt/openzfs-2.4.4/sbin/zed; then zedlets=/opt/openzfs-2.4.4/etc/zfs/zed.d; fi',
    'test -d "$zedlets"',
    'handler=$zedlets/history_event-mount_git_worktree_clone_datasets',
    'for path in "$handler" /opt/lost-events/pool.img /opt/lost-events/zedlet /opt/lost-events/delivery.log /opt/lost-events/pass.log /run/git-worktree-clone-mount-results /run/git-worktree-clone-mount-sweeps; do',
    '  if test -e "$path" || test -L "$path"; then echo "the fixture needs a clean guest, found $path" >&2; exit 1; fi',
    'done',
    'existing=$(zpool list -H -o name)',
    'if test -n "$existing"; then echo "the fixture needs an empty guest, found $existing" >&2; exit 1; fi',
    'systemctl start zfs-zed.service',
    'truncate --size 1G /opt/lost-events/pool.img',
    'zpool create zfsr9 /opt/lost-events/pool.img',
    'zfs create zfsr9/clones',
    'zfs create zfsr9/clones/one',
    'zfs create zfsr9/elsewhere',
    String.raw`printf '%s\n' zfsr9/clones > /opt/lost-events/parent`,
    'guid=$(zfs get -H -p -o value guid zfsr9/clones/one)',
    'echo "LOST-EVENT fixture-pool=$guid"',
    'systemctl stop zfs-zed.service',
    'zpool events -c',
    String.raw`printf '#!/bin/sh\nexec "$(cat /opt/lost-events/binary)" --exact zfs_lost_event_triggers_guest::zfs_lost_event_zedlet_arm\n' > /opt/lost-events/zedlet`,
    'chmod 0755 /opt/lost-events/zedlet',
    'ln --symbolic --no-target-directory /opt/lost-events/zedlet "$handler"',
    'systemctl start zfs-zed.service',
    'echo "LOST-EVENT zedlet-installed=$(systemctl is-active zfs-zed.service)"',
    String.raw`nonce() { od -An -tx1 -N16 /dev/urandom | tr -d " \n"; }`,
    'passes() { if test -f /opt/lost-events/pass.log; then wc --lines < /opt/lost-events/pass.log; else echo 0; fi; }',
    'deliveries() { if test -f /opt/lost-events/delivery.log; then grep --count "^end$" /opt/lost-events/delivery.log || test "$?" -eq 1; else echo 0; fi; }',
    'wait_for_deliveries() { i=0; while test $i -lt 150; do if test "$(deliveries)" -ge "$1"; then return 0; fi; i=$((i+1)); sleep 0.2; done; echo "the delivery did not arrive" >&2; return 1; }',
    'wait_for_receipt() { i=0; while test $i -lt 150; do if grep --quiet --fixed-strings "$1" /run/git-worktree-clone-mount-results/* 2>/dev/null; then echo answered > "$2"; return 0; fi; i=$((i+1)); sleep 0.2; done; echo absent > "$2"; return 0; }',
    String.raw`request() { printf "%s %s %s %s\n" "$1" "$2" "$3" "$4" > /opt/lost-events/request; }`,
    'systemctl stop zfs-zed.service',
    'sleep 1',
    'replayed=$(nonce)',
    'request "$replayed" mount zfsr9/clones/one "$guid"',
    'delivered=$(deliveries)',
    'zfs set $INTENT="v1:$replayed:mount" zfsr9/clones/one',
    'systemctl start zfs-zed.service',
    'wait_for_deliveries $((delivered + 1))',
    'wait_for_receipt "$replayed" /opt/lost-events/count-replay',
    'echo "LOST-EVENT replay=$(cat /opt/lost-events/count-replay)"',
    'before=$(passes)',
    'delivered=$(deliveries)',
    'zfs set $NUDGE="$(nonce)" zfsr9/elsewhere',
    'wait_for_deliveries $((delivered + 1))',
    'after=$(passes)',
    'if test "$before" = "$after"; then dropped_without=equal; else dropped_without=grew; fi',
    'echo "LOST-EVENT dropped-without-a-caller=$dropped_without"',
    'waited=$(nonce)',
    'request "$waited" mount zfsr9/clones/one "$guid"',
    '( i=0; while test $i -lt 60; do if grep --quiet --fixed-strings "$waited" /run/git-worktree-clone-mount-results/* 2>/dev/null; then echo receipt > /opt/lost-events/waiter; exit 0; fi; i=$((i+1)); sleep 0.2; done; echo no-receipt > /opt/lost-events/waiter ) &',
    'waiter=$!',
    'delivered=$(deliveries)',
    'zfs set $NUDGE="$(nonce)" zfsr9/elsewhere',
    'wait_for_deliveries $((delivered + 1))',
    'wait $waiter',
    'echo "LOST-EVENT dropped-with-a-caller=$(cat /opt/lost-events/waiter)"',
    'after_live=$(passes)',
    'if test "$before" = "$after_live"; then echo equal > /opt/lost-events/passes-around-dropped; else echo grew > /opt/lost-events/passes-around-dropped; fi',
    'request "$(nonce)" mount zfsr9/clones/one "$guid"',
    'delivered=$(deliveries)',
    'zfs set $NUDGE="$(nonce)" zfsr9/clones/one &',
    'zfs set $NUDGE="$(nonce)" zfsr9/clones/one &',
    'wait',
    'wait_for_deliveries $((delivered + 2))',
    'echo "LOST-EVENT overlap-deliveries=$(($(deliveries) - delivered))"',
    'stale=$(nonce)',
    'request "$stale" mount zfsr9/clones/one "$guid"',
    'delivered=$(deliveries)',
    'zfs set $NUDGE="$(nonce)" zfsr9/clones/one',
    'wait_for_deliveries $((delivered + 1))',
    'wait_for_receipt "$stale" /opt/lost-events/stale-old',
    'test "$(cat /opt/lost-events/stale-old)" = answered',
    'fresh=$(nonce)',
    'request "$fresh" mount zfsr9/clones/one "$guid"',
    'delivered=$(deliveries)',
    'zfs set $NUDGE="$(nonce)" zfsr9/clones/one',
    'wait_for_deliveries $((delivered + 1))',
    'wait_for_receipt "$fresh" /opt/lost-events/stale-new',
    'test "$(cat /opt/lost-events/stale-new)" = answered',
    'grep --fixed-strings "$stale" /run/git-worktree-clone-mount-results/* >/dev/null && exit 1 || test "$?" -eq 1',
    'echo replaced > /opt/lost-events/stale',
    'echo "LOST-EVENT stale-receipt=$(cat /opt/lost-events/stale)"',
    'systemctl stop zfs-zed.service',
    'sleep 1',
    'unmounting=$(nonce)',
    'request "$unmounting" unmount zfsr9/clones/one "$guid"',
    'delivered=$(deliveries)',
    'zfs set $INTENT="v1:$unmounting:unmount" zfsr9/clones/one',
    'systemctl start zfs-zed.service',
    'wait_for_deliveries $((delivered + 1))',
    'wait_for_receipt "$unmounting" /opt/lost-events/pending-unmount',
    'echo "LOST-EVENT pending-unmount=$(cat /opt/lost-events/pending-unmount)"',
    'echo "LOST-EVENT cases-done"',
    'cat /opt/lost-events/delivery.log',
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-lost-events-cases.log',
    timeout: SUITE_TIMEOUT_MS,
  },);
}
