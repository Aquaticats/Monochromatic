/**
 Verifies the built Pi Search Fetch extension registers its two model tools, and
 nothing else, through the shared fake host.

 The extension sends its tools into the host one at a time and reads nothing back,
 so this verification states the recording it compares and the two points its own
 fake answered before 2026-12-01: a provider registration recorded as
 `String(providerOrName)`, and a thinking level of `'off'`.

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
  'tool:web_search',
  'tool:web_fetch',
] as const;

//endregion Constants

//region Verification

/**
 Runs the verification and prints what it proved.

 @throws when the built module is not an extension, when a tool is missing, or
 when the extension registers something this verification refuses

 @example
 ```sh
 mise run //package/search-fetch/pi-plugin:verify:extension
 ```
 */
async function main(): Promise<void> {
  /**
   What the verification proved.
   */
  const { message, } = await verifyBuiltExtension({
    subject: 'Pi Search Fetch extension',
    builtExtensionUrl: BUILT_EXTENSION_URL,
    expectedRegistrations: EXPECTED_REGISTRATIONS,
    // This package refused an unexpected registration before 2026-12-01, and the
    // other eleven packages accepted one; the point stays this package's answer.
    unexpectedRegistrations: 'refused',
    // This package's fake left `HOME` and the working folder in the throwaway
    // folder, where `guardrail` put `HOME` back.
    processState: 'home-and-directory-left-changed',
    host: {
      recordsProviderAs: 'name-or-string-form',
      thinkingLevel: 'off',
    },
  },);

  console.log(message,);
}

//endregion Verification

await main();
