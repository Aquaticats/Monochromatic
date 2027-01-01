/**
 A question to Git that fails: the message says why, and an error output longer
 than a pipe holds does not hold Git still.

 On 2026-12-25 a run was refused with "could not be read by git status" and no
 reason; the reason was a limit of its own.

 @module
 */

import { delimiter, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  commitSourceOf,
  gitQueryOf,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  type Sandbox,
  writeExecutable,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';

//region Fixtures

/**
 Characters of standard error, more than a pipe holds (65,536 bytes on Linux).
 */
const MORE_THAN_A_PIPE_HOLDS = 200_000;

/**
 Exit status Git gives for a fatal error.
 */
const FATAL_STATUS = 128;

/**
 Last words of the stand-in.
 */
const LAST_WORDS = 'fatal: the stand-in cannot read this worktree';

/**
 Milliseconds a stand-in that never answers is given.
 */
const SHORT_LIMIT_MS = 500;

/**
 Puts a stand-in `git` first on PATH for a `using` scope.

 @param sandbox - sandbox holding the stand-in

 @param body - what the stand-in does

 @returns disposable restoring PATH
 */
async function standInGit({
  body,
  sandbox,
}: {
  readonly body: string;
  readonly sandbox: Sandbox;
},): Promise<Disposable> {
  await writeExecutable({
    body,
    name: 'git',
    sandbox,
  },);
  /**
   PATH before this scope.
   */
  const prior = process.env.PATH ?? '';
  process.env.PATH = `${sandbox.bin}${delimiter}${prior}`;
  return {
    [Symbol.dispose](): void {
      process.env.PATH = prior;
    },
  };
}

/**
 A stand-in that writes a long standard error and fails.
 */
const FAILS_AT_LENGTH = `process.stderr.write('x'.repeat(${String(MORE_THAN_A_PIPE_HOLDS,)}) + '\\n${LAST_WORDS}\\n');
process.exitCode = ${String(FATAL_STATUS,)};`;

//endregion Fixtures

await describe({
  name: gitQueryOf.name,
  concurrency: 1,
  children: [
    it({
      name: 'reads a standard error longer than a pipe holds and answers with it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        using _git = await standInGit({
          body: FAILS_AT_LENGTH,
          sandbox,
        },);
        const answer = await gitQueryOf({
          args: ['status',],
          root: sandbox.bin,
        },);
        expect(answer.status,).toBe(FATAL_STATUS,);
        expect(answer.endedAfterMs,).toBe(undefined,);
        expect(answer.stderr.trim().endsWith(LAST_WORDS,),).toBe(true,);
      },
    },),
    it({
      name: 'says which limit ended a query that never answers',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        using _git = await standInGit({
          body: 'setInterval(() => {}, 1_000);',
          sandbox,
        },);
        const answer = await gitQueryOf({
          args: ['status',],
          longestMs: SHORT_LIMIT_MS,
          root: sandbox.bin,
        },);
        expect(answer.endedAfterMs,).toBe(SHORT_LIMIT_MS,);
      },
    },),
    it({
      name: 'gives a worktree that cannot be read its reason, in Git\'s own last words',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        using _git = await standInGit({
          body: FAILS_AT_LENGTH,
          sandbox,
        },);
        /**
         Words of the refusal, empty when there was none.
         */
        const refusal = { words: '', };
        try {
          await commitSourceOf({ root: sandbox.bin, },);
        }
        catch (error: unknown) {
          refusal.words = String(error,);
        }
        expect(refusal.words
          .includes(`Git exited ${String(FATAL_STATUS,)}`,),).toBe(true,);
        expect(refusal.words
          .includes(LAST_WORDS,),).toBe(true,);
      },
    },),
  ],
},);
