// Running a whole suite on a guest this invocation created.
//
// What:  creates the guest, prepares it, runs the requested suite through its step, records what the run left when the
//        binding suite failed, and releases the guest unless the run asked to keep it.

import { create, } from './creating-the-guest.ts';
import { destroy, } from './destroying-the-guest.ts';
import { prepare, } from './preparing-the-guest.ts';
import { record, } from './recording-the-run-in-a-guest.ts';
import { run, } from './running-the-zfs-suites-in-a-guest.ts';
import type {
  GuestCaptureRunner,
  GuestRunner,
} from './the-command-a-guest-is-sent.ts';
import { step3, } from './the-step-3-arm-a-guest-runs.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region A whole suite on one guest

/**
 Run a whole suite on a guest this invocation created.

 Creation owns recovery from a failed request. A refused name can belong to another run.
 Start the cleanup scope only after creation has returned.

 @param options - requested suite, guest name and retention settings

 @param guest - the guest runner the suite's scripts are sent through

 @param guestCapture - the guest capture the kernel release is read with

 @throws Error for the first failing operation, including a failed deletion after a successful suite

 @example
 ```ts
 await runThenDestroy({ options, guest, guestCapture, });
 ```
 */
export async function runThenDestroy({
  options,
  guest,
  guestCapture,
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
},): Promise<void> {
  await create({ options, },);
  /**
   The wrapper arm pulls its own logs. Only the binding suites need the separate recording step.
   */
  const wrapper = options.step === 'arm';
  try {
    await prepare({
      options,
      guest,
      guestCapture,
    },);
    if (wrapper) {
      await step3({
        options,
        guest,
      },);
    }
    else {
      await run({
        options,
        guest,
      },);
      await record({
        options,
        guest,
      },);
    }
  }
  catch (error) {
    if (!wrapper) {
      try {
        await record({
          options,
          guest,
        },);
      }
      catch (recordFailure) {
        console.error(`zfs step 2 fixture: recording '${options.name}' also failed: ${String(recordFailure,)}`,);
      }
    }
    try {
      await releaseAfterRun({ options, },);
    }
    catch (destruction) {
      console.error(`zfs fixture: destroying '${options.name}' also failed: ${String(destruction,)}`,);
    }
    throw (Error.isError(error,)) ? error : new Error(String(error,),);
  }
  await releaseAfterRun({ options, },);
}

/**
 Release the guest after the suite, unless this run explicitly asked to keep it.

 @param options - guest this run created and its retention setting

 @throws Error when deleting the guest fails

 @example
 ```ts
 await releaseAfterRun({ options, });
 ```
 */
export async function releaseAfterRun({ options, }: { readonly options: Options },): Promise<void> {
  if (options.keepGuest)
    console.log(`zfs fixture: --keep-guest kept '${options.name}' to inspect and destroy`,);
  else
    await destroy(options,);
}

//endregion A whole suite on one guest
