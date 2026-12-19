/**
 Tests for the Vercel Token Pass credential seam:
 the resolution chain order,
 its trimming rules,
 the api-key auth object pi resolves per request,
 and the `/login` prompt that stores a key under this provider id.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type {
  ApiKeyCredential,
  AuthContext,
  Credential,
  OAuthCredential,
  ProviderAuthInteraction,
} from '@earendil-works/pi-ai';
import type {
  Logger,
} from '@monochromatic-dev/logger-core/ts';
import {
  createVercelTokenPassApiKeyAuth,
  isApiKeyCredential,
  resolveVercelTokenPassCredential,
  storedCredentialSources,
  VERCEL_TOKEN_PASS_CREDENTIAL_ENV,
  VERCEL_TOKEN_PASS_CREDENTIAL_GUIDANCE,
  VERCEL_TOKEN_PASS_CREDENTIAL_LABEL,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 One captured log record.
 */
type LogRecord = {
  readonly level: string;
  readonly message: string;
};

/**
 Logger capturing every message, so tests read what the seam reported.

 @returns the logger and the records it captured
 */
function capturingLogger(): {
  readonly logger: Logger;
  readonly records: LogRecord[];
} {
  /**
   Records the logger captured, in order.
   */
  const records: LogRecord[] = [];
  /**
   Capturing implementation of the logger shape.
   */
  function capture(level: string, message: string,): void {
    records.push({
      level,
      message,
    },);
  }
  return {
    logger: {
      debug: function debug(message: string,): void {
        capture('debug', message,);
      },
      error: function error(message: string,): void {
        capture('error', message,);
      },
      fatal: function fatal(message: string,): void {
        capture('fatal', message,);
      },
      flush: function flush(): Promise<void> {
        return Promise.resolve();
      },
      info: function info(message: string,): void {
        capture('info', message,);
      },
      trace: function trace(message: string,): void {
        capture('trace', message,);
      },
      warn: function warn(message: string,): void {
        capture('warn', message,);
      },
    },
    records,
  };
}

/**
 Auth context serving a fixed environment slice.

 @param environment - values the env seam answers with

 @returns the auth context
 */
function fixtureAuthContext(environment: NodeJS.ProcessEnv,): AuthContext {
  return {
    env: function env(name: string,) {
      return Promise.resolve(environment[name]);
    },
    fileExists: function fileExists(): Promise<boolean> {
      return Promise.resolve(false,);
    },
  };
}

/**
 Stored api-key credential fixture.

 @param key - key the credential carries

 @returns the credential record
 */
function apiKeyCredential(key: string,): ApiKeyCredential {
  return {
    type: 'api_key',
    key,
  };
}

//endregion Fixtures

//region Resolution chain

await describe({
  name: resolveVercelTokenPassCredential.name,
  children: [
    it({
      name: 'prefers the pi stored credential over the environment home',
      fn: async () => {
        expect(resolveVercelTokenPassCredential({
          sources: {
            credentialKey: 'stored-key',
            environmentKey: 'environment-key',
          },
        },),)
          .toEqual({
            key: 'stored-key',
            source: 'pi-credential',
          },);
      },
    },),
    it({
      name: 'falls back to the environment home when no stored key landed',
      fn: async () => {
        expect(resolveVercelTokenPassCredential({
          sources: { environmentKey: 'environment-key', },
        },),)
          .toEqual({
            key: 'environment-key',
            source: 'environment',
          },);
      },
    },),
    it({
      name: 'reports absence when no home carries a key',
      fn: async () => {
        expect(resolveVercelTokenPassCredential({ sources: {}, },),)
          .toEqual({ source: 'none', },);
      },
    },),
    it({
      name: 'treats whitespace-only home values as absent and trims real keys',
      fn: async () => {
        expect(resolveVercelTokenPassCredential({
          sources: {
            credentialKey: '   ',
            environmentKey: '  environment-key  ',
          },
        },),)
          .toEqual({
            key: 'environment-key',
            source: 'environment',
          },);
      },
    },),
    it({
      name: 'treats an empty string home value as absent',
      fn: async () => {
        expect(resolveVercelTokenPassCredential({
          sources: {
            credentialKey: '',
            environmentKey: 'environment-key',
          },
        },),)
          .toEqual({
            key: 'environment-key',
            source: 'environment',
          },);
      },
    },),
  ],
},);

