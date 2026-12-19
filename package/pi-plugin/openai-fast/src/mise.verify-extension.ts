/**
 Verifies the built openai-fast extension registers the two companion providers,
 one virtual companion for each model of each source catalog, and one
 session-start handler per source provider, and refuses a registration the list
 does not name.

 Issue 621 asks every Pi plugin's verification to reject an unexpected
 registration, or to record in the plugin's own README why it allows one. This
 package's `verify:extension` task ran `src/host.unit.test.ts`, which drives Pi's
 real SDK and reads the catalog it produced: a command or a tool the extension
 registered reached `getCommands()` and `getAllTools()` and failed a case there,
 but a handler or a provider nobody reviewed reached nothing the case compared.
 The task calls the shared runner now, as seventeen others do
 (`@monochromatic-dev/pi-shared-extension-verification`), so the built factory is
 called against one fake host and every registration it makes is compared with the
 list below, which states `unexpectedRegistrations: 'refused'`.

 The companion count is not typed here. `src/virtual-registration.ts` registers
 one virtual companion for each model of the source catalog it is synchronised
 with, so how many `virtual-model:registered` names arrive is the size of the
 installed Pi's own catalog for that provider, and a number typed here would be
 one a Pi release changes. The count is read at run time from Pi's own reader with
 `modelsPath: null`, which reads no `models.json` and no credential, so the count
 is what the factory sees inside the runner's throwaway `HOME`.

 `src/catalog.ts` and `src/index.ts` reach `models.json` and `auth.json` through
 `HOME` (`getAgentDir()`), so the run under that throwaway `HOME` reads no
 person's configuration or credential, and the runner puts back the `HOME` it
 found.

 @module
 */

import { InMemoryCredentialStore, } from '@earendil-works/pi-ai';
import { ModelRuntime, } from '@earendil-works/pi-coding-agent';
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
 The two source providers `src/index.ts` loads, each beside the companion
 namespace `registerOpenAIFast()` derives from it as `${provider.id}-fast`.

 The order is the registration order: `src/index.ts` registers the Codex family
 first, then the native OpenAI one. The identities are stated here as the
 repository states them, so a renamed provider is a change this verification
 refuses instead of one it follows.
 */
const SOURCE_AND_COMPANION_PROVIDERS = [
  {
    source: 'openai-codex',
    companion: 'openai-codex-fast',
  },
  {
    source: 'openai',
    companion: 'openai-fast',
  },
] as const;

/**
 Registration name the host records for one `registerVirtualModel()` call, which
 `src/virtual-registration.ts` makes once per model of a source catalog.
 */
const VIRTUAL_MODEL_REGISTRATION = 'virtual-model:registered';

/**
 Registration name the host records for the `session_start` handler
 `registerOpenAIFast()` adds once per source provider (`src/index.ts`).
 */
const SESSION_START_REGISTRATION = 'event:session_start';

//endregion Constants

//region The size of each source catalog

/**
 Thrown when Pi's own reader answers no provider for a source family, so the
 verification cannot derive the companion count it compares against.
 */
