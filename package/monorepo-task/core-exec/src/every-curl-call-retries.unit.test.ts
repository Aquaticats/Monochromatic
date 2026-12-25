/**
 Holds every `curl` call of this package's step programs to the shared retry flags.

 The guard reads the source files of this package and fails when a `file: 'curl'` call's arguments do not spread
 `curlDownloadRetryFlags` or `curlExistenceRetryFlags`, so a new download cannot quietly go back to stopping at the first
 failed connection. Other packages' curl calls are outside this guard.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The source text that starts a curl invocation.
 */
const CURL_CALL = "file: 'curl'";

/**
 The argument spreads that carry the shared retry flags.
 */
const RETRY_FLAG_SPREADS = [
  '...curlDownloadRetryFlags(',
  '...curlExistenceRetryFlags(',
] as const;

/**
 Whether a source file is a test file rather than a program.

 @param name - File name in the package's source folder

 @returns Whether to skip it

 @example
 ```ts
 isTestFile('download-retry.unit.test.ts'); // true
 ```
 */
function isTestFile(name: string,): boolean {
  return name.endsWith('.unit.test.ts',);
}

/**
 Reads the offending call sites of one source file.

 @param name - File name

 @param text - Its whole text

 @returns One message per curl call without a shared retry flag spread

 @example
 ```ts
 const offenders = offendersIn({ name: 'a.ts', text: "file: 'curl',", });
 ```
 */
function offendersIn(
  {
    name,
    text,
  }: {
    readonly name: string;
    readonly text: string;
  },
): readonly string[] {
  if (!text.includes(CURL_CALL,))
    return [];
  /**
   Pieces after each curl call, up to the next call.
   */
  const segments = text.split(CURL_CALL,)
    .slice(1,);
  /**
   Offending call sites, by ordinal among the file's calls.
   */
  const offenders: string[] = [];
  for (const [index, segment,] of segments.entries()) {
    if (!RETRY_FLAG_SPREADS.some(function hasSpread(spread,) {
      return segment.includes(spread,);
    },))
      offenders.push(`${name}: curl call ${String(index + 1,)} has no shared retry flags`,);
  }
  return offenders;
}

await describe({
  name: '',
  children: [
    it({
      name: 'every curl call of the package spreads the shared retry flags',
      fn: async function everyCurlCallRetries() {
        const names = (await readdir(import.meta.dirname,))
          .filter(function isProgram(name,) {
            return name.endsWith('.ts',) && (!isTestFile(name,));
          },);
        /**
         Each source file's name with its offending call sites.
         */
        const found = await Promise.all(names.map(async function readProgram(name,) {
          const text = await readFile(
            join(import.meta.dirname, name,),
            'utf8',
          );
          return offendersIn({ name, text, },);
        },),);
        /**
         Every offending call site in the package's source files.
         */
        const offenders = found.flat();
        expect(offenders,).toEqual([],);
      },
    },),
  ],
},);
