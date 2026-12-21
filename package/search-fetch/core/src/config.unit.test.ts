/**
 Unit tests for Pi Search Fetch config loading without the encrypted store.
 
 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  type DisposableTempDir,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { dirname, join, } from 'node:path';
import { inspect, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  configPathForHome,
  legacyConfigPathForHome,
  loadLinkupConfig,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Environment API key fixture.
 */
const ENV_API_KEY = 'env-key-sentinel';

/**
 Blocklist entry fixture.
 */
const BLOCKLIST_ENTRY = 'badwikipedia.invalid';

/**
 Invalid blocklist entry fixture.
 */
const INVALID_BLOCKLIST_ENTRY = 'badwikipedia.invalid:443';

/**
 Deprecated credential value sentinel.
 */
const DEPRECATED_SENTINEL = 'deprecated-credential-sentinel';

/**
 Dummy invalid JSON input absent from fixture paths, shared with the guardrail privacy test.
 */
const PARSER_INPUT_SENTINEL = 'q7z9k2';

/**
 Parse invalid JSON directly and return the native parser error for a positive control.

 @param content - invalid JSON text

 @returns native parser error

 @throws when content parses or the parser throws a non-Error value
 */
function nativeJsonParseError(content: string,): Error {
  try {
    JSON.parse(content,);
  }
  catch (error: unknown) {
    if (Error.isError(error,))
      return error;
    throw error;
  }
  throw new Error('expected invalid JSON for the parser privacy control',);
}

/**
 Capture the value an async action throws for assertions.

 @param action - async action expected to throw

 @returns the thrown value

 @throws when the action resolves normally
 */
async function caughtAsyncErrorOf(action: () => Promise<void>,): Promise<unknown> {
  try {
    await action();
  }
  catch (error: unknown) {
    return error;
  }
  throw new Error('expected the action to throw',);
}

//endregion Fixtures

