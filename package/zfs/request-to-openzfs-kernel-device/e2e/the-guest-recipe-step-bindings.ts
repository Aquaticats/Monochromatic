// The recipe's step table entries, each bound to the recipe's own guest runners.
//
// What:  one function per step name the recipe dispatches, so run-fixture.ts holds only the reading of the options
//        and the choice of the step while every step receives the guest runners from one place.

import type { Options, } from './the-options-a-guest-run-names.ts';
import {
  guest,
  guestCapture,
  guestThroughTheCut,
} from './running-a-command-on-the-guest.ts';
import { rebootGuest, } from './rebooting-the-guest.ts';
import { create, } from './creating-the-guest.ts';
import { prepare, } from './preparing-the-guest.ts';
import { run, } from './running-the-zfs-suites-in-a-guest.ts';
import { record, } from './recording-the-run-in-a-guest.ts';
import { destroy, } from './destroying-the-guest.ts';
import { runThenDestroy, } from './running-a-whole-suite-on-one-guest.ts';
import { buildZfsAddTestsOutsideTheGuest, } from './building-the-add-tests-outside-a-guest.ts';
import { runAddSuiteAcrossGuests, } from './running-the-add-suite-across-guests.ts';
import {
  step10Account,
  step10Arms,
  step10OriginSnapshot,
  step10Pool,
} from './the-step-10-add-suite-a-guest-runs.ts';
import {
  step10BootAfter,
  step10BootBefore,
  step10BootPlant,
  step10BootReboot,
  step10LogDraftAfter,
  step10PowerAfter,
} from './the-step-10-split-arms-a-guest-runs.ts';
import {
  step10LogDraftBefore,
  step10PowerBefore,
} from './the-step-10-power-cut-arms-a-guest-runs.ts';
import {
  step10Record,
  step10Teardown,
} from './the-step-10-teardown-and-record.ts';
import { step10, } from './the-step-10-arm-a-guest-runs.ts';
import {
  gateArm,
  gateChangeArm,
  gateVersionArm,
} from './the-step-6-gate-arms-a-guest-runs.ts';
import {
  step4,
  step4Pool,
} from './the-step-4-arm-a-guest-runs.ts';
import {
  step7Arms,
  step7Pool,
  step7Record,
  step7Teardown,
} from './the-step-7-arm-a-guest-runs.ts';
import {
  step16,
  step16Pool,
  step16Record,
  step16Teardown,
} from './the-step-16-arm-a-guest-runs.ts';
import {
  sweepGuestArm,
  sweepGuestPool,
} from './the-sweep-guest-tests-a-guest-runs.ts';
import {
  step3,
  step3Pool,
} from './the-step-3-arm-a-guest-runs.ts';

//region The guest runner bindings

/**
 Create the guest and leave no machine behind when its create fails.

 @param options - the run's options

 @example
 ```ts
 createStep(options);
 ```
 */
export async function createStep(options: Options,): Promise<void> {
  await create({ options, },);
}

/**
 Prepare the guest for the run's step, through the recipe's guest runners.

 @param options - the run's options

 @example
 ```ts
 await prepareStep(options);
 ```
 */
export async function prepareStep(options: Options,): Promise<void> {
  await prepare({
    options,
    guest,
    guestCapture,
  },);
}

/**
 Push the crate, build it inside the guest, and run the suites there.

 @param options - the run's options

 @example
 ```ts
 await runStep(options);
 ```
 */
export async function runStep(options: Options,): Promise<void> {
  await run({
    options,
    guest,
  },);
}

/**
 Record the run's versions and teardown evidence through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await recordStep(options);
 ```
 */
export async function recordStep(options: Options,): Promise<void> {
  await record({
    options,
    guest,
  },);
}

/**
 Release the guest unless the run asked to keep it.

 @param options - the run's options

 @example
 ```ts
 destroyStep(options);
 ```
 */
export async function destroyStep(options: Options,): Promise<void> {
  await destroy(options,);
}

/**
 Run a whole suite on a guest this invocation created.

 @param options - the run's options

 @example
 ```ts
 await wholeSuiteStep(options);
 ```
 */
export async function wholeSuiteStep(options: Options,): Promise<void> {
  await runThenDestroy({
    options,
    guest,
    guestCapture,
  },);
}

/**
 The step 10 orderly reboot, which writes its own log.

 @param options - the run's options

 @example
 ```ts
 await rebootingTheStep10Guest(options);
 ```
 */
export async function rebootingTheStep10Guest(options: Options,): Promise<void> {
  await rebootGuest({
    options,
    log: 'step10-reboot.log',
  },);
}

