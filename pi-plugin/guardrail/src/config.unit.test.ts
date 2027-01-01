/**
 Tests for pi guardrail config loading and normalization.
 
 @module
 */

import { inspect, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  configPathForHome,
  FILE_NOT_FOUND_CODE,
  loadGuardrailConfig,
  normalizeConfigFile,
  parseConfigJson,
} from '../dist/final/node/index.mjs';

/**
 Config path used by normalization tests.
 */
const CONFIG_PATH = '/fixture/homedir/.pi/agent/extensions/pi-guardrail.json';

/**
 Dummy invalid JSON input absent from fixture paths, shared with the search-fetch privacy test.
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
 Capture the value an action throws for assertions.

 @param action - action expected to throw

 @returns the thrown value

 @throws when the action returns normally
 */
function caughtErrorOf(action: () => void,): unknown {
  try {
    action();
  }
  catch (error: unknown) {
    return error;
  }
  throw new Error('expected the action to throw',);
}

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
 Builds a config reader that returns fixed content.
 
 @param content - JSON text to return
 
 @returns config reader function
 
 @example
 ```typescript
 const reader = fixedReader('{"a":"b"}');
 ```
 */
function fixedReader(content: string,): (path: string) => Promise<string> {
  return async function readConfig(_path: string,): Promise<string> {
    return content;
  };
}

/**
 Config reader that behaves like a missing file.
 
 @param _path - ignored requested path
 
 @throws missing-file error
 */
async function missingReader(_path: string,): Promise<string> {
  /**
   Missing-file error carrying ENOENT code.
   */
  const error = new Error('missing',) as Error & { code: string; };
  error.code = FILE_NOT_FOUND_CODE;
  throw error;
}

await describe({
  name: 'guardrail config',
  children: [
    it({
      name: 'resolves global config path under pi extension config dir',
      fn: async function testConfigPath() {
        expect(configPathForHome({ home: '/fixture/homedir', },),)
          .toBe('/fixture/homedir/.pi/agent/extensions/pi-guardrail.json',);
      },
    },),
    it({
      name: 'uses defaults when config file is absent',
      fn: async function testAbsentConfigDefaults() {
        const config = await loadGuardrailConfig({
          home: '/fixture/homedir',
          readConfigFile: missingReader,
        },);
        expect(config.source.loaded,).toBe(false,);
        expect(config.blockBunTest,).toBe(true,);
        expect(config.pathRules.map(function pattern(rule,) {
          return rule.pattern;
        },),)
          .toEqual(['pnpm-lock.yaml',],);
      },
    },),
    it({
      name: 'loads direct map config and appends it after defaults',
      fn: async function testDirectMapConfig() {
        const config = await loadGuardrailConfig({
          home: '/fixture/homedir',
          readConfigFile: fixedReader(JSON.stringify({
            'package-lock.json': 'use npm install',
          },),),
        },);
        expect(config.source.loaded,).toBe(true,);
        expect(config.pathRules.map(function pattern(rule,) {
          return rule.pattern;
        },),)
          .toEqual([
            'pnpm-lock.yaml',
            'package-lock.json',
          ],);
      },
    },),
    it({
      name: 'loads advanced config with pathRules and blockBunTest override',
      fn: async function testAdvancedConfig() {
        const config = await loadGuardrailConfig({
          home: '/fixture/homedir',
          readConfigFile: fixedReader(JSON.stringify({
            blockBunTest: false,
            pathRules: {
              'Cargo.lock': 'run cargo update intentionally',
            },
          },),),
        },);
        expect(config.blockBunTest,).toBe(false,);
        expect(config.pathRules.at(-1,),).toEqual({
          pattern: 'Cargo.lock',
          message: 'run cargo update intentionally',
        },);
      },
    },),
    it({
      name: 'reports invalid JSON path without exposing parser input in message, cause, or inspect',
      fn: async function testInvalidJsonPrivacy() {
        /**
         Native parser error proving the sentinel reaches an unsanitized diagnostic.
         */
        const nativeError = nativeJsonParseError(PARSER_INPUT_SENTINEL,);
        expect(nativeError.message,).toContain(PARSER_INPUT_SENTINEL,);
        expect(inspect(nativeError, { depth: 5, },),).toContain(PARSER_INPUT_SENTINEL,);

        /**
         Caught parse failure from the built config parser.
         */
        const caught = caughtErrorOf(function parseInvalidConfig() {
          parseConfigJson({
            content: PARSER_INPUT_SENTINEL,
            configPath: CONFIG_PATH,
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
        expect(error.message,).toContain('pi-guardrail.json',);
        expect(error.message,).toContain(CONFIG_PATH,);
        expect(error.message,).toContain('parsing failed',);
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
      name: 'rejects invalid JSON and invalid config shape',
      fn: async function testInvalidConfig() {
        expect(function parseBadJson() {
          parseConfigJson({ content: '{', configPath: CONFIG_PATH, },);
        },).toThrow('parsing failed',);
        expect(function normalizeArray() {
          normalizeConfigFile({ value: [], configPath: CONFIG_PATH, },);
        },).toThrow('must contain a JSON object',);
        expect(function normalizeBadValue() {
          normalizeConfigFile({ value: { 'pnpm-lock.yaml': 1, }, configPath: CONFIG_PATH, },);
        },).toThrow('must be a string message',);
      },
    },),
    it({
      name: 'rejects unknown advanced keys and invalid advanced values',
      fn: async function testInvalidAdvancedConfig() {
        expect(function normalizeUnknownAdvancedKey() {
          normalizeConfigFile({
            value: {
              blockBunTest: true,
              other: true,
            },
            configPath: CONFIG_PATH,
          },);
        },).toThrow('unknown advanced config keys',);
        expect(function normalizeBadBlockBunTest() {
          normalizeConfigFile({ value: { blockBunTest: 'yes', }, configPath: CONFIG_PATH, },);
        },).toThrow('blockBunTest must be boolean',);
        expect(function normalizeBadPathRules() {
          normalizeConfigFile({ value: { pathRules: [], }, configPath: CONFIG_PATH, },);
        },).toThrow('pathRules must be an object',);
      },
    },),
  ],
},);
