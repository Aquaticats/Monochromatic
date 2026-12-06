/**
 Verifies the built Qwen Token Plan Individual extension registers the provider
 and lifecycle handlers Pi expects.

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
 `provider:qwen-token-plan-individual` its expected list names. Which
 registrations a verification refuses is one of the four open defects issue 621
 lists, so this file states the answer it had and decides nothing.

 Unlike NeuralWatt's, this factory reads no listing while it registers: it
 registers the provider from the checked-in snapshot and reaches the network only
 from the `session_start` handler, which this verification does not drive. So the
 factory is awaited with no bound, as this file awaited it before, and this round
 changes nothing about that.

 @module
 */

import {
  QWEN_TOKEN_PLAN_INDIVIDUAL_ROUTE,
} from '@monochromatic-dev/agent-harness-shared-qwen-token-plan-individual-listing/ts';
import {
  verifyBuiltExtension,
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
  'provider:qwen-token-plan-individual',
  'event:session_start',
  'event:session_shutdown',
] as const;

//endregion Constants

//region Verification

/**
 Verifies the built extension registers the provider and lifecycle handlers Pi
 expects, and names the route it serves.

 The route is named in the subject, so the line a passing run prints and every
 line a failing run prints carry it; nothing asserts it.

 @returns verification result text

 @throws when the built extension import or its registrations fail

 @example
 ```typescript
 console.log(await verifyExtension());
 ```
 */
async function verifyExtension(): Promise<string> {
  /**
   What the runner verified.
   */
  const { message, } = await verifyBuiltExtension({
    subject: `Qwen Token Plan Individual extension (route ${QWEN_TOKEN_PLAN_INDIVIDUAL_ROUTE})`,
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

  return message;
}

//endregion Verification

/**
 Run the verification and print its result.
 */
const result = await verifyExtension();
console.log(`PASS ${result}`,);
