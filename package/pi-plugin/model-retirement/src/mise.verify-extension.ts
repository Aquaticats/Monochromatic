/**
 Verifies the built model-retirement extension registers and filters as designed.

 Runs against `dist/final/node/index.mjs`, the artifact pi loads, so a build that drops the
 handler, the wrapper path, or the configuration path fails here rather than in a live
 session.

 The extension interface the built factory registers against is the shared fake host,
 typed whole against the installed Pi, so a member Pi adds is a compile error in that
 package instead of drift hidden behind a cast here. What only this package asserts, the
 handler it registers and the catalog reads it drives, stays here and runs after the host
 has recorded the registration.

 @module
 */

import type {
  ProviderConfig,
  ProviderModelConfig,
  SessionStartEvent,
} from '@earendil-works/pi-coding-agent';
import type {
  Api,
  Model,
  Provider,
} from '@earendil-works/pi-ai';
import {
  verifyBuiltExtension,
  type FakeExtensionHost,
  type RecordedCall,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';
import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

//region Constants

/**
 URL of the built file pi consumes, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 Provider the fixture catalog uses.
 */
const FIXTURE_PROVIDER = 'hyper';

/**
 Id the rule must retire in the fixture catalog.
 */
const RETIRED_MODEL_ID = 'glm-5.2';

/**
 Id the rule must keep in the fixture catalog.
 */
const KEPT_MODEL_ID = 'glm-5.3';

/**
 Image model the fixture catalog carries, which must survive a configuration plan.
 */
const IMAGE_MODEL_ID = 'flux';

/**
 Classifier model the fixture catalog carries, which must survive a configuration plan.
 */
const CLASSIFIER_MODEL_ID = 'judge';

/**
 Registrations the built extension must make, in the names a verification compares.

 The factory registers its one `session_start` handler and nothing else; anything more
 fails the verification, which is what this package's own fake refused before.
 */
const EXPECTED_REGISTRATIONS = ['event:session_start',] as const;

//endregion Constants

//region Types

/**
 The session-start handler as this file calls it.

 Pi types the handler against its own extension context; this file drives it with the
 fixture registry it builds, which carries only the reads the retirement pass makes.
 */
type DrivenSessionStartHandler = (
  event: SessionStartEvent,
  context: unknown,
) => Promise<void>;

//endregion Types

//region Fixtures

/**
 Build one chat model fixture for the fake registry.

 @param id - model id

 @returns chat model shaped like a registry read
 */
function chatModel(id: string,): Model<Api> {
  return {
    id,
    name: id,
    api: 'openai-completions',
    provider: FIXTURE_PROVIDER,
    baseUrl: 'https://example.invalid',
    input: ['text'],
    cost: {
      input: 1,
      output: 2,
      cacheRead: 0,
      cacheWrite: 0,
    },
    reasoning: true,
    contextWindow: 128_000,
    maxTokens: 4_096,
  };
}

/**
 Chat models the fixture registry reports, one retired and one kept.

 @returns chat models in registry order
 */
function fixtureChatModels(): Model<Api>[] {
  return [
    chatModel(RETIRED_MODEL_ID,),
    chatModel(KEPT_MODEL_ID,),
  ];
}

/**
 Image model the fixture registry reports, which must survive a configuration plan.

 @returns image model fixture
 */
function fixtureImageModel(): unknown {
  return {
    id: IMAGE_MODEL_ID,
    name: IMAGE_MODEL_ID,
    api: 'openrouter-images',
    provider: FIXTURE_PROVIDER,
    baseUrl: 'https://example.invalid',
    input: [
      'text',
      'image'
    ],
    cost: {
      input: 1,
      output: 2,
      cacheRead: 0,
      cacheWrite: 0,
    },
    type: 'image',
    output: ['image'],
  };
}

/**
 Classifier model the fixture registry reports, which must survive a configuration plan.

 @returns classifier model fixture
 */
function fixtureClassifierModel(): unknown {
  return {
    id: CLASSIFIER_MODEL_ID,
    name: CLASSIFIER_MODEL_ID,
    api: 'typesafe-system-one',
    provider: FIXTURE_PROVIDER,
    baseUrl: 'https://example.invalid',
    input: ['text'],
    cost: {
      input: 1,
      output: 2,
      cacheRead: 0,
      cacheWrite: 0,
    },
    type: 'classifier',
    contextWindow: 8_000,
  };
}

/**
 Read the non-chat models the fixture registry reports for one type.

 @param type - model type the registry was asked for

 @returns image models for `image`, classifier models for anything else
 */
function fixtureModelsOfType(type: string,): readonly unknown[] {
  if (type === 'image')
    return [fixtureImageModel(),];
  return [fixtureClassifierModel(),];
}

/**
 Refresh stub standing in for pi's asynchronous `models.json` reload.

 @returns resolved refresh result
 */
function fixtureRefresh(): Promise<unknown> {
  return Promise.resolve({
    aborted: false,
    errors: new Map(),
  },);
}

/**
 Stand-in stream member the wrapper must preserve by reference.

 @returns marker string, never called by this verifier
 */
function fixtureStream(): string {
  return 'stream';
}

/**
 Build the composed provider the fixture registry returns.

 @returns provider object with a stream member the wrapper must preserve
 */
function fixtureComposedProvider(): unknown {
  return {
    id: FIXTURE_PROVIDER,
    name: FIXTURE_PROVIDER,
    auth: { name: 'fixture-auth', },
    stream: fixtureStream,
    getModels: fixtureChatModels,
  };
}

/**
 Build the session-start context the handler receives.

 @param composed - whether the registry should return a composed provider

 @param config - whether the registry should return an incumbent configuration

 @returns context carrying a fixture registry and no live model
 */
function fixtureContext(
  {
    composed,
    config,
  }: {
    readonly composed: boolean;
    readonly config: boolean;
  },
): unknown {
  return {
    modelRegistry: {
      getAll: fixtureChatModels,
      getModelsOfType: fixtureModelsOfType,
      refresh: fixtureRefresh,
      getRegisteredProviderConfig: function getRegisteredProviderConfig(): unknown {
        return config ? { api: 'openai-completions', } : undefined;
      },
      getProvider: function getProvider(): unknown {
        return composed ? fixtureComposedProvider() : undefined;
      },
    },
    model: undefined,
  };
}

//endregion Fixtures

//region Reading what the host recorded

/**
 Detect an object whose members can be read by name.

 @param value - argument the extension passed

 @returns whether the value is a record

 @example
 ```typescript
 isRecord({ models: [] }); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Detect the provider object a wrapper registration carries.

 Pi replaces a provider's native registration with the object an extension passes, so the
 object stands in for every member the registry reads from it.

 @param value - first argument the extension passed to `registerProvider`

 @returns whether the value is a provider object this package registers

 @example
 ```typescript
 isProvider(fixtureComposedProvider()); // true
 ```
 */
function isProvider(value: unknown,): value is Provider {
  if (!isRecord(value,))
    return false;
  return ((typeof value.id) === 'string')
    && ((typeof value.getModels) === 'function')
    && ((typeof value.stream) === 'function');
}

/**
 Detect the configuration a named registration carries.

 Pi merges a configuration over a provider's previous registration, and a configuration
 this package registers always carries the model list it replaces.

 @param value - second argument the extension passed to `registerProvider`

 @returns whether the value is a provider configuration carrying models

 @example
 ```typescript
 isProviderConfig({ models: [] }); // true
 ```
 */
function isProviderConfig(value: unknown,): value is ForeignBorrowed<ProviderConfig> {
  if (!isRecord(value,))
    return false;
  return Array.isArray(value.models,);
}

/**
 Read one model's id.

 @param model - model the registry reported

 @returns model id
 */
function modelId(model: ForeignBorrowed<Model<Api>>,): string {
  return model.id;
}

/**
 Read the ids one configuration registration carries.

 @param config - recorded provider configuration

 @returns model ids in registration order
 */
function registeredIds(config: ForeignBorrowed<ProviderConfig>,): string[] {
  return (config.models ?? []).map(function toId(
    model: ForeignBorrowed<ProviderModelConfig>,
  ) {
    return model.id;
  },);
}

//endregion Reading what the host recorded

//region Driving the handler

/**
 Drive the extension's `session_start` handler once and answer what it registered.

 The handler is read the way this package's own fake read the one it captured: it kept a
 single handler for an event, and the check beside it refused a second registration.

 @param host - the fake host the built extension registered against

 @param context - session-start context the handler receives

 @returns provider registrations this one session made

 @throws when the extension registered no `session_start` handler, or more than one
 */
async function driveSessionStart(
  {
    host,
    context,
  }: {
    readonly host: FakeExtensionHost;
    readonly context: unknown;
  },
): Promise<readonly RecordedCall[]> {
  /**
   Provider registrations the host already held, so only this session's are read back.
   */
  const alreadyRegistered = host.calls('registerProvider',)
    .length;
  /**
   The extension's session-start handler, as the shared host recorded it.
   */
  const sessionStart = host.handlerFor<DrivenSessionStartHandler>({
    event: 'session_start',
    lookup: 'exactly-one',
  },);
  await sessionStart(
    {
      type: 'session_start',
      reason: 'startup',
    },
    context,
  );
  return host.calls('registerProvider',)
    .slice(alreadyRegistered,);
}

/**
 Read the provider object a wrapper-path session registered.

 @param calls - provider registrations this one session made

 @returns the provider object the extension registered

 @throws when the session registered anything but one provider object
 */
function wrappedProviderOrThrow(calls: readonly RecordedCall[],): Provider {
  if (calls.length
    !== 1)
    throw new Error(`wrapper path must register one provider, saw ${String(calls.length,)}`,);
  /**
   The one provider registration this session made.
   */
  const [call,] = calls;
  /**
   Arguments the extension passed to `registerProvider`.
   */
  const [
    providerOrName,
    config,
  ] = nonNullishOrThrow(call,)
    .arguments;
  if (config !== undefined)
    throw new Error('wrapper path registered a configuration instead of a provider object',);
  if (!isProvider(providerOrName,))
    throw new Error('wrapper path registered a configuration instead of a provider object',);
  return providerOrName;
}

/**
 Read the configuration a configuration-path session registered.

 @param calls - provider registrations this one session made

 @returns the provider configuration the extension registered

 @throws when the session registered anything but one provider configuration
 */
function registeredConfigOrThrow(calls: readonly RecordedCall[],): ForeignBorrowed<ProviderConfig> {
  if (calls.length
    !== 1)
    throw new Error(`configuration path must register one provider, saw ${String(calls.length,)}`,);
  /**
   The one provider registration this session made.
   */
  const [call,] = calls;
  /**
   Configuration the extension passed as the second argument, the first being the
   provider name this file's assertions never read.
   */
  const [, config,] = nonNullishOrThrow(call,)
    .arguments;
  if (!isProviderConfig(config,))
    throw new Error('configuration path registered a provider object instead of a configuration',);
  return config;
}

/**
 Drive the wrapper path where pi exposes only a composed provider, and assert what it kept.

 @param host - the fake host the built extension registered against

 @returns model ids the wrapped provider lists

 @throws when the path registers anything but one provider object, still lists the retired
 model, loses the kept one, or drops the original id and stream member
 */
async function wrappedPathIds(host: FakeExtensionHost,): Promise<readonly string[]> {
  /**
   Provider registrations the wrapper-path session made.
   */
  const calls = await driveSessionStart({
    host,
    context: fixtureContext({
      composed: true,
      config: false,
    },),
  },);
  /**
   Provider object the wrapper path registered.
   */
  const provider = wrappedProviderOrThrow(calls,);
  /**
   Ids the wrapped provider lists.
   */
  const wrappedIds = provider.getModels()
    .map(modelId,);
  if (wrappedIds.includes(RETIRED_MODEL_ID,))
    throw new Error(`wrapped provider still lists retired ${RETIRED_MODEL_ID}`,);
  if (!wrappedIds.includes(KEPT_MODEL_ID,))
    throw new Error(`wrapped provider lost ${KEPT_MODEL_ID}`,);
  if ((provider.id !== FIXTURE_PROVIDER) || ((typeof provider.stream) !== 'function'))
    throw new Error('wrapped provider did not preserve the original id and stream member',);
  return wrappedIds;
}

/**
 Drive the configuration path where pi exposes an incumbent configuration, and assert what
 it kept.

 @param host - the fake host the built extension registered against

 @returns model ids the registered configuration carries

 @throws when the path registers anything but one configuration, carries no model, still
 carries the retired model, or loses the kept, image, or classifier model
 */
async function configurationPathIds(host: FakeExtensionHost,): Promise<readonly string[]> {
  /**
   Provider registrations the configuration-path session made.
   */
  const calls = await driveSessionStart({
    host,
    context: fixtureContext({
      composed: true,
      config: true,
    },),
  },);
  /**
   Ids the configuration carries.
   */
  const ids = registeredIds(registeredConfigOrThrow(calls,),);
  if (ids.length === 0)
    throw new Error('a registration must never carry an empty model list',);
  if (ids.includes(RETIRED_MODEL_ID,))
    throw new Error(`registration still carries retired ${RETIRED_MODEL_ID}`,);
  for (const required of [
    KEPT_MODEL_ID,
    IMAGE_MODEL_ID,
    CLASSIFIER_MODEL_ID,
  ]) {
    if (!ids.includes(required,))
      throw new Error(`registration lost ${required}; image and classifier models must pass through`,);
  }
  return ids;
}

//endregion Driving the handler

//region Verification

/**
 Verify the built artifact end to end against the shared fake host.

 @returns verification result text

 @throws when the registration contract breaks or either registry path filters a provider
 incorrectly

 @example
 ```typescript
 console.log(await verifyExtension());
 ```
 */
async function verifyExtension(): Promise<string> {
  /**
   What each registry path kept, filled by the further checks below and named in the
   answer line.
   */
  const kept: string[] = [];
  /**
   What the verification proved about the registration contract.
   */
  const { message, } = await verifyBuiltExtension({
    subject: 'model-retirement extension',
    builtExtensionUrl: BUILT_EXTENSION_URL,
    expectedRegistrations: EXPECTED_REGISTRATIONS,
    // This package's own fake refused every event but `session_start` and every
    // provider registration before a session started, so a registration it never
    // listed fails here too.
    unexpectedRegistrations: 'refused',
    // The fake this file carried set no `HOME` and changed no working folder.
    processState: 'unchanged',
    host: {
      // No assertion of this file reads the registration name a provider renders:
      // the checks below read the arguments `host.calls('registerProvider')` kept.
      recordsProviderAs: 'name-or-provider-id',
      // The fake this file carried had no `getThinkingLevel` member, and this
      // extension never reads one while it registers.
      thinkingLevel: 'off',
    },
    afterRegistration: async function drivesTheRegistryCases({ host, },) {
      kept.push(
        `wrapper path kept ${(await wrappedPathIds(host,)).join(', ',)}`,
        `configuration path kept ${(await configurationPathIds(host,)).join(', ',)}`,
      );
    },
  },);

  return `${message}; ${kept.join('; ',)}`;
}

console.log(await verifyExtension(),);

//endregion Verification
