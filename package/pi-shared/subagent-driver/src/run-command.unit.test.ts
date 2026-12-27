/**
 The one seam that asks the machine questions: a command that will not answer is ended at its bound rather than waited for.

 @module
 */

import {
  chmod,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { runCommandWithChildProcess, } from '../dist/final/node/index.mjs';

/**
 Milliseconds a stand-in question is given, which is far less than the sleep it is asked to run.
 */
const SHORT_BOUND_MILLISECONDS = 100;

/**
 Seconds the command asked to sleep, so a question with no bound would still be sleeping when the test ends.
 */
const LONG_SLEEP_SECONDS = 30;

/**
 Milliseconds a stand-in that first sets up its answer to the request is given, so a busy computer has set it up by then.
 */
const BOUND_AFTER_THE_SETUP_MILLISECONDS = 3_000;

/**
 Milliseconds the grace lasts in a test of a command that does not answer the request.
 */
const SHORT_GRACE_MILLISECONDS = 500;

/**
 Shell words that wait without an end, in steps short enough that a trap runs soon.
 */
const WAIT_WITHOUT_AN_END = 'while :; do sleep 0.05; done';

/**
 Rights of a program its owner may run.
 */
const RUNNABLE_BY_ITS_OWNER = 0o700;

/**
 Runs a stand-in `git` and answers with what `GIT_OPTIONAL_LOCKS` held in it.

 @param words - the words after `git`

 @returns the variable's text, empty when it was not set
 */
async function optionalLocksSeenBy(words: readonly string[],): Promise<string> {
  await using folder = await usingTempDirectory({ prefix: 'run-command-git-', },);
  /**
   The stand-in program.
   */
  const program = join(folder.path, 'git',);
  await writeFile(program, '#!/bin/sh\nprintf "%s" "$GIT_OPTIONAL_LOCKS"\n',);
  await chmod(program, RUNNABLE_BY_ITS_OWNER,);
  /**
   What the stand-in printed.
   */
  const { stdout, } = await runCommandWithChildProcess({
    command: 'git',
    words,
    environment: { PATH: [folder.path, process.env.PATH ?? '',].join(delimiter,), },
  },);
  return stdout;
}

await describe({
  name: runCommandWithChildProcess.name,
  children: [
    it({
      name: 'answers with what a command printed and the status it exited with',
      fn: async () => {
        expect(await runCommandWithChildProcess({
          command: 'sh',
          words: ['-c', 'printf "out"; printf "err" >&2; exit 3',],
        },),).toEqual({
          status: 3,
          stdout: 'out',
          stderr: 'err',
        },);
      },
    },),
    it({
      name: 'asks a command that runs past its bound to end instead of waiting for it',
      fn: async () => {
        /**
         How long the question took, which must be the bound rather than the sleep.
         */
        const startedAt = Date.now();
        /**
         What the ended command left.
         */
        const output = await runCommandWithChildProcess({
          command: 'sleep',
          words: [String(LONG_SLEEP_SECONDS,),],
          timeoutMilliseconds: SHORT_BOUND_MILLISECONDS,
        },);
        expect(Date.now() - startedAt,).toBeLessThan(LONG_SLEEP_SECONDS * 1_000,);
        expect(output.status,).toBe(-1,);
        expect(output.problem,).toBeDefined();
        // The bound is named as what ended it, so a caller never reads a command its own bound killed as one that failed.
        expect(output.killedByItsOwnBound,).toBe(true,);
        expect(output.signal,).toBe('SIGTERM',);
      },
    },),
    it({
      name: 'lets a command past its bound clean up before it ends',
      fn: async () => {
        /**
         What a command left that cleans up when it is asked to end.
         */
        const output = await runCommandWithChildProcess({
          command: 'sh',
          words: ['-c', `trap 'printf cleaned; exit 7' TERM; ${WAIT_WITHOUT_AN_END}`,],
          timeoutMilliseconds: BOUND_AFTER_THE_SETUP_MILLISECONDS,
        },);
        expect(output.stdout,).toBe('cleaned',);
        expect(output.status,).toBe(7,);
        expect(output.killedByItsOwnBound,).toBe(true,);
      },
    },),
    it({
      name: 'never reads a command it asked to end as one that succeeded',
      fn: async () => {
        /**
         What a command left that ends with status 0 when it is asked to.
         */
        const output = await runCommandWithChildProcess({
          command: 'sh',
          words: ['-c', `trap 'exit 0' TERM; ${WAIT_WITHOUT_AN_END}`,],
          timeoutMilliseconds: BOUND_AFTER_THE_SETUP_MILLISECONDS,
        },);
        expect(output.status,).toBe(-1,);
        expect(output.problem,).toContain('was asked to end after',);
        expect(output.killedByItsOwnBound,).toBe(true,);
      },
    },),
    it({
      name: 'kills a command that does not answer the request once its grace is over, and not before',
      fn: async () => {
        /**
         When the command was started.
         */
        const startedAt = Date.now();
        /**
         What a command left that ignores the request.
         */
        const output = await runCommandWithChildProcess({
          command: 'sh',
          words: ['-c', `trap '' TERM; exec sleep ${String(LONG_SLEEP_SECONDS,)}`,],
          timeoutMilliseconds: BOUND_AFTER_THE_SETUP_MILLISECONDS,
          endingGraceMilliseconds: SHORT_GRACE_MILLISECONDS,
        },);
        /**
         How long the command stood.
         */
        const took = Date.now() - startedAt;
        expect(output.signal,).toBe('SIGKILL',);
        expect(output.killedByItsOwnBound,).toBe(true,);
        expect(took,).toBeGreaterThan((BOUND_AFTER_THE_SETUP_MILLISECONDS + SHORT_GRACE_MILLISECONDS) - 1,);
        expect(took,).toBeLessThan(LONG_SLEEP_SECONDS * 1_000,);
      },
    },),
    it({
      name: 'tells git status to take no lock, and leaves a git command that writes as it is',
      fn: async () => {
        expect(await optionalLocksSeenBy(['status', '--porcelain',],),).toBe('0',);
        expect(await optionalLocksSeenBy(['-C', '/', 'status',],),).toBe('0',);
        expect(await optionalLocksSeenBy(['merge', 'a-branch',],),).toBe('',);
      },
    },),
    it({
      name: 'answers a signal from outside as the signal that ended the command, never as its own bound',
      fn: async () => {
        /**
         What a command that is signalled by something else leaves.
         */
        const output = await runCommandWithChildProcess({
          command: 'sh',
          words: ['-c', 'kill -TERM $$',],
        },);
        expect(output.status,).toBe(-1,);
        expect(output.signal,).toBe('SIGTERM',);
        expect(output.killedByItsOwnBound,).toBeUndefined();
      },
    },),
    it({
      name: 'answers that a program that is not there never ran, which a caller reports rather than reads as empty output',
      fn: async () => {
        /**
         What asking for a program that does not exist leaves.
         */
        const output = await runCommandWithChildProcess({
          command: 'a-program-that-is-not-here',
          words: [],
        },);
        expect(output.status,).toBe(-1,);
        expect(output.problem,).toContain('ENOENT',);
      },
    },),
  ],
},);
