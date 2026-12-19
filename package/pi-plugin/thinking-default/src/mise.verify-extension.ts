/**
 Verifies the built thinking-default extension registers the Pi events this
 package expects.

 The verification used to fake Pi's whole extension interface in this file; it
 now calls the shared runner, which records what the built factory registered.

 One point this package's own fake answered stays its answer: no `HOME` of its
 own, so the verification leaves the process-wide state where it found it.

 The thinking level is not one of them. The built extension reads
 `getThinkingLevel` only inside the `session_start` and `model_select` handlers
 this verification registers and never drives, so the level the host reports
 cannot change what is verified and the shared default `'off'` stands. The policy
 that reads and writes the level is driven by
 `src/apply-thinking-default.unit.test.ts`, which states the levels it exercises.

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
  'event:session_start',
  'event:model_select',
] as const;

//endregion Constants

//region Verification

/**
 What the verification proved, naming every registration the built extension made.

 @throws when the built module is not an extension, an expected registration is
 missing, or the extension registers one the list does not name

 @example
 ```sh
 pants --no-pantsd export-codegen //package/pi-plugin/thinking-default:verify.extension
 ```
 */
const { message, } = await verifyBuiltExtension({
  subject: 'thinking-default extension',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  expectedRegistrations: EXPECTED_REGISTRATIONS,
  // The list names every registration the built extension makes, so a name
  // nobody reviewed and a second handler on a listed event are both refused.
  unexpectedRegistrations: 'refused',
  // This package's fake set no `HOME` and changed no working folder.
  processState: 'unchanged',
  host: {
    // The handlers this verification never drives are the only place the
    // extension reads the level, so the shared default stands and no other value
    // would change what this task verifies.
    thinkingLevel: 'off',
  },
},);

console.log(message,);

//endregion Verification
