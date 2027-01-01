// The step 10 arms that a reboot or a power cut splits into two halves.
//
// What:  runs one half of a split add arm by test name, the red control that must refuse, the plant that replaces a
//        record's slot folder, the orderly reboot and the power cut with the probing that waits for the guest to
//        answer again.

import {
  RECORD_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  type GuestCaptureRunner,
  type GuestRunner,
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import type { RebootGuest, } from './the-step-6-gate-arms-a-guest-runs.ts';
import {
  STEP10_AFTER,
  STEP10_BEFORE,
  STEP10_BOOT_PLANT_SLOT,
  STEP10_BOOT_TEST,
  STEP10_CHECKOUT_PATH,
  STEP10_LOG_DRAFT_TEST,
  STEP10_PHASE_VARIABLE,
  STEP10_PLANT_REFUSAL,
  STEP10_POWER_TEST,
  step10Environment,
  step10TestRunOf,
} from './the-step-10-arm-paths.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import { installZfsAddTestsBuild, } from './what-the-add-tests-build-installs.ts';

//region The split arms

/**
 Run one half of a split arm in the guest the arms step built the wrapper in:
 one test by name, the half in its environment, and the arm's own measurement lines required in the log.
 Why one test by name: the other half of the same arm runs on the other side of a reboot or a cut, so the suite's
 single invocation cannot hold either arm.

 @param options - the run's options

 @param phase - the half named in `CLI_GIT_ZFS_ADD_PHASE`

 @param test - the test name the filter runs alone

 @param log - the log name the guest writes and this run keeps

 @param guest - the guest runner the arm script is sent through

 @param guestCapture - the guest capture the archive digest is read with

 @throws Error when the arm did not print its own pass and measurement lines

 @example
 ```ts
 await step10SplitArm({ options, phase: STEP10_BEFORE, test: STEP10_BOOT_TEST, log: 'step10-boot-before', guest, guestCapture, });
 ```
 */
export async function step10SplitArm({
  options,
  phase,
  test,
  log,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly phase: string;
  readonly test: string;
  readonly log: string;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  if (options.addTestsBuildDir !== undefined) {
    await installZfsAddTestsBuild({
      options,
      guest,
      guestCapture,
    },);
  }
  /**
   Where this arm enters, which environment it reads and which runner starts its one test.
   */
  const run = step10TestRunOf(options,);
  /**
   The script that runs the one test of this half.
   */
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    `export ${STEP10_PHASE_VARIABLE}=${phase}`,
    // The end of the log is shown for a failing half too; `set -e` alone would end the script before it.
    `${run.runner} --filterset "test(zfs_add_guest::${test})" > /root/${log}.log 2>&1 || { status=$?; tail --lines=60 /root/${log}.log; exit "$status"; }`,
    `tail --lines=40 /root/${log}.log`,
    `grep --quiet "^test zfs_add_guest::${test}" /root/${log}.log`,
    `grep --quiet "^MEASUREMENT " /root/${log}.log`,
  ].join('\n');
  await guest({
    options,
    script,
    log: `${log}.log`,
    timeout: SUITE_TIMEOUT_MS,
  },);
}

/**
 Run one half of a split arm that must refuse:
 the exit status must be non-zero and the log must carry the arm's own words for what it compared,
 because a run that failed for another reason would otherwise pass this control.

 @param options - the run's options

 @param test - the test name the filter runs alone

 @param log - the log name the guest writes and this run keeps

 @param refusal - the arm's own words the refusal must carry

 @param guest - the guest runner the arm script is sent through

 @param guestCapture - the guest capture the archive digest is read with

 @throws Error when the arm exited zero or did not carry its own refusal

 @example
 ```ts
 await step10SplitArmRed({ options, test: STEP10_BOOT_TEST, log: 'step10-boot-plant-red', refusal: STEP10_PLANT_REFUSAL, guest, guestCapture, });
 ```
 */
export async function step10SplitArmRed({
  options,
  test,
  log,
  refusal,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly test: string;
  readonly log: string;
  readonly refusal: string;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  if (options.addTestsBuildDir !== undefined) {
    await installZfsAddTestsBuild({
      options,
      guest,
      guestCapture,
    },);
  }
  /**
   Where this refusing arm enters, which environment it reads and which runner starts its one test.
   */
  const run = step10TestRunOf(options,);
  /**
   The script that runs the one test that must refuse.
   */
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    `export ${STEP10_PHASE_VARIABLE}=${STEP10_AFTER}`,
    `export CLI_GIT_ZFS_ADD_PLANT=1`,
    `if ${run.runner} --filterset "test(zfs_add_guest::${test})" > /root/${log}.log 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=40 /root/${log}.log`,
    'test "$status" != 0',
    `grep --quiet ${shellQuote(refusal)} /root/${log}.log`,
  ].join('\n');
  await guest({
    options,
    script,
    log: `${log}.log`,
    timeout: SUITE_TIMEOUT_MS,
  },);
}

/**
 T27's first half:
 two whole adds whose record identities are checked against the live folder and dataset,
 and the records kept on the guest's own disk.

 @param options - the run's options

 @param guest - the guest runner the arm script is sent through

 @param guestCapture - the guest capture the archive digest is read with

 @example
 ```ts
 await step10BootBefore({ options, guest, guestCapture, });
 ```
 */
export async function step10BootBefore({
  options,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  await step10SplitArm({
    options,
    phase: STEP10_BEFORE,
    test: STEP10_BOOT_TEST,
    log: 'step10-boot-before',
    guest,
    guestCapture,
  },);
}

/**
 The orderly reboot between T27's halves, which leaves the pool unimported and the guest's page cache empty.

 @param options - the run's options

 @param rebootGuest - the reboot the split arm needs, which writes the step 10 reboot log

 @example
 ```ts
 await step10BootReboot({ options, rebootGuest, });
 ```
 */
export async function step10BootReboot({
  options,
  rebootGuest,
}: {
  readonly options: Options;
  readonly rebootGuest: RebootGuest;
},): Promise<void> {
  await rebootGuest(options,);
}

/**
 T27's red control:
 the slot's folder is replaced with an empty one of the same name,
 so the record's `slotIdentity=` names an object that no longer exists at that path,
 and the next half must refuse naming both identities.
 The replacement is a move and a make in the checkout dataset, so the new folder answers another inode and another birth
 time while the record still holds the old one.

 @param options - the run's options

 @param guest - the guest runner the plant script is sent through

 @param guestCapture - the guest capture the archive digest is read with

 @throws Error when the plant or the red arm fails

 @example
 ```ts
 await step10BootPlant({ options, guest, guestCapture, });
 ```
 */
export async function step10BootPlant({
  options,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  /**
   The slot folder the plant replaces.
   */
  const slot = `${STEP10_CHECKOUT_PATH}/.claude/worktrees/${STEP10_BOOT_PLANT_SLOT}`;
  /**
   Where the slot's own folder is moved before its replacement is made.
   */
  const moved = `${slot}-planted-away`;
  /**
   The script that moves the slot's folder away and makes an empty folder of the same name.
   */
  const script = [
    'set -eu',
    // The reboot ended every mount, so the folder below the slot answers; it still holds the pointer file Git wrote
    // there, which the record names in `pointer=`, and the replacement is a fresh empty folder that answers another
    // inode and another birth time.
    `mv ${slot} ${moved}`,
    `mkdir --mode=0755 ${slot}`,
    `test -d ${slot}`,
    `test ! -e ${slot}/.git`,
  ].join('\n');
  await guest({
    options,
    script,
    log: 'step10-boot-plant.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  await step10SplitArmRed({
    options,
    test: STEP10_BOOT_TEST,
    log: 'step10-boot-plant-red',
    refusal: STEP10_PLANT_REFUSAL,
    guest,
    guestCapture,
  },);
}

/**
 T27's second half: the record read after the reboot, then after an export and import of its dataset.

 @param options - the run's options

 @param guest - the guest runner the arm script is sent through

 @param guestCapture - the guest capture the archive digest is read with

 @example
 ```ts
 await step10BootAfter({ options, guest, guestCapture, });
 ```
 */
export async function step10BootAfter({
  options,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  await step10SplitArm({
    options,
    phase: STEP10_AFTER,
    test: STEP10_BOOT_TEST,
    log: 'step10-boot-after',
    guest,
    guestCapture,
  },);
}

/**
 T28's second half: the record the route flushed read back after the guest lost power.

 @param options - the run's options

 @param guest - the guest runner the arm script is sent through

 @param guestCapture - the guest capture the archive digest is read with

 @example
 ```ts
 await step10PowerAfter({ options, guest, guestCapture, });
 ```
 */
export async function step10PowerAfter({
  options,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  await step10SplitArm({
    options,
    phase: STEP10_AFTER,
    test: STEP10_POWER_TEST,
    log: 'step10-power-after',
    guest,
    guestCapture,
  },);
}

/**
 The log-only draft arm's second half: the next command mounts, replays the log and keeps the draft.

 @param options - the run's options

 @param guest - the guest runner the arm script is sent through

 @param guestCapture - the guest capture the archive digest is read with

 @example
 ```ts
 await step10LogDraftAfter({ options, guest, guestCapture, });
 ```
 */
export async function step10LogDraftAfter({
  options,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  await step10SplitArm({
    options,
    phase: STEP10_AFTER,
    test: STEP10_LOG_DRAFT_TEST,
    log: 'step10-log-draft-after',
    guest,
    guestCapture,
  },);
}

//endregion The split arms
