/**
 Verifies the built Vercel Token Pass extension registers the provider and
 nothing else.

 The verification calls `verifyBuiltExtension` from
 `@monochromatic-dev/pi-shared-extension-verification`, which imports the built
 file, calls its factory against one fake host, and compares what the factory
 registered.

 The list states every registration the built extension makes, so a name nobody
 reviewed and a second handler on a listed event are both refused. The extension
 never calls `getThinkingLevel`, so the shared default `'off'` is what the host
 reports and no other value would change what this task verifies.

 @module
 */

import {
  VERCEL_TOKEN_PASS_PROVIDER_ID,
} from './constants.ts';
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
  `provider:${VERCEL_TOKEN_PASS_PROVIDER_ID}`,
] as const;

//endregion Constants

//region Verification

/**
 Verifies the built extension registers the provider Pi expects, and nothing
 else.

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
    subject: `Vercel Token Pass extension (provider ${VERCEL_TOKEN_PASS_PROVIDER_ID})`,
    builtExtensionUrl: BUILT_EXTENSION_URL,
    expectedRegistrations: EXPECTED_REGISTRATIONS,
    // The list names every registration the built extension makes, so a name
    // nobody reviewed and a second handler on a listed event are both refused.
    unexpectedRegistrations: 'refused',
    // This package's verification sets no HOME and changes no working folder.
    processState: 'unchanged',
    host: {
      // `index.ts` never calls `getThinkingLevel`, so the shared default states
      // the level and no other value would change what this task verifies.
      thinkingLevel: 'off',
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
