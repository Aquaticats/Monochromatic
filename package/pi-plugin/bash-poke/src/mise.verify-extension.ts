/**
 Verifies the built bash-poke extension registers the poke renderer and the two
 event handlers Pi expects.

 The extension interface the factory is called with is the shared fake host of
 `@monochromatic-dev/pi-shared-extension-verification`, typed whole against the
 installed Pi, so a member Pi adds is a compile error in that package instead of
 drift in a fake here. That host records what the built factory registered, and
 the list below is every registration it makes, so a name nobody reviewed and a
 second handler on a listed event are both refused.

 The factory reads its settings through `homedir()`, which answers `HOME`
 (`src/config.ts`), so the verification runs under a throwaway `HOME` the runner
 puts back: a person's `~/.pi/agent/extensions/pi-bash-poke.json` is never read.
 It resolves the shell from `PATH` and registers; a `user_bash` handler sends the
 poke, which this verification registers and never drives.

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
 Custom type the poke message renderer is registered under, as
 `src/constants.ts` gives it.
 */
const POKE_CUSTOM_TYPE = 'bash-poke';

/**
 Registrations the built extension must make, in the names a verification compares:
 the poke renderer and the two events the factory registers.
 */
const EXPECTED_REGISTRATIONS = [
  `renderer:${POKE_CUSTOM_TYPE}`,
  'event:session_start',
  'event:user_bash',
] as const;

//endregion Constants

//region Verification

/**
 What the verification proved, naming every registration the built extension made.

 @throws when the built module is not an extension, an expected registration is
 missing, or the extension registers one the list does not name

 @example
 ```sh
 pants --no-pantsd export-codegen //package/pi-plugin/bash-poke:verify.extension
 ```
 */
const { message, } = await verifyBuiltExtension({
  subject: 'bash-poke extension',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  expectedRegistrations: EXPECTED_REGISTRATIONS,
  // The list names every registration the built extension makes, so a name
  // nobody reviewed and a second handler on a listed event are both refused.
  unexpectedRegistrations: 'refused',
  // `src/config.ts` reads `HOME` to find a person's settings file, so the
  // verification runs under a throwaway one this runner puts back.
  processState: 'home-restored',
  host: {
    // `src/register.ts` never calls `getThinkingLevel`, so the shared default
    // states the level and no other value would change what this task verifies.
    thinkingLevel: 'off',
  },
},);

console.log(message,);

//endregion Verification
