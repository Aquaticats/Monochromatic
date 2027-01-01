/**
 Verifies the built pi guardrail extension registers the Pi events this
 package expects.

 The verification used to fake Pi's whole extension interface in this file; it
 now calls the shared runner, which records what the built factory registered.

 One point this package's own fake answered stays its answer: a throwaway `HOME`
 the verification puts back.

 The thinking level is not one of them. The built extension registers its
 handlers without reading `getThinkingLevel`, so no value the host
 reports can change what this verification sees, and it states the shared default
 `'off'`.

 @module
 */

import { verifyBuiltExtension, } from '@monochromatic-dev/pi-shared-extension-verification/ts';

//region Constants

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 Registrations the built extension must make, in the names a verification compares.
 */
const EXPECTED_REGISTRATIONS = [
  'event:tool_call',
  // Puts the note before heavy work at the end of a result.
  'event:tool_result',
] as const;

//endregion Constants

//region Verification

/**
 What the verification proved, naming every registration the built extension made.

 @throws when the built module is not an extension, an expected registration is
 missing, or the extension registers one the list does not name

 @example
 ```sh
 pants --no-pantsd export-codegen //package/pi-plugin/guardrail:verify.extension
 ```
 */
const { message, } = await verifyBuiltExtension({
  subject: 'pi guardrail extension',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  expectedRegistrations: EXPECTED_REGISTRATIONS,
  // The list names every registration the built extension makes, so a name
  // nobody reviewed and a second handler on a listed event are both refused.
  unexpectedRegistrations: 'refused',
  // This package's fake set `HOME` to a throwaway folder and put back the one it
  // found; `config.ts` reads `HOME` to find a user's config.
  processState: 'home-restored',
  host: {
    // `index.ts` never calls `getThinkingLevel`, so the shared default states the
    // level and no other value would change what this task verifies.
    thinkingLevel: 'off',
  },
},);

console.log(message,);

//endregion Verification
