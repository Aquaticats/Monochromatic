// The whole step 10 add arm, in one guest, in the order its records need.
//
// What:  runs the pool, the add suite, the split arms a reboot and a power cut and the red control, then tears the
//        pool down and records the logs even when an arm failed, and throws the first failure after that.

import type {
  GuestCaptureRunner,
  GuestRunner,
} from './the-command-a-guest-is-sent.ts';
import { caughtWhile, } from './the-failure-a-step-keeps.ts';
import type { RebootGuest, } from './the-step-6-gate-arms-a-guest-runs.ts';
import {
  step10Arms,
  step10OriginSnapshot,
  step10Pool,
} from './the-step-10-add-suite-a-guest-runs.ts';
import {
  step10BootAfter,
  step10BootBefore,
  step10BootPlant,
  step10BootReboot,
  step10PowerAfter,
} from './the-step-10-split-arms-a-guest-runs.ts';
import { step10PowerBefore, } from './the-step-10-power-cut-arms-a-guest-runs.ts';
import {
  step10Record,
  step10Teardown,
} from './the-step-10-teardown-and-record.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The whole step 10 arm

/**
 Run step 10's pool, its suite, the two arms a reboot and a power cut split, and the teardown, in the guest the driver
 prepared, and pull the logs even when an arm failed.

 The order is one guest's: the suite's own arms, then T27's two records written, the guest rebooted, T27's record read
 after the reboot and after an export and import of its dataset, then the red control's replaced folder required to fail,
 then T28's record written and the guest's power cut the instant it is, and that record read back.

 @param options - the run's options

 @param guest - the guest runner the arm scripts are sent through

 @param guestCapture - the guest capture the archive digest is read with

 @param guestThroughTheCut - the guest runner that expects a cut command's guest to stop answering

 @param rebootGuest - the reboot the split arm needs, which writes the step 10 reboot log

 @throws Error for the first failing arm, or the teardown's own failure when no arm failed

 @example
 ```ts
 await step10({ options, guest, guestCapture, guestThroughTheCut, rebootGuest, });
 ```
 */
export async function step10({
  options,
  guest,
  guestCapture,
  guestThroughTheCut,
  rebootGuest,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
  readonly guestThroughTheCut: GuestRunner;
  readonly rebootGuest: RebootGuest;
},): Promise<void> {
  /**
   The first failure the arms threw, or null when every arm ran.
   */
  const failure: unknown = await caughtWhile(async function runTheStep10Arms(): Promise<void> {
    await step10Pool({
      options,
      guest,
    },);
    await step10OriginSnapshot({
      options,
      guest,
      guestCapture,
    },);
    await step10Arms({
      options,
      guest,
      guestCapture,
    },);
    await step10BootBefore({
      options,
      guest,
      guestCapture,
    },);
    await step10BootReboot({
      options,
      rebootGuest,
    },);
    // The read comes before the plant: the plant replaces a folder of the checkout, which a half after the reboot
    // imports and mounts, and the green half must read the record before the red one is allowed to fail.
    await step10BootAfter({
      options,
      guest,
      guestCapture,
    },);
    await step10BootPlant({
      options,
      guest,
      guestCapture,
    },);
    await step10PowerBefore({
      options,
      guest,
      guestThroughTheCut,
      guestCapture,
    },);
    await step10PowerAfter({
      options,
      guest,
      guestCapture,
    },);
  },);
  /**
   The failure the teardown threw, or null when it completed.
   */
  const teardownFailure: unknown = await caughtWhile(async function runTheStep10Teardown(): Promise<void> {
    await step10Teardown({
      options,
      guest,
    },);
  },);
  if (teardownFailure !== null) {
    if (failure === null)
      throw (Error.isError(teardownFailure,)) ? teardownFailure : new Error('the step 10 teardown failed with a value that is no error',);
    console.error(
      'step 10: the teardown also failed:',
      teardownFailure,
    );
  }
  /**
   The failure the record step threw, or null when it completed.
   */
  const recordFailure: unknown = await caughtWhile(async function runTheStep10Record(): Promise<void> {
    await step10Record({
      options,
      guest,
    },);
  },);
  if (recordFailure !== null)
    console.error(
      'step 10: recording also failed:',
      recordFailure,
    );
  if (failure !== null)
    throw (Error.isError(failure,)) ? failure : new Error('the step 10 arm failed with a value that is no error',);
}

//endregion The whole step 10 arm
