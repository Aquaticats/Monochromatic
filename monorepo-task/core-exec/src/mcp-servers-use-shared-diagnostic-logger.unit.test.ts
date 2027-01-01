/**
 Holds every package that serves MCP frames through `@monochromatic-dev/mcp-stdio` to that package's logger.

 Standard output carries the frames. A module that makes a logger root of its own, with `tagged({ tag })` or a sink,
 gets the default logger, which writes `info` records to standard output.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  tokenizeSource,
  trackedPackageFileSets,
} from '../dist/final/node/testing.mjs';

/**
 The root of this checkout.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The package whose users serve MCP frames.
 */
const MCP_STDIO = '@monochromatic-dev/mcp-stdio';

/**
 Functions of the logger package that make a logger root whatever they are given.
 */
const ROOT_MAKERS: ReadonlySet<string> = new Set([
  'createConsoleSink',
  'createDefaultSinks',
  'createLogger',
  'createStderrSink',
],);

/**
 The lines of one module that make a logger root of their own.

 A `tagged` call is one unless its argument names the base logger `l` before the first closing bracket. A call inside the
 argument ends the look early, so such a line is reported rather than missed.

 @param sourceText - Text of the module

 @returns the line numbers

 @example
 ```ts
 linesMakingALoggerRoot("const l = tagged({ tag: 'a' });"); // [1]
 ```
 */
function linesMakingALoggerRoot(sourceText: string,): readonly number[] {
  /**
   The module without its comments and the contents of its strings.
   */
  const tokens = tokenizeSource({ sourceText, },);
  return tokens.flatMap(function rootMadeAt(token, index,): readonly number[] {
    if ((token.kind !== 'identifier') || (tokens[index + 1]?.text !== '('))
      return [];
    if (ROOT_MAKERS.has(token.text,))
      return [token.line,];
    if (token.text !== 'tagged')
      return [];
    /**
     The words after the opening bracket of the call.
     */
    const words = tokens.slice(index + 2,);
    /**
     Where the first closing bracket stands among them.
     */
    const closing = words.findIndex(function closes(word,) {
      return word.text === ')';
    },);
    /**
     Whether the argument names a base logger.
     */
    const namesBase = words.some(function isBase(word, at,) {
      return (at < closing) && (word.text === 'l') && ['{', ',',].includes(words[at - 1]?.text ?? '',);
    },);
    return namesBase ? [] : [token.line,];
  },);
}

await describe({
  name: 'the loggers of the packages that serve MCP frames',
  children: [
    it({
      name: 'come from the shared logger in every module of every package that depends on it',
      fn: async function noRootOfTheirOwn() {
        /**
         Every package that serves frames, found by its dependency.
         */
        const servers = (await trackedPackageFileSets({ repositoryRoot: REPOSITORY_ROOT, },)).filter(function servesFrames({ manifest, },) {
          return Object.hasOwn(manifest.dependencies, MCP_STDIO,);
        },);
        expect(servers.length,).toBeGreaterThan(0,);
        /**
         Every line that makes a root of its own, by path and line.
         */
        const found = await Promise.all(servers
          .flatMap(function modulesOf({ files, },) {
            return files.filter(function isModule(path,) {
              return path.endsWith('.ts',) && (!path.includes('.test.',));
            },);
          },)
          .map(async function rootsIn(path,) {
            return linesMakingALoggerRoot(await readFile(join(REPOSITORY_ROOT, path,), 'utf8',),)
              .map(function placeOf(line,) {
                return `${path}:${String(line,)}`;
              },);
          },),);
        expect(found.flat(),).toStrictEqual([],);
      },
    },),
    it({
      name: 'are reported when a module makes a root, and not when it adds a tag to a logger or only names one',
      fn: async function tellsRootsApart() {
        /**
         A module with every spelling, one to a line.
         */
        const sourceText = [
          "const root = tagged({ tag: 'search-fetch-mcp', },);",
          "const own = createLogger({ sinks: [createConsoleSink(),], },);",
          'const child = tagged({ tag: run.name, l, },);',
          "const other = tagged({ l: root, tag: 'part', },);",
          "// tagged({ tag: 'in a comment' })",
          "const text = 'createLogger()';",
        ].join('\n',);
        expect(linesMakingALoggerRoot(sourceText,),).toStrictEqual([1, 2, 2,],);
      },
    },),
  ],
},);
