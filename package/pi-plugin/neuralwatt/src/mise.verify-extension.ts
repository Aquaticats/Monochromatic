/**
 Verifies the built NeuralWatt extension registers the provider and lifecycle
 handlers Pi expects.

 The fake Pi API this file used to hold is gone: the verification now calls
 `verifyBuiltExtension` from
 `@monochromatic-dev/pi-shared-extension-verification`, which imports the built
 file, calls its factory against one fake host, and compares what the factory
 registered.

 Three points this package's own fake answered stay this package's answers, all
 three as it answered them on 2026-12-01: the host reports the level `'high'`
 before an extension sets a level; a registration the expected list does not name
 is accepted, because the old verification compared no list it did not expect;
 and the process-wide state the verification runs under is left unchanged, no
 `HOME` set. A provider registration is no point of this file's: the host records
 the object the factory passes under its own `id`, which is the
 `provider:neuralwatt` its expected list names. Which registrations a
 verification refuses is one of the four open defects issue 621 lists, so this
 file states the answer it had and decides nothing.

 The factory reads the provider's live listing before it registers anything, so
 the runner's call is raced against this file's own bound: a read that never
 settles fails the verification instead of hanging it, which is what the bound
 did while this file held the fake host.

 @module
 */

import {
  NEURALWATT_ROUTE,
} from '@monochromatic-dev/agent-harness-shared-neuralwatt-listing/ts';
import {
  verifyBuiltExtension,
  type VerifiedExtension,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';

//region Constants

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 Expected registrations from the extension entry point.
 */
const EXPECTED_REGISTRATIONS = [
  'provider:neuralwatt',
  'event:session_start',
  'event:session_shutdown',
] as const;

/**
 Bound this verification waits for the extension factory.

 The factory reads the provider's live listing before it registers anything, and
 a read with no network waits up to the shared 10,000 ms listing bound; the bound
 here sits above that so a slow but working read still passes, and a read that
 never settles is reported instead of hanging the task.
 */
const FACTORY_BOUND_MS = 15_000;

//endregion Constants

//region The bound the factory runs under

/**
 Awaits the shared runner under this file's bound.

 The runner calls the extension's factory itself, so the bound races the runner's
 promise against the same `FACTORY_BOUND_MS` expiry this file built when it drove
 the factory. The wait is a timer that holds this process open until it is
 cleared, and it is cleared when the race settles either way: an unref'd wait of
 2026-12-06 was measured not to fire at all when nothing else kept the loop alive,
 and the task then ended on Node's unsettled top-level await with no line naming
 the bound.

 @param verification - the runner's promise for this extension

 @returns what the runner verified

 @throws when the verification has not settled within {@link FACTORY_BOUND_MS}

 @example
 ```typescript
 const verified = await boundedVerification(running);
 ```
 */
async function boundedVerification(
  verification: Promise<VerifiedExtension>,
): Promise<VerifiedExtension> {
  /**
   The expiry's promise and its rejection, so the timer ends the race without a
   promise chain.
   */
  const {
    promise: expiry,
    reject: expire,
  } = Promise.withResolvers<never>();
  /**
   The wait that ends the verification, held so the disposer can clear it.
   */
  const timer = setTimeout(
    function expireTheVerification(): void {
      expire(new Error(`the extension factory did not settle within ${String(FACTORY_BOUND_MS,)} ms: it awaits the live listing read before it registers the provider, which is what the owner's answer of 2026-11-30 accepted for a start with no network`,),);
    },
    FACTORY_BOUND_MS,
  );
  /**
   Clears the wait whether the race was won or lost, so a passing run exits as
   soon as it has printed.
   */
  using _expiry = {
    [Symbol.dispose](): void {
      clearTimeout(timer,);
    },
  };
  return await Promise.race([
    verification,
    expiry,
  ],);
}

//endregion The bound the factory runs under

//region Verification

/**
 Verifies the built extension registers the provider and lifecycle handlers Pi
 expects, and names the route it serves.

 The route is named in the subject, so the line a passing run prints and every
 line a failing run prints carry it; nothing asserts it.

 @returns verification result text

 @throws when the built extension import, its registrations, or the factory wait
 fails

 @example
 ```typescript
 console.log(await verifyExtension());
 ```
 */
async function verifyExtension(): Promise<string> {
  /**
   The runner's promise for this extension, whose factory reads a live listing.
   */
  const running = verifyBuiltExtension({
    subject: `NeuralWatt extension (route ${NEURALWATT_ROUTE})`,
    builtExtensionUrl: BUILT_EXTENSION_URL,
    expectedRegistrations: EXPECTED_REGISTRATIONS,
    // This package reported only the registrations it expected before 2026-12-01.
    unexpectedRegistrations: 'accepted',
    // This package's fake set no `HOME` and changed no working folder.
    processState: 'unchanged',
    host: {
      thinkingLevel: 'high',
    },
  },);

  /**
   What the runner verified.
   */
  const { message, } = await boundedVerification(running,);

  return message;
}

//endregion Verification

/**
 Run the verification and print its result.
 */
const result = await verifyExtension();
console.log(`PASS ${result}`,);
