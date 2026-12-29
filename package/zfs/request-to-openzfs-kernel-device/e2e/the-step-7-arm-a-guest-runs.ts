// The step 7 fixture and recording steps of the throwaway guest.
//
// What:  makes the arm's pool and starts a real zed with one test zedlet, then destroys the pool and records and
//        pulls the logs.

import { join, } from 'node:path';

import {
  OPENZFS_PREFIX,
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type { GuestRunner, } from './the-command-a-guest-is-sent.ts';
import { host, } from './host-commands.ts';
import { STEP4_OPENZFS, } from './the-step-4-arm-a-guest-runs.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The step 7 arm



/**
 The step 7 fixture root.
 */
export const STEP7_FIXTURE_ROOT = '/home/zfs-step-7-protocol-fixture';
/**
 The step 7 pool, a 1 GiB encrypted image like the measurements' fixture.
 */
export const STEP7_POOL = 'zfsstep7';
/**
 The clone parent the nudge's direct grant is withheld from.
 */
export const STEP7_PARENT: string = `${STEP7_POOL}/clones`;
/**
 The clone whose own properties the arms read and change.
 */
export const STEP7_CLONE: string = `${STEP7_PARENT}/one`;
/**
 The snapshot the clone is made from.
 */
export const STEP7_CLONE_SNAPSHOT: string = `${STEP7_POOL}/checkout@protocol-arm`;
/**
 The zedlet the measurement reads, which records its own arrival and nothing else.
 This guest builds OpenZFS with `--prefix`, so zed's compiled configuration directory is the prefix's `etc/zfs`,
 not `/etc/zfs`.
 */
export const STEP7_ZEDLET: string = `${OPENZFS_PREFIX}/etc/zfs/zed.d/history_event-step7_probe`;
/**
 The log the zedlet appends to.
 */
export const STEP7_ZEDLET_LOG = '/root/step7-zedlet.log';
/**
 Make the step 7 pool and start a real ZED with one test zedlet.
 The zedlet writes only its own arrival, so a measurement from one property change to that line is the delivery the
 design's item 5 counts, and the product's receipt is written and read by the arm through the product's own code.

 @param options - the run's options

 @param guest - the guest runner the pool script is sent through

 @example
 ```ts
 step7Pool({ options, guest, });
 ```
 */
export async function step7Pool({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The step 7 pool and zedlet script.
   */
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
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
    `printf '%s\n' '#!/bin/sh' 'printf "zedlet %s %s %s %s %s\\n" "$(date +%s%N)" "$ZEVENT_CLASS" "$ZEVENT_HISTORY_DSNAME" "$ZEVENT_POOL" "$ZEVENT_HISTORY_INTERNAL_STR" >> ${STEP7_ZEDLET_LOG}' > ${STEP7_ZEDLET}`,
    `chmod 0755 ${STEP7_ZEDLET}`,
    'systemctl stop zfs-zed.service 2>/dev/null || true',
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PREFIX}/sbin:/usr/sbin:/usr/bin:/sbin:/bin systemctl start zfs-zed.service`,
    'systemctl is-active zfs-zed.service',
    `rm --force ${STEP7_ZEDLET_LOG}`,
    `zfs list -o name,guid,mountpoint,mounted,canmount -r ${STEP7_POOL}`,
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step7-pool.log',
    timeout: RECORD_TIMEOUT_MS
  });
}

/**
 What the step 7 pool left behind, then the pool is destroyed and its logs pulled.

 @param options - the run's options

 @param guest - the guest runner the teardown script is sent through

 @example
 ```ts
 step7Teardown({ options, guest, });
 ```
 */
export async function step7Teardown({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that stops zed, destroys the pool and records what remains.
   */
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    'systemctl stop zfs-zed.service 2>/dev/null || true',
    `rm --force ${STEP7_ZEDLET}`,
    `zpool destroy -f ${STEP7_POOL} 2>/dev/null || true`,
    `rm --recursive --force ${STEP7_FIXTURE_ROOT}`,
    'systemctl is-active zfs-zed.service || true',
    '{ echo "pools after the step 7 arms:"',
    'zpool list -H -o name || true',
    'echo "datasets after the step 7 arms:"',
    'zfs list -H -o name -r || true',
    '} | tee /root/step7-teardown.log',
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step7-teardown.log',
    timeout: RECORD_TIMEOUT_MS
  });
}

/**
 Record the step 7 run's versions and pull its logs.

 @param options - the run's options

 @param guest - the guest runner the record scripts are sent through

 @example
 ```ts
 step7Record({ options, guest, });
 ```
 */
export async function step7Record({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): Promise<void> {
  /**
   The script that prints the step 7 versions.
   */
  const versions = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    'zfs version',
    'zed --version 2>/dev/null || true',
    '/root/.cargo/bin/rustc --version',
    '/root/.cargo/bin/cargo nextest --version',
    '} | tee /root/step7-versions.log',
  ].join('\n');
  await guest({
    options,
    script: versions,
    log: 'step7-versions.log',
    timeout: RECORD_TIMEOUT_MS
  });
  /**
   The script that copies the guest's step 7 logs into the pushed folder.
   */
  const share = [
    'set -eu',
    `test -d ${options.backend
      .pushedFolder}`,
    `for name in step7-suite step7-teardown step7-versions step7-wrapper-build step7-zedlet; do if test -f /root/$name.log; then cp /root/$name.log ${options.backend
      .pushedFolder}/; fi; done`,
  ].join('\n');
  await guest({
    options,
    script: share,
    log: 'step7-guest-share-logs.log',
    timeout: RECORD_TIMEOUT_MS
  });
  for (
    const name of [
      'step7-suite',
      'step7-teardown',
      'step7-versions',
      'step7-wrapper-build',
      'step7-zedlet',
    ] as const
  ) {
    host({
      options,
      command: 'mvm',
      args: [
        ...options.backend
          .mvmArgumentWords,
        'pull',
        options.name,
        `${options.backend
          .pushedFolder}/${name}.log`,
        join(
          options.logDir,
          `${name}.log`
        )
      ],
      log: `step7-host-pull-${name}.log`,
    });
  }
}


//endregion The step 7 arm
