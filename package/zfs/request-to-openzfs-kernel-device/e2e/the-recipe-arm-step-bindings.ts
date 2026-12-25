// The recipe's bindings for the step 3, 4, 6, 7, 16 and sweep arms, each through the recipe's own guest runners.
//
// What:  one function per arm step name, so the recipe's step table can choose each arm without naming a guest runner.

import type { Options, } from './the-options-a-guest-run-names.ts';
import {
  guest,
  guestCapture,
} from './running-a-command-on-the-guest.ts';
import { rebootGuest, } from './rebooting-the-guest.ts';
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

//region The other arms' bindings

/**
 The reboot a gate arm needs, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await rebootingTheGuest(options);
 ```
 */
export async function rebootingTheGuest(options: Options,): Promise<void> {
  await rebootGuest({ options, },);
}



/**
 Run the step 3 arm on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step3Arm(options);
 ```
 */
export async function step3Arm(options: Options,): Promise<void> {
  await step3({
    options,
    guest,
  },);
}

/**
 Make the step 3 pool on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step3PoolStep(options);
 ```
 */
export async function step3PoolStep(options: Options,): Promise<void> {
  await step3Pool({
    options,
    guest,
  },);
}

/**
 Run the step 4 attach arm on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step4Arm(options);
 ```
 */
export async function step4Arm(options: Options,): Promise<void> {
  await step4({
    options,
    guest,
  },);
}

/**
 Make the step 4 pool on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step4PoolStep(options);
 ```
 */
export async function step4PoolStep(options: Options,): Promise<void> {
  await step4Pool({
    options,
    guest,
  },);
}

/**
 Run the gate control arm on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await gateControlArm(options);
 ```
 */
export async function gateControlArm(options: Options,): Promise<void> {
  await gateArm({
    options,
    expectation: 'compatible',
    label: 'gate-control-arm',
    guest,
  },);
}

/**
 Patch the loaded module's release text and run the gate arm, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await gateVersionArmStep(options);
 ```
 */
export async function gateVersionArmStep(options: Options,): Promise<void> {
  await gateVersionArm({
    options,
    guest,
  },);
}

/**
 Swap two same-size members, reboot and run the gate arm that names both offsets, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await gateChangeArmStep(options);
 ```
 */
export async function gateChangeArmStep(options: Options,): Promise<void> {
  await gateChangeArm({
    options,
    guest,
    rebootGuest: rebootingTheGuest,
  },);
}

/**
 Make the step 7 pool on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step7PoolStep(options);
 ```
 */
export async function step7PoolStep(options: Options,): Promise<void> {
  await step7Pool({
    options,
    guest,
  },);
}

/**
 Run the step 7 arms on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step7ArmsStep(options);
 ```
 */
export async function step7ArmsStep(options: Options,): Promise<void> {
  await step7Arms({
    options,
    guest,
  },);
}

/**
 Record the step 7 run's versions and pull its logs, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step7RecordStep(options);
 ```
 */
export async function step7RecordStep(options: Options,): Promise<void> {
  await step7Record({
    options,
    guest,
  },);
}

/**
 Destroy the step 7 pool on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step7TeardownStep(options);
 ```
 */
export async function step7TeardownStep(options: Options,): Promise<void> {
  await step7Teardown({
    options,
    guest,
  },);
}

/**
 Make the step 16 pool on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step16PoolStep(options);
 ```
 */
export async function step16PoolStep(options: Options,): Promise<void> {
  await step16Pool({
    options,
    guest,
  },);
}

/**
 Destroy the step 16 pool on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step16TeardownStep(options);
 ```
 */
export async function step16TeardownStep(options: Options,): Promise<void> {
  await step16Teardown({
    options,
    guest,
  },);
}

/**
 Record the step 16 run's versions and pull its logs, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step16RecordStep(options);
 ```
 */
export async function step16RecordStep(options: Options,): Promise<void> {
  await step16Record({
    options,
    guest,
  },);
}

/**
 Run the whole step 16 arm on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await step16Arm(options);
 ```
 */
export async function step16Arm(options: Options,): Promise<void> {
  await step16({
    options,
    guest,
  },);
}

/**
 Make the sweep pool on the guest this run prepared, through the recipe's guest runner.

 @param options - the run's options

 @example
 ```ts
 await sweepPoolStep(options);
 ```
 */
export async function sweepPoolStep(options: Options,): Promise<void> {
  await sweepGuestPool({
    options,
    guest,
  },);
}

/**
 Run the sweep guest tests on the guest this run prepared, through the recipe's guest runner and capture.

 @param options - the run's options

 @example
 ```ts
 await sweepArmStep(options);
 ```
 */
export async function sweepArmStep(options: Options,): Promise<void> {
  await sweepGuestArm({
    options,
    guest,
    guestCapture,
  },);
}

//endregion The other arms' bindings
