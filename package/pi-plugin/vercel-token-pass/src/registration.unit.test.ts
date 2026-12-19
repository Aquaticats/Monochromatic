/**
 Registration tests for the Vercel Token Pass pi extension entry.

 Every case runs against the repository's shared fake Pi host
 (`@monochromatic-dev/pi-shared-extension-verification`), which types the host
 whole against the installed Pi and records every call and registration.

 @module
 */

import {
  createFakeExtensionHost,
  type FakeExtensionHostOptions,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  VERCEL_AI_GATEWAY_MODELS,
} from '@earendil-works/pi-ai/providers/vercel-ai-gateway.models';
import vercelTokenPassProviderExtension, {
  loadVercelTokenPassModels,
  VERCEL_TOKEN_PASS_BASE_URL,
  VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS,
  VERCEL_TOKEN_PASS_PROVIDER_ID,
  VERCEL_TOKEN_PASS_PROVIDER_NAME,
  type VercelTokenPassProvider,
} from '../dist/final/node/index.mjs';
import type {
  Logger,
} from '@monochromatic-dev/logger-core/ts';

//region Fixtures

/**
 What the shared fake host is told about points no shared behaviour decides.

 The shared default is `'off'`; this extension reads no thinking level while it
 registers.
 */
const HOST_OPTIONS = {
  thinkingLevel: 'off',
} as const satisfies FakeExtensionHostOptions;

/**
 Discards one log message.
 */
function discardLogMessage(): void {}

/**
 Silent logger the extension's own load uses in registration tests.

 @returns a logger discarding every message
 */
function fixtureLogger(): Logger {
  return {
    debug: discardLogMessage,
    error: discardLogMessage,
    fatal: discardLogMessage,
    flush: function flush(): Promise<void> {
      return Promise.resolve();
    },
    info: discardLogMessage,
    trace: discardLogMessage,
    warn: discardLogMessage,
  };
}

/**
 Narrow one recorded `registerProvider` argument to the provider object.

 @param value - recorded argument

 @returns whether the value carries the provider surface these cases read
 */
function isProviderObject(value: unknown,): value is VercelTokenPassProvider {
  return ((typeof value) === 'object') && (value !== null)
    && ('id' in value) && ('name' in value)
    && ('baseUrl' in value) && ('auth' in value)
    && ('getModels' in value);
}

/**
 Provider the extension registered through the shared host.

 @param host - fake host the extension ran against

 @returns the one registered provider object

 @throws when the host recorded no provider object
 */
function registeredProvider(
  host: ReturnType<typeof createFakeExtensionHost>,
): VercelTokenPassProvider {
  /**
   Registration calls the extension made.
   */
  const calls = host.calls('registerProvider',);
  expect(calls,)
    .toHaveLength(1);
  /**
   First argument of the single call.
   */
  const [provider,] = calls[0]?.arguments
    ?? [];
  if (!isProviderObject(provider,))
    throw new Error('registerProvider was given no provider object',);
  return provider;
}

//endregion Fixtures

//region Registration

