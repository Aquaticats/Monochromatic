/**
 Verifies the built NeuralWatt extension registers the provider and lifecycle
 handlers Pi expects.

 The fake Pi API this file used to hold is gone: the verification now calls
 `verifyBuiltExtension` from
 `@monochromatic-dev/pi-shared-extension-verification`, which imports the built
 file, calls its factory against one fake host, and compares what the factory
 registered.

 Four points this package's own fake answered stay this package's answers, all
 four as it answered them on 2026-12-01: the host reports the level `'high'`
 before an extension sets a level; a provider registration is recorded by the
 name it was given or by the `id` of the provider object it was given; a
 registration the expected list does not name is accepted, because the old
 verification compared no list it did not expect; and the process-wide state the
 verification runs under is left unchanged, no `HOME` set. Which registrations a
 verification refuses is one of the four open defects issue 621 lists, so this
 file states the answer it had and decides nothing.

 The factory reads the provider's live listing before it registers anything, so
 the runner's call is raced against this file's own bound: a read that never
 settles fails the verification instead of hanging it, which is what the bound
 did while this file held the fake host.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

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
 Waits out {@link FACTORY_BOUND_MS} and ends the verification, unref'd so the wait
 never holds the process open on its own.

 Declared as an async function rather than a `then` on the delay, so it reads as
 the one thing it does: throw when the runner is still waiting.

 @throws when the bound has passed with the runner still unsettled

 @example
 ```typescript
 await Promise.race([running, expireWhenTheFactoryOutlivesTheBound()]);
 ```
 */
async function expireWhenTheFactoryOutlivesTheBound(): Promise<never> {
  await delay(
    FACTORY_BOUND_MS,
    undefined,
    { ref: false, },
  );
  throw new Error(`the extension factory did not settle within ${String(FACTORY_BOUND_MS,)} ms: it awaits the live listing read before it registers the provider, which is what the owner's answer of 2026-11-30 accepted for a start with no network`,);
}

/**
 Awaits the shared runner under this file's bound.

 The runner calls the extension's factory itself, so the bound races the runner's
 promise against the same expiry this file built when it drove the factory
 against its own fake.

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
  return await Promise.race([
    verification,
    expireWhenTheFactoryOutlivesTheBound(),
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
      recordsProviderAs: 'name-or-provider-id',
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