class CatalogReadError extends Error {
  /**
   @param message - which provider Pi answered nothing for, and what that costs
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'CatalogReadError';
  }
}

/**
 Thrown when the registrations the built extension made are not the ones the
 catalogs this verification read give, in the order the factory makes them.

 The counts alone cannot tell one family's companions from the other's, and this
 extension registers two families from two catalogs in one factory.
 */
class RegistrationOrderError extends Error {
  /**
   @param message - the position, the name the factory registered, and the name
     the catalogs give at that position
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'RegistrationOrderError';
  }
}

/**
 How many chat models the installed Pi's built-in catalog holds for each source
 provider, in the order the factory registers the families.

 `modelsPath: null` keeps Pi from reading a `models.json`, and an in-memory
 credential store keeps it from reading one, so the answer is Pi's own catalog
 and not a person's configuration: the same catalog the factory composes inside
 the throwaway `HOME` this verification runs under.

 @returns one count per source provider, keyed by the source provider's identity

 @throws CatalogReadError when Pi answers no provider for a source family

 @example
 ```ts
 const sizes = await sourceCatalogSizes();
 ```
 */
async function sourceCatalogSizes(): Promise<ReadonlyMap<string, number>> {
  /**
   Pi's own registry reader, with no network, no `models.json` and no credential.
   */
  const runtime = await ModelRuntime.create({
    credentials: new InMemoryCredentialStore(),
    modelsPath: null,
    refreshOnCreate: false,
    allowModelNetwork: false,
  },);

  return new Map(SOURCE_AND_COMPANION_PROVIDERS.map(function sizeOf(entry,) {
    /**
     Provider Pi composed from its built-in catalog, absent when Pi ships none.
     */
    const provider = runtime.getProvider(entry.source,);
    if (provider === undefined) {
      throw new CatalogReadError(
        `Pi answers no ${entry.source} provider, so this verification cannot derive how many ${entry.companion} companions the built extension registers`,
      );
    }
    return [
      entry.source,
      provider.getModels()
        .length,
    ] as const;
  },),);
}

//endregion The size of each source catalog

//region What the built extension must register

/**
 Registrations the built extension must make, in the order it makes them: each
 source family's companion provider, one virtual companion per model of that
 source catalog, and the session-start handler that binds it.

 @param catalogSizes - each source provider's catalog size, keyed by its identity

 @returns one name per registration the factory makes

 @example
 ```ts
 const expected = expectedRegistrations(new Map([['openai-codex', 10], ['openai', 41]]));
 ```
 */
function expectedRegistrations(catalogSizes: ReadonlyMap<string, number>,): readonly string[] {
  return SOURCE_AND_COMPANION_PROVIDERS.flatMap(function family(entry,) {
    /**
     Companion count of this family, as Pi's catalog answers it.
     */
    const companionCount = catalogSizes.get(entry.source,);
    if (companionCount === undefined) {
      throw new CatalogReadError(
        `no catalog size was read for ${entry.source}, so this verification cannot state how many ${entry.companion} companions to expect`,
      );
    }
    return [
      `provider:${entry.companion}`,
      ...Array.from(
        { length: companionCount, },
        function companion() {
          return VIRTUAL_MODEL_REGISTRATION;
        },
      ),
      SESSION_START_REGISTRATION,
    ];
  },);
}

/**
 Refuses a registration list whose order pairs a family's companions with the
 other provider, which the runner's count comparison cannot see.

 @param registrations - what the built extension registered, in the order it made them

 @param expected - what the catalogs this verification read give, in the same order

 @throws RegistrationOrderError when the two lists first differ, naming the
 position and both names

 @example
 ```ts
 refusingADifferentOrder({ registrations, expected });
 ```
 */
function refusingADifferentOrder({
  registrations,
  expected,
}: {
  readonly registrations: readonly string[];
  readonly expected: readonly string[];
},): void {
  for (const [position, registered,] of registrations.entries()) {
    /**
     Name the catalogs this verification read give at this position.
     */
    const derived = expected[position];
    if (derived === undefined)
      break;
    if (registered === derived)
      continue;
    throw new RegistrationOrderError(
      `registration ${String(position,)} of the built extension is ${registered}, where the catalogs this verification read give ${derived}; a family's companions are registered under the other companion provider, or one catalog's companions arrived in another count`,
    );
  }
  if (registrations.length !== expected.length) {
    throw new RegistrationOrderError(
      `the built extension made ${String(registrations.length,)} registrations where the catalogs this verification read give ${String(expected.length,)}`,
    );
  }
}

//endregion What the built extension must register

//region Verification

/**
 Companion counts of the installed Pi's catalogs, read once and compared twice:
 the runner compares counts, and the check below the runner compares order.
 */
const catalogSizes = await sourceCatalogSizes();

/**
 Registrations the built extension must make, in the order it makes them.
 */
const expected = expectedRegistrations(catalogSizes,);

/**
 What the verification proved, naming every registration the built extension made.

 @throws when the built module is not an extension, an expected registration is
 missing, the extension registers one the list does not name, or the registrations
 arrive in an order the catalogs do not give

 @example
 ```sh
 pants --no-pantsd export-codegen //package/pi-plugin/openai-fast:verify.extension
 ```
 */
const {
  message,
  registrations,
} = await verifyBuiltExtension({
  subject: 'openai-fast extension',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  expectedRegistrations: expected,
  // The list names every registration the built extension makes, so a name
  // nobody reviewed and a second handler on a listed event are both refused.
  unexpectedRegistrations: 'refused',
  // `src/catalog.ts` and `src/index.ts` read `models.json` and `auth.json` under
  // `HOME`, so the run gets a throwaway one this runner puts back.
  processState: 'home-restored',
  host: {
    // `src/index.ts` never calls `getThinkingLevel`, so the shared default states
    // the level and no other value would change what this task verifies.
    thinkingLevel: 'off',
  },
},);

refusingADifferentOrder({
  registrations,
  expected,
},);

console.log(message,);

//endregion Verification