/**
 Build the wrapper and its add test program once outside the guest.

 @param options - the run's options

 @example
 ```ts
 await buildZfsAddTestsStep(options);
 ```
 */
export async function buildZfsAddTestsStep(options: Options,): Promise<void> {
  await buildZfsAddTestsOutsideTheGuest(options,);
}

/**
 Build the archive on a rented machine and run the add suite across several guests side by side.

 @param options - the run's options

 @example
 ```ts
 await addSuiteStep(options);
 ```
 */
export async function addSuiteStep(options: Options,): Promise<void> {
  await runAddSuiteAcrossGuests(options,);
}

//endregion The guest runner bindings

//region The step 10 bindings

/**
 Make the step 10 pool on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step10PoolStep(options);
 ```
 */
export async function step10PoolStep(options: Options,): Promise<void> {
  await step10Pool({
    options,
    guest,
  },);
}

/**
 Run the step 10 add suite and the split arms in order on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10Step(options);
 ```
 */
export async function step10Step(options: Options,): Promise<void> {
  await step10({
    options,
    guest,
    guestCapture,
    guestThroughTheCut,
    rebootGuest: rebootingTheStep10Guest,
  },);
}

/**
 Run the step 10 root add suite on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10ArmsStep(options);
 ```
 */
export async function step10ArmsStep(options: Options,): Promise<void> {
  await step10Arms({
    options,
    guest,
    guestCapture,
  },);
}

/**
 Run the delegated step 10 add on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10AccountStep(options);
 ```
 */
export async function step10AccountStep(options: Options,): Promise<void> {
  await step10Account({
    options,
    guest,
    guestCapture,
  },);
}

/**
 Run T27's first half on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10BootBeforeStep(options);
 ```
 */
export async function step10BootBeforeStep(options: Options,): Promise<void> {
  await step10BootBefore({
    options,
    guest,
    guestCapture,
  },);
}

/**
 Reboot the step 10 guest between T27's halves.

 @param options - the run's options

 @example
 ```ts
 await step10BootRebootStep(options);
 ```
 */
export async function step10BootRebootStep(options: Options,): Promise<void> {
  await step10BootReboot({
    options,
    rebootGuest: rebootingTheStep10Guest,
  },);
}

/**
 Run T27's red control on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10BootPlantStep(options);
 ```
 */
export async function step10BootPlantStep(options: Options,): Promise<void> {
  await step10BootPlant({
    options,
    guest,
    guestCapture,
  },);
}

/**
 Run T27's second half on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10BootAfterStep(options);
 ```
 */
export async function step10BootAfterStep(options: Options,): Promise<void> {
  await step10BootAfter({
    options,
    guest,
    guestCapture,
  },);
}

/**
 Run T28's first half on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10PowerBeforeStep(options);
 ```
 */
export async function step10PowerBeforeStep(options: Options,): Promise<void> {
  await step10PowerBefore({
    options,
    guest,
    guestThroughTheCut,
    guestCapture,
  },);
}

/**
 Run T28's second half on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10PowerAfterStep(options);
 ```
 */
export async function step10PowerAfterStep(options: Options,): Promise<void> {
  await step10PowerAfter({
    options,
    guest,
    guestCapture,
  },);
}

/**
 Run the log-only draft arm's first half on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10LogDraftBeforeStep(options);
 ```
 */
export async function step10LogDraftBeforeStep(options: Options,): Promise<void> {
  await step10LogDraftBefore({
    options,
    guest,
    guestThroughTheCut,
    guestCapture,
  },);
}

/**
 Run the log-only draft arm's second half on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10LogDraftAfterStep(options);
 ```
 */
export async function step10LogDraftAfterStep(options: Options,): Promise<void> {
  await step10LogDraftAfter({
    options,
    guest,
    guestCapture,
  },);
}

/**
 Take down the step 10 pool on the guest this run prepared.

 @param options - the run's options

 @example
 ```ts
 await step10TeardownStep(options);
 ```
 */
export async function step10TeardownStep(options: Options,): Promise<void> {
  await step10Teardown({
    options,
    guest,
  },);
}

/**
 Record the step 10 run's versions and pull its logs.

 @param options - the run's options

 @example
 ```ts
 await step10RecordStep(options);
 ```
 */
export async function step10RecordStep(options: Options,): Promise<void> {
  await step10Record({
    options,
    guest,
  },);
}

/**
 Run only the origin snapshot mount arm against the step 10 pool.

 @param options - guest and logs shared by the run

 @example
 ```ts
 await step10OriginSnapshotStep(options);
 ```
 */
export async function step10OriginSnapshotStep(options: Options,): Promise<void> {
  await step10OriginSnapshot({
    options,
    guest,
    guestCapture,
  },);
}

//endregion The step 10 bindings