await describe({
  name: loadLinkupConfig.name,
  children: [
    it({
      name: 'uses empty blocklist and no keys when config and store are absent',
      fn: async () => {
        /**
         Local value for home.
         */
        await using scratchDirectory = await tempHome();
        const home = scratchDirectory.path;

        /**
         Local value for config.
         */
        const config = await loadLinkupConfig({
          home,
          cwd: home,
          env: {},
        },);

        expect(config.deepseekApiKey,).toBeUndefined();
        expect(config.exaApiKey,).toBeUndefined();
        expect(config.linkupApiKey,).toBeUndefined();
        expect(config.blocklist,).toEqual([],);
        expect(config.source.loaded,).toBe(false,);
      },
    },),
    it({
      name: 'lets environment API keys configure every provider',
      fn: async () => {
        /**
         Local value for home.
         */
        await using scratchDirectory = await tempHome();
        const home = scratchDirectory.path;

        /**
         Local value for config.
         */
        const config = await loadLinkupConfig({
          home,
          cwd: home,
          env: {
            DEEPSEEK_API_KEY: ENV_API_KEY,
            EXA_API_KEY: ENV_API_KEY,
            LINKUP_API_KEY: ENV_API_KEY,
          },
        },);

        expect(config.deepseekApiKey,).toBe(ENV_API_KEY,);
        expect(config.exaApiKey,).toBe(ENV_API_KEY,);
        expect(config.linkupApiKey,).toBe(ENV_API_KEY,);
        expect(config.deepseekApiKeyOrigin,).toBe('env',);
        expect(config.exaApiKeyOrigin,).toBe('env',);
        expect(config.linkupApiKeyOrigin,).toBe('env',);
      },
    },),
    it({
      name: 'loads the blocklist from the Pi config',
      fn: async () => {
        /**
         Local value for home.
         */
        await using scratchDirectory = await tempHome();
        const home = scratchDirectory.path;
        await writeConfig({
          home,
          value: { blocklist: [BLOCKLIST_ENTRY,], },
        },);

        /**
         Local value for config.
         */
        const config = await loadLinkupConfig({
          home,
          cwd: home,
          env: {},
        },);

        expect(config.blocklist,).toEqual([BLOCKLIST_ENTRY,],);
        expect(config.source.path,).toBe(configPathForHome({ home, },),);
        expect(config.source.loaded,).toBe(true,);
      },
    },),
    it({
      name: 'rejects a deprecated Exa credential field with the migration command',
      fn: async () => {
        /**
         Local value for home.
         */
        await using scratchDirectory = await tempHome();
        const home = scratchDirectory.path;
        await writeConfig({
          home,
          value: {
            exaApiKey: DEPRECATED_SENTINEL,
            blocklist: [],
          },
        },);

        /**
         Local value for caught.
         */
        let caught: unknown;
        try {
          await loadLinkupConfig({
            home,
            cwd: home,
            env: {},
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(requireError(caught,).name,).toBe('SearchFetchMigrationRequiredError',);
        expect(requireError(caught,).message,).toContain('exaApiKey',);
        expect(requireError(caught,).message,).toContain('pants --no-pantsd export-codegen //package/search-fetch/core:secrets.migrate',);
        expect(requireError(caught,).message,).not.toContain(DEPRECATED_SENTINEL,);
      },
    },),
    it({
      name: 'rejects a deprecated Linkup credential field',
      fn: async () => {
        /**
         Local value for home.
         */
        await using scratchDirectory = await tempHome();
        const home = scratchDirectory.path;
        await writeConfig({
          home,
          value: {
            linkupApiKey: DEPRECATED_SENTINEL,
            blocklist: [],
          },
        },);

        /**
         Local value for caught.
         */
        let caught: unknown;
        try {
          await loadLinkupConfig({
            home,
            cwd: home,
            env: {},
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(requireError(caught,).message,).toContain('linkupApiKey',);
        expect(requireError(caught,).message,).toContain('pants --no-pantsd export-codegen //package/search-fetch/core:secrets.migrate',);
      },
    },),
    it({
      name: 'rejects a legacy pi-linkup config with the migration command',
      fn: async () => {
        /**
         Local value for home.
         */
        await using scratchDirectory = await tempHome();
        const home = scratchDirectory.path;
        await writeLegacyConfig({
          home,
          value: {
            apiKey: DEPRECATED_SENTINEL,
            blocklist: [],
          },
        },);

        /**
         Local value for caught.
         */
        let caught: unknown;
        try {
          await loadLinkupConfig({
            home,
            cwd: home,
            env: {},
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(requireError(caught,).name,).toBe('SearchFetchMigrationRequiredError',);
        expect(requireError(caught,).message,).toContain('pi-linkup.json',);
        expect(requireError(caught,).message,).not.toContain(DEPRECATED_SENTINEL,);
      },
    },),
    it({
      name: 'reports invalid JSON path without exposing parser input in message, cause, or inspect',
      fn: async () => {
        /**
         Native parser error proving the sentinel reaches an unsanitized diagnostic.
         */
        const nativeError = nativeJsonParseError(PARSER_INPUT_SENTINEL,);
        expect(nativeError.message,).toContain(PARSER_INPUT_SENTINEL,);
        expect(inspect(nativeError, { depth: 5, },),).toContain(PARSER_INPUT_SENTINEL,);

        /**
         Local value for home.
         */
        await using scratchDirectory = await tempHome();
        const home = scratchDirectory.path;
        /**
         Local value for configPath.
         */
        const configPath = configPathForHome({ home, },);
        await mkdir(dirname(configPath,), { recursive: true, },);
        await writeFile(configPath, PARSER_INPUT_SENTINEL, 'utf8',);

        /**
         Local value for caught.
         */
        const caught = await caughtAsyncErrorOf(async function loadInvalidConfig() {
          await loadLinkupConfig({
            home,
            cwd: home,
            env: {},
          },);
        },);

        /**
         Sanitized config parse error.
         */
        const error = requireError(caught,);
        /**
         Rendered inspect output of the wrapped error and its cause.
         */
        const rendered = inspect(error, { depth: 5, },);
        expect(error.message,).toContain('pi-search-fetch.json',);
        expect(error.message,).toContain('parsing',);
        expect(error.message,).toContain(configPath,);
        expect(error.message,).not.toContain(PARSER_INPUT_SENTINEL,);
        expect(error.message,).not.toContain('Unexpected token',);
        expect(error.cause,).toEqual({ name: 'SyntaxError', },);
        expect(error.cause,).not.toBeInstanceOf(SyntaxError,);
        expect(rendered,).not.toContain(PARSER_INPUT_SENTINEL,);
        expect(rendered,).not.toContain('Unexpected token',);
        expect(inspect(error.cause, { depth: 5, },),).not.toContain(PARSER_INPUT_SENTINEL,);
      },
    },),
    it({
      name: 'reports an invalid blocklist entry',
      fn: async () => {
        /**
         Local value for home.
         */
        await using scratchDirectory = await tempHome();
        const home = scratchDirectory.path;
        await writeConfig({
          home,
          value: { blocklist: [INVALID_BLOCKLIST_ENTRY,], },
        },);

        /**
         Local value for caught.
         */
        let caught: unknown;
        try {
          await loadLinkupConfig({
            home,
            cwd: home,
            env: {},
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(requireError(caught,).message,).toContain('pi-search-fetch.json',);
        expect(requireError(caught,).message,).toContain('blocklist normalization',);
      },
    },),
  ],
},);

//region Helpers

/**
 Require a caught value to be an Error for assertions.

 @param value - caught value

 @returns the caught Error

 @throws when the caught value is not an Error
 */
function requireError(value: unknown,): Error {
  if (!Error.isError(value,))
    throw new Error(`expected an Error, received ${String(value,)}`,);
  return value;
}

/**
 Create an isolated home directory, removed when the caller's scope ends.
 
 @returns the home directory, which owns its own removal
 */
async function tempHome(): Promise<DisposableTempDir> {
  return mkdtempDisposable(join(
    scratchRoot(),
    'pi-search-fetch-config-test-',
  ),);
}

/**
 Write Pi config under a temp home.
 
 @param home - temp home directory
 
 @param value - JSON-serializable config value
 */
async function writeConfig(
  {
    home,
    value,
  }: {
    readonly home: string;
    readonly value: unknown;
  },
): Promise<void> {
  /**
   Local value for configPath.
   */
  const configPath = configPathForHome({ home, },);
  await mkdir(dirname(configPath,), { recursive: true, },);
  await writeFile(configPath, JSON.stringify(value,), 'utf8',);
}

/**
 Write legacy Pi Linkup config under a temp home.
 
 @param home - temp home directory
 
 @param value - JSON-serializable config value
 */
async function writeLegacyConfig(
  {
    home,
    value,
  }: {
    readonly home: string;
    readonly value: unknown;
  },
): Promise<void> {
  /**
   Local value for configPath.
   */
  const configPath = legacyConfigPathForHome({ home, },);
  await mkdir(dirname(configPath,), { recursive: true, },);
  await writeFile(configPath, JSON.stringify(value,), 'utf8',);
}

//endregion Helpers