//endregion Resolution chain

//region Stored credential narrowing

await describe({
  name: storedCredentialSources.name,
  children: [
    it({
      name: 'fills the sources fragment with the key of an api-key credential',
      fn: async () => {
        expect(storedCredentialSources({
          credential: apiKeyCredential('stored-key',),
        },),)
          .toEqual({ credentialKey: 'stored-key', },);
      },
    },),
    it({
      name: 'carries no key when pi resolved no credential',
      fn: async () => {
        expect(storedCredentialSources({},),)
          .toEqual({},);
      },
    },),
    it({
      name: 'reads nothing from an oauth credential',
      fn: async () => {
        /**
         OAuth record whose index signature would answer `key` with a
         non-string.
         */
        const credential: OAuthCredential = {
          type: 'oauth',
          refresh: 'refresh-token',
          access: 'access-token',
          expires: 0,
        };
        expect(isApiKeyCredential(credential,),).toBe(false);
        expect(storedCredentialSources({ credential, },),)
          .toEqual({},);
      },
    },),
    it({
      name: 'reads nothing from an api-key credential without a key',
      fn: async () => {
        /**
         Stored api-key record with no key field.
         */
        const credential: Credential = { type: 'api_key', };
        expect(storedCredentialSources({ credential, },),)
          .toEqual({},);
      },
    },),
  ],
},);

//endregion Stored credential narrowing

//region Pi auth object