await describe({
  name: '',
  children: [
    describe({
      name: 'extension registration',
      children: [
        it({
          name: 'registers only the vercel-token-pass provider, with no event handlers',
          fn: async () => {
            /**
             Shared fake Pi host for this case.
             */
            const host = createFakeExtensionHost(HOST_OPTIONS,);
            vercelTokenPassProviderExtension(host.api,);
            expect(host.registrations(),)
              .toEqual([`provider:${VERCEL_TOKEN_PASS_PROVIDER_ID}`,],);
            expect(host.calls(),)
              .toHaveLength(1);
            expect(host.calls()[0]?.member,)
              .toBe('registerProvider');
          },
        },),
        it({
          name: 'carries the identity, base URL, auth object and featured catalog',
          fn: async () => {
            /**
             Shared fake Pi host for this case.
             */
            const host = createFakeExtensionHost(HOST_OPTIONS,);
            vercelTokenPassProviderExtension(host.api,);
            /**
             Provider object the extension registered.
             */
            const provider = registeredProvider(host,);
            expect(provider.id,)
              .toBe(VERCEL_TOKEN_PASS_PROVIDER_ID);
            expect(provider.name,)
              .toBe(VERCEL_TOKEN_PASS_PROVIDER_NAME);
            expect(provider.baseUrl,)
              .toBe(VERCEL_TOKEN_PASS_BASE_URL);
            expect(provider.auth.apiKey,)
              .toBeDefined();
            if (provider.auth.apiKey?.login === undefined)
              throw new Error('the provider carries no api-key login method',);
            /**
             Credential the provider's login flow would hand pi.
             */
            const credential = await provider.auth.apiKey.login({
              signal: new AbortController().signal,
              prompt: function prompt(): Promise<string> {
                return Promise.resolve('login-key',);
              },
              notify: function notify(): void {},
            },);
            expect(credential,)
              .toEqual({
                type: 'api_key',
                key: 'login-key',
              },);
            /**
             Expected rows loaded straight from the installed catalog.
             */
            const expectedModels = loadVercelTokenPassModels({
              logger: fixtureLogger(),
            },);
            /**
             Featured ids the installed built-in catalog carries.
             */
            const presentIds = VERCEL_TOKEN_PASS_FEATURED_MODEL_IDS
              .filter(function present(id,) {
                return Object.hasOwn(VERCEL_AI_GATEWAY_MODELS, id,);
              },);
            expect(provider.getModels()
              .map(function toId(model,) {
                return model.id;
              },),)
              .toEqual([...presentIds,],);
            expect(provider.getAllModels?.(),)
              .toEqual(expectedModels,);
            for (const model of provider.getModels()) {
              expect(model.provider,)
                .toBe(VERCEL_TOKEN_PASS_PROVIDER_ID);
            }
          },
        },),
        it({
          name: 'resolves its own stored key under the provider id',
          fn: async () => {
            /**
             Shared fake Pi host for this case.
             */
            const host = createFakeExtensionHost(HOST_OPTIONS,);
            vercelTokenPassProviderExtension(host.api,);
            /**
             Provider object the extension registered.
             */
            const provider = registeredProvider(host,);
            if (provider.auth.apiKey === undefined)
              throw new Error('the provider carries no api-key auth',);
            /**
             Auth resolution for a key stored under this provider id.
             */
            const resolved = await provider.auth.apiKey.resolve({
              ctx: {
                env: function env(): Promise<undefined> {
                  return Promise.resolve(undefined,);
                },
                fileExists: function fileExists(): Promise<boolean> {
                  return Promise.resolve(false,);
                },
              },
              credential: {
                type: 'api_key',
                key: 'stored-key',
              },
              signal: new AbortController().signal,
            },);
            expect(resolved?.auth.apiKey,)
              .toBe('stored-key',);
          },
        },),
        it({
          name: 'registers the featured catalog even when no credential resolves',
          fn: async () => {
            /**
             Shared fake Pi host for this case.
             */
            const host = createFakeExtensionHost(HOST_OPTIONS,);
            vercelTokenPassProviderExtension(host.api,);
            /**
             Provider object the extension registered.
             */
            const provider = registeredProvider(host,);
            if (provider.auth.apiKey === undefined)
              throw new Error('the provider carries no api-key auth',);
            /**
             Auth resolution with no stored and no environment key.
             */
            const resolved = await provider.auth.apiKey.resolve({
              ctx: {
                env: function env(): Promise<undefined> {
                  return Promise.resolve(undefined,);
                },
                fileExists: function fileExists(): Promise<boolean> {
                  return Promise.resolve(false,);
                },
              },
              signal: new AbortController().signal,
            },);
            expect(resolved,)
              .toBe(undefined,);
            expect(provider.getModels()
              .length,)
              .toBeGreaterThan(0);
          },
        },),
      ],
    },),
  ],
},);

//endregion Registration
