// Making one attempt's guest, reusing a precreated create whose name matches or creating a new one.
//
// What:  hands a plan share the create that started while the archive built, or starts a new create when its name was
//        not prewarmed or the prewarmed create failed; records the create timing.
// Why here: the attempt's create step lives apart so the prewarming module and the share attempt both stay small.

import {
  createTheGuestAsAProgram,
} from './running-the-recipe-create-and-destroy-steps.ts';
import {
  secondsSince,
} from './the-add-suite-step-seconds.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import type {
  PrecreatedGuest,
} from './prewarming-add-suite-guests.ts';

//region Using or making the attempt's guest

/**
 Make one attempt's guest, reusing a precreated create whose name matches or creating a new one.

 @param guestOptions - this attempt's guest options

 @param shareName - name of the share whose attempt this is

 @param attempt - which attempt this is, starting at one

 @param timings - timing lines this run records

 @param machineState - holder of whether the guest may exist after this

 @param precreated - precreated guest for this share, when it had one

 @throws Error when the precreated create failed, so the attempt retries as a create failure

 @example
 ```ts
 await makeOrUseAttemptGuest({ guestOptions, shareName: 'suite-part-1', attempt: 1, timings, machineState, precreated });
 ```
 */
export async function makeOrUseAttemptGuest({
  guestOptions,
  shareName,
  attempt,
  timings,
  machineState,
  precreated,
}: {
  readonly guestOptions: Options;
  readonly shareName: string;
  readonly attempt: number;
  readonly timings: string[];
  readonly machineState: { mayExist: boolean };
  readonly precreated?: PrecreatedGuest;
},): Promise<void> {
  if (precreated !== undefined) {
    /**
     What the create that started while the archive was building answered.
     */
    const created = await precreated.outcome;
    if (!created.ok)
      throw new Error(created.errorText,);
    machineState.mayExist = true;
    timings.push(`${shareName} attempt ${String(attempt,)} create ${String(secondsSince(precreated.startedAt,),)} s (while the archive built)`,);
    return;
  }
  /**
   When this guest's create started.
   */
  const createStart = Date.now();
  await createTheGuestAsAProgram({ options: guestOptions, },);
  machineState.mayExist = true;
  timings.push(`${shareName} attempt ${String(attempt,)} create ${String(secondsSince(createStart,),)} s`,);
}

//endregion Using or making the attempt's guest