await describe({
  name: createVercelTokenPassApiKeyAuth.name,
  children: [
    it({
      name: 'names the credential for status surfaces',
      fn: async () => {
        const { logger, } = capturingLogger();
        /**
         Auth object under test.
         */
        const auth = createVercelTokenPassApiKeyAuth({ logger, },);
        expect(auth.name,)
          .toBe(VERCEL_TOKEN_PASS_CREDENTIAL_LABEL);
      },
    },),
    it({
      name: 'resolves a stored credential with its label as source',
      fn: async () => {
        const { logger, } = capturingLogger();
        /**
         Auth object under test.
         */
        const auth = createVercelTokenPassApiKeyAuth({ logger, },);
        /**
         Resolution pi receives for a stored key.
         */
        const resolved = await auth.resolve({
          ctx: fixtureAuthContext({ [VERCEL_TOKEN_PASS_CREDENTIAL_ENV]: 'environment-key', },),
          credential: apiKeyCredential('stored-key',),
          signal: new AbortController().signal,
        },);
        expect(resolved,)
          .toEqual({
            auth: { apiKey: 'stored-key', },
            source: VERCEL_TOKEN_PASS_CREDENTIAL_LABEL,
          },);
      },
    },),
    it({
      name: 'resolves the environment key with the environment name as source',
      fn: async () => {
        const { logger, } = capturingLogger();
        /**
         Auth object under test.
         */
        const auth = createVercelTokenPassApiKeyAuth({ logger, },);
        /**
         Resolution pi receives for an environment key.
         */
        const resolved = await auth.resolve({
          ctx: fixtureAuthContext({ [VERCEL_TOKEN_PASS_CREDENTIAL_ENV]: 'environment-key', },),
          signal: new AbortController().signal,
        },);
        expect(resolved,)
          .toEqual({
            auth: { apiKey: 'environment-key', },
            source: VERCEL_TOKEN_PASS_CREDENTIAL_ENV,
          },);
      },
    },),
    it({
      name: 'logs guidance naming every credential home when none resolves',
      fn: async () => {
        const { logger, records, } = capturingLogger();
        /**
         Auth object under test.
         */
        const auth = createVercelTokenPassApiKeyAuth({ logger, },);
        /**
         Resolution pi receives with no stored or environment key.
         */
        const resolved = await auth.resolve({
          ctx: fixtureAuthContext({},),
          signal: new AbortController().signal,
        },);
        expect(resolved,)
          .toBe(undefined,);
        expect(records,)
          .toHaveLength(1);
        expect(records[0]?.level,)
          .toBe('info');
        expect(records[0]?.message,)
          .toContain(VERCEL_TOKEN_PASS_CREDENTIAL_GUIDANCE,);
        expect(VERCEL_TOKEN_PASS_CREDENTIAL_GUIDANCE,)
          .toContain(VERCEL_TOKEN_PASS_CREDENTIAL_ENV,);
        expect(VERCEL_TOKEN_PASS_CREDENTIAL_GUIDANCE,)
          .toContain('vercel-token-pass',);
      },
    },),
    it({
      name: 'login prompts for the secret key and returns the credential pi stores',
      fn: async () => {
        const { logger, } = capturingLogger();
        /**
         Auth object under test.
         */
        const auth = createVercelTokenPassApiKeyAuth({ logger, },);
        /**
         Prompts the login flow was given.
         */
        const prompts: { readonly type: string; readonly message: string; }[] = [];
        if (auth.login === undefined)
          throw new Error('the auth object carries no login method',);
        /**
         Credential pi stores after the prompt.
         */
        const credential = await auth.login({
          signal: new AbortController().signal,
          prompt: function prompt(input,) {
            prompts.push({
              type: input.type,
              message: input.message,
            },);
            return Promise.resolve('login-key',);
          },
          notify: function notify(): void {
            // This flow emits no login events.
          },
        },);
        expect(credential,)
          .toEqual({
            type: 'api_key',
            key: 'login-key',
          },);
        expect(prompts,)
          .toHaveLength(1);
        expect(prompts[0]?.type,)
          .toBe('secret');
        expect(prompts[0]?.message,)
          .toContain('Vercel Token Pass');
      },
    },),
    it({
      name: 'login refuses an already aborted signal before prompting',
      fn: async () => {
        const { logger, } = capturingLogger();
        /**
         Auth object under test.
         */
        const auth = createVercelTokenPassApiKeyAuth({ logger, },);
        if (auth.login === undefined)
          throw new Error('the auth object carries no login method',);
        /**
         Aborted login signal.
         */
        const controller = new AbortController();
        controller.abort();
        /**
         Whether the login flow rejected.
         */
        let rejected = false;
        /**
         Whether the prompt was reached.
         */
        let prompted = false;
        try {
          await auth.login({
            signal: controller.signal,
            prompt: function prompt(): Promise<string> {
              prompted = true;
              return Promise.resolve('login-key',);
            },
            notify: function notify(): void {},
          },);
        } catch (error) {
          rejected = true;
          expect(error,)
            .toBeDefined();
        }
        expect(rejected,)
          .toBe(true);
        expect(prompted,)
          .toBe(false);
      },
    },),
    it({
      name: 'login refuses a signal aborted while the prompt was open',
      fn: async () => {
        const { logger, } = capturingLogger();
        /**
         Auth object under test.
         */
        const auth = createVercelTokenPassApiKeyAuth({ logger, },);
        if (auth.login === undefined)
          throw new Error('the auth object carries no login method',);
        /**
         Signal aborted when the prompt answers.
         */
        const controller = new AbortController();
        /**
         Whether the login flow rejected.
         */
        let rejected = false;
        try {
          await auth.login({
            signal: controller.signal,
            prompt: function prompt(): Promise<string> {
              controller.abort();
              return Promise.resolve('login-key',);
            },
            notify: function notify(): void {},
          },);
        } catch (error) {
          rejected = true;
          expect(error,)
            .toBeDefined();
        }
        expect(rejected,)
          .toBe(true);
      },
    },),
  ],
},);

//endregion Pi auth object
