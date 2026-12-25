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
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { curlDownloadRetryFlags, } from '@monochromatic-dev/download-retry-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  collect,
  writeScript,
} from './github-actions-step-fixture-process.ts';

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
 isTestFile('download-retry-calls.unit.test.ts'); // true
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
    it({
      name: 'the release archive download passes the shared retry flags to curl',
      fn: async function downloadUsesSharedFlags() {
        await using directory = await usingTempDirectory({ prefix: 'curl-retry-caller-', },);
        /**
         Folder of the stand-in curl program.
         */
        const bin = join(directory.path, 'bin',);
        await mkdir(bin, { recursive: true, },);
        /**
         File the stand-in records its arguments into.
         */
        const record = join(directory.path, 'curl-args.json',);
        await writeScript({
          path: join(bin, 'curl',),
          source: `
const fs = require('node:fs');
const args = process.argv.slice(2);
fs.writeFileSync(${JSON.stringify(record,)}, JSON.stringify(args));
const output = args[args.indexOf('--output') + 1];
fs.writeFileSync(output, ${JSON.stringify('the downloaded bytes\n',)});
`,
        },);
        /**
         Where the download writes.
         */
        const output = join(directory.path, 'out.bin',);
        /**
         A script that runs the real download function against the stand-in curl.
         */
        const runner = join(directory.path, 'run-download.mts',);
        await writeFile(
          runner,
          `import { download, } from ${JSON.stringify(new URL('./repo-tools-setup-release-archive.ts', import.meta.url,).href)};\nawait download({ url: 'https://example.invalid/archive.tgz', output: ${JSON.stringify(output,)} },);\n`,
        );
        const result = await collect({
          command: [process.execPath, runner,],
          env: {
            PATH: `${bin}:/usr/bin:/bin`,
            HOME: directory.path,
          },
          cwd: directory.path,
        },);
        expect(result.stderr,).toBe('',);
        expect(result.status,).toBe(0,);
        /**
         Arguments the stand-in curl recorded.
         */
        const recorded = JSON.parse(await readFile(record, 'utf8',),) as readonly string[];
        expect(recorded,).toEqual([
          '--fail',
          '--silent',
          '--show-error',
          '--location',
          ...curlDownloadRetryFlags(),
          '--output',
          output,
          'https://example.invalid/archive.tgz',
        ],);
      },
    },),
  ],
},);
