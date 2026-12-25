/**
 A Podman command's failed answer is quoted by its beginning and end, never
 whole, and a Podman command stopped at its deadline says so.

 The stand-ins here write their own output and rest on no claim about Podman's
 real words.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  QUOTED_END_CHARACTERS,
  runPodman,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  writeExecutable,
} from '../../fixture.cli-harness.ts';
import {
  boundLongEnough,
  it,
} from '../../fixture.test-limits.ts';

//region Fixtures

/**
 Long filler that no message may quote whole.
 */
const LONG_FILLER = 'a'.repeat(QUOTED_END_CHARACTERS * 10,);

/**
 Sets one environment variable for the duration of a `using` scope, restoring it
 after.

 @param name - variable to set

 @param value - value to set

 @returns disposable restoring the variable
 */
function withEnv({
  name,
  value,
}: {
  readonly name: string;
  readonly value: string;
},): Disposable {
  /**
   Value the variable held before this scope.
   */
  const prior = process.env[name];
  process.env[name] = value;
  return {
    [Symbol.dispose]() {
      if (prior === undefined)
        Reflect.deleteProperty(process.env, name,);
      else
        process.env[name] = prior;
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'mvm --backend podman list',
      children: [
        it({
          name: 'quotes a long failed answer by its beginning and end, not whole',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Stand-in Podman that fails with a long answer.
             */
            const script = join(
              sandbox.bin,
              'podman',
            );
            await writeExecutable({
              body: `process.stderr.write('START ${LONG_FILLER} FINISH\\n');\nprocess.exitCode = 1;`,
              name: 'podman',
              sandbox,
            },);
            /**
             What the command printed.
             */
            const result = await runCli({
              args: [
                'list',
              ],
              backendWords: [
                '--backend',
                'podman',
              ],
              env: {
                MVM_PODMAN_COMMAND: JSON.stringify([script,],),
              },
              sandbox,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('START',);
            expect(result.stderr,).toContain('FINISH',);
            expect(result.stderr,).toContain('left out',);
            expect(result.stderr.length,).toBeLessThan(QUOTED_END_CHARACTERS * 4,);
          },
        },),
      ],
    },),
    describe({
      name: runPodman.name,
      children: [
        it({
          name: 'says its deadline ended a command that was still writing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Stand-in Podman that writes once and stays alive until killed.
             */
            const script = join(
              sandbox.bin,
              'podman',
            );
            await writeExecutable({
              body: 'process.stdout.write(\'started\\n\');\nsetTimeout(function keepAlive() {}, 60_000);',
              name: 'podman',
              sandbox,
            },);
            using _env = withEnv({
              name: 'MVM_PODMAN_COMMAND',
              value: JSON.stringify([script,],),
            },);
            await boundLongEnough({
              firstBoundMs: 2_000,
              reached: async function reached(deadlineMs,) {
                /**
                 What the command answered.
                 */
                const answer = await runPodman({
                  args: [
                    'ps',
                  ],
                  deadlineMs,
                },);
                // A bound too short for the stand-in to start ends it with nothing written.
                if (answer.stdout === '')
                  return false;
                expect(answer.status,).toBeUndefined();
                expect(answer.signalName,).toBe('SIGKILL',);
                expect(answer.timedOut,).toBe(true,);
                return true;
              },
            },);
          },
        },),
      ],
    },),
  ],
},);
