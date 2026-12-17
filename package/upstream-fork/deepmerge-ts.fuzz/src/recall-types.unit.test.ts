/**
 Tests for `recall-types` argument validation: corpus mode refuses missing or
 non-numeric seed and size, and check mode refuses an empty version list
 instead of writing an empty corpus or type-checking nothing.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { join, } from 'node:path';

import {
  caught,
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { parseCorpusArguments, } from './recall-types.ts';
import { RecallTypesError, } from './recall-tsc.ts';

//region Fixtures

/**
 `recall-types` entry point under test.
 */
const SCRIPT = join(import.meta.dirname, 'recall-types.ts',);

/**
 Package root the script runs in.
 */
const PACKAGE_ROOT = join(import.meta.dirname, '..',);

/**
 Seed of the valid corpus argument case.
 */
const CORPUS_SEED = 20_260_930;

/**
 Size of the valid corpus argument case.
 */
const CORPUS_SIZE = 1_500;

/**
 Corpus argument lists and the argument name each refusal must mention.
 */
const REFUSED_CORPUS_ARGUMENTS: readonly {
  readonly args: readonly string[];
  readonly argument: string;
}[] = [
  { args: [], argument: 'seed', },
  { args: ['abc', String(CORPUS_SIZE,),], argument: 'seed', },
  { args: [String(CORPUS_SEED,),], argument: 'size', },
  { args: [String(CORPUS_SEED,), 'abc',], argument: 'size', },
  { args: [String(CORPUS_SEED,), '0',], argument: 'size', },
  { args: [String(CORPUS_SEED,), '1.5',], argument: 'size', },
];

/**
 Result of one CLI probe.
 */
type ProbeResult = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Runs the recall-types script in a child Node process.

 @param args - Command-line words after the script path.

 @returns Exit status and both streams.

 @example
 ```ts
 const run = runScript(['corpus', '1', '2']);
 ```
 */
function runScript(args: readonly string[],): ProbeResult {
  /**
   Child process running the script with the requested words.
   */
  const result = spawnSync(
    process.execPath,
    [SCRIPT, ...args,],
    {
      cwd: PACKAGE_ROOT,
      encoding: 'utf8',
    },
  );
  return {
    status: result.status ?? (-1),
    stderr: result.stderr,
    stdout: result.stdout,
  };
}

//endregion Fixtures

await describe({
  name: 'recall-types argument validation',
  children: [
    it({
      name: 'parseCorpusArguments returns the seed and size for valid arguments',
      fn: async () => {
        expect(parseCorpusArguments([
          String(CORPUS_SEED,),
          String(CORPUS_SIZE,),
        ],),).toEqual({
          seed: CORPUS_SEED,
          size: CORPUS_SIZE,
        },);
      },
    },),
    it({
      name: 'parseCorpusArguments refuses missing, non-numeric, and zero values naming the argument',
      fn: async () => {
        for (const testCase of REFUSED_CORPUS_ARGUMENTS) {
          /**
           Error raised by the refused argument pair.
           */
          const refused = caught(() => parseCorpusArguments(testCase.args,),);
          expect(refused,).toBeInstanceOf(RecallTypesError,);
          expect((refused as Error).message,).toContain(testCase.argument,);
        }
      },
    },),
    it({
      name: 'corpus mode exits nonzero for missing, non-numeric, and zero seed or size',
      fn: async () => {
        for (const testCase of REFUSED_CORPUS_ARGUMENTS) {
          /**
           CLI probe of the refused corpus mode.
           */
          const result = runScript(['corpus', ...testCase.args,],);
          expect(result.status,).not.toBe(0,);
          expect(result.stderr,).toContain(testCase.argument,);
        }
      },
    },),
    it({
      name: 'check mode exits nonzero for an empty version list',
      fn: async () => {
        /**
         CLI probe of check mode without versions.
         */
        const result = runScript(['check',],);
        expect(result.status,).not.toBe(0,);
        expect(result.stderr,).toContain('version',);
      },
    },),
  ],
},);
