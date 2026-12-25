// The root sweep's guest tests on a prepared pool, run inside the throwaway guest.
//
// What:  makes the plain pool the sweep tests build their layouts on, installs the prebuilt wrapper and test
//        archive and runs every zfs_sweep_guest test against it.

import {
  ZFS_ADD_TESTS_GUEST_FOLDER,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
  zfsAddTestsNextestRunCommand,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  removeGuestPool,
  sweepPool,
} from './fixture.remove-the-guests-own-pool.ts';
import { sweepTestSteps, } from './fixture.run-the-zfs-sweep-guest-tests.ts';
import {
  OPENZFS_PREFIX,
  RECORD_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import type {
  GuestCaptureRunner,
  GuestRunner,
} from './the-command-a-guest-is-sent.ts';
import { worktreeAddModuleStep, } from './which-loaded-module-a-worktree-add-checks.ts';
import { installZfsAddTestsBuild, } from './what-the-add-tests-build-installs.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The sweep guest tests

/**
 The OpenZFS userspace's library and program paths for a prebuilt run, with no compiler or cargo directory on PATH.
 */
const STEP10_OPENZFS_PREBUILT: string = `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;



/**
 The sweep tests' checkout path, which the recipe makes as an empty folder each pool step.
 */
export const SWEEP_CHECKOUT_PATH = '/root/sweep-checkout';

/**
 The environment the sweep tests read inside the guest.

 @param options - the run's options, whose guest name the environment carries

 @returns shell assignments naming the sweep pool and checkout
 */
function sweepGuestEnvironment(options: Options): string {
  return `CLI_GIT_ZFS_SWEEP_GUEST=${options.backend
    .hostnameOf(options.name)} ` +
    `CLI_GIT_ZFS_SWEEP_POOL=${sweepPool.pool} `
    +
    `CLI_GIT_ZFS_SWEEP_SBIN=${OPENZFS_PREFIX}/sbin `
    +
    `CLI_GIT_ZFS_SWEEP_CHECKOUT=${SWEEP_CHECKOUT_PATH}`;
}

/**
 Make the plain pool the root sweep's guest tests build their encrypted and plain layouts on.
 The tests make and destroy their own datasets below it; this step only removes any earlier fixture and makes the pool.

 @param options - the run's options

 @param guest - the guest runner the pool script is sent through

 @example
 ```ts
 sweepGuestPool({ options, guest, });
 ```
 */
export function sweepGuestPool({
  options,
  guest
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
},): void {
  /**
   The sweep pool script.
   */
  const script = [
    'set -eu',
    `export ${STEP10_OPENZFS_PREBUILT}`,
    ...worktreeAddModuleStep({
      options,
      label: 'step 8 sweep',
    },),
    ...removeGuestPool(sweepPool,),
    `mkdir --parents ${sweepPool.root}`,
    `chmod 0755 ${sweepPool.root}`,
    `truncate --size 1G ${sweepPool.root}/pool.img`,
    `zpool create -f -O mountpoint=none ${sweepPool.pool} ${sweepPool.root}/pool.img`,
    `rm --recursive --force ${SWEEP_CHECKOUT_PATH} /root/sweep-encrypted-checkout /root/sweep-stale-checkout /root/sweep-slot-files-checkout /root/sweep-test-fixtures`,
    `mkdir --parents ${SWEEP_CHECKOUT_PATH}`,
    'rm --force /var/lib/git-policy-cli-second-pool.img',
    'rm --recursive --force /var/lib/second-checkout /etc/monochromatic-git-policy-cli /var/lib/monochromatic-git-policy-cli /run/git-worktree-clone-mount-probe /run/git-worktree-clone-mount-results',
    `zfs list -o name,mountpoint,mounted,canmount -r ${sweepPool.pool}`,
  ].join('\n');
  guest({
    options,
    script,
    log: 'step8-sweep-pool.log',
    timeout: RECORD_TIMEOUT_MS
  });
}

/**
 Install the prebuilt wrapper and test archive and run every `zfs_sweep_guest` test on the prepared pool.
 The step refuses a run that names no build folder, because `prepare-zfs` leaves no Rust toolchain in the guest.

 @param options - the run's options

 @param guest - the guest runner the suite script is sent through

 @param guestCapture - the guest capture the archive digest is read with

 @example
 ```ts
 sweepGuestArm({ options, guest, guestCapture, });
 ```
 */
export function sweepGuestArm({
  options,
  guest,
  guestCapture
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): void {
  if (options.addTestsBuildDir === undefined)
    throw new Error(`step 'zfs-sweep-arm' needs --add-tests-build-dir <directory> holding the build 'zfs-add-build' wrote`);
  installZfsAddTestsBuild({
    options,
    guest,
    guestCapture,
    logPrefix: 'step8-sweep',
  },);
  /**
   The prebuilt nextest runner the sweep suite starts.
   */
  const runner = zfsAddTestsNextestRunCommand();
  /**
   The script that runs every sweep guest test.
   */
  const script = [
    'set -eu',
    `cd ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`,
    'export HOME=/root',
    `export ${STEP10_OPENZFS_PREBUILT}`,
    `export ${sweepGuestEnvironment(options)}`,
    'export CLI_GIT_TEST_ROOT=/root/sweep-test-fixtures',
    ...sweepTestSteps(runner,),
  ].join('\n');
  guest({
    options,
    script,
    log: 'step8-sweep-suite.log',
    timeout: SUITE_TIMEOUT_MS
  });
}


//endregion The sweep guest tests
