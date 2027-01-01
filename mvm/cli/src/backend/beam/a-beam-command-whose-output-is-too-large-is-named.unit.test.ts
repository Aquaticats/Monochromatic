/**
 A Beam command whose output is larger than Beam passes on: the refusal names
 the command, says how to get its output and keeps what arrived, its beginning
 and its end. A Beam command stopped at its deadline says so.

 The refusal text is copied from the real answer of `mvm --backend beam exec`
 on 2026-12-25, recorded in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  maskBeamText,
  parseBeamJson,
  QUOTED_END_CHARACTERS,
  runBeam,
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
import {
  beamEnv,
  prepareBeamWorld,
  standInMachine,
} from './fixture.beam-world.ts';

//region Fixtures

/**
 The refusal Beam's client printed when one `beam vm exec --json` answer was
 larger than the 16,777,216-byte gRPC message it accepts, captured on 2026-12-25
 from a real `mvm --backend beam exec` whose command printed 100,000,007 bytes
 of JSON. Recorded in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
 */
const REAL_OUTPUT_TOO_LARGE_REFUSAL =
  'Error: rpc error: code = ResourceExhausted desc = grpc: received message larger than max (100000007 vs. 16777216)\n';

/**
 The same refusal wrapped over two lines, captured on 2026-12-26 from the
 streaming `beam vm exec` client when one answer was 20 MiB. Recorded in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
 */
const REAL_WRAPPED_OUTPUT_TOO_LARGE_REFUSAL =
  '✗ rpc error: code = ResourceExhausted desc = grpc: received message larger than \nmax (20971527 vs. 16777216)\n';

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
      name: maskBeamText.name,
      children: [
        it({
          name: 'cuts a long text to its beginning and end and says how much is left out',
          fn: async () => {
            /**
             Long text with words at both ends.
             */
            const text = `BEGIN ${LONG_FILLER} END`;
            /**
             What the message quotes.
             */
            const masked = maskBeamText(text,);
            expect(masked,).toContain('BEGIN',);
            expect(masked,).toContain('END',);
            expect(masked,).toContain('left out',);
            expect(masked.length,).toBeLessThan(text.length,);
          },
        },),
        it({
          name: 'counts bytes left out rather than characters',
          fn: async () => {
            /**
             Long text of three times the two ends quoted, each character two bytes.
             */
            const text = 'é'.repeat(QUOTED_END_CHARACTERS * 3,);
            /**
             What the message quotes.
             */
            const masked = maskBeamText(text,);
            expect(masked,).toContain(
              `[... ${String(QUOTED_END_CHARACTERS * 2,)} of ${String(QUOTED_END_CHARACTERS * 6,)} bytes left out ...]`,
            );
          },
        },),
      ],
    },),
    describe({
      name: parseBeamJson.name,
      children: [
        it({
          name: 'quotes a long failed answer by its beginning and end, not whole',
          fn: async () => {
            /**
             What reading the long failed answer threw.
             */
            let caught: unknown;
            try {
              parseBeamJson({
                answer: {
                  status: 1,
                  stderr: `START ${LONG_FILLER} FINISH`,
                  stdout: '',
                  timedOut: false,
                },
                what: 'vm list',
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            /**
             Message of the error thrown.
             */
            const {message} = (caught as Error);
            expect(message,).toContain('START',);
            expect(message,).toContain('FINISH',);
            expect(message,).toContain('left out',);
            expect(message.length,).toBeLessThan(QUOTED_END_CHARACTERS * 4,);
          },
        },),
      ],
    },),
    describe({
      name: 'mvm --backend beam exec',
      children: [
        it({
          name: 'names the command and how to get its output when the refusal is wrapped over two lines',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory holding one machine whose answer is the wrapped refusal.
             */
            const state = await prepareBeamWorld({
              machines: {
                'mvm-dev': standInMachine({
                  memoryGiB: 8,
                  name: 'mvm-dev',
                  tier: 'spot',
                  vcpus: 4,
                },),
              },
              sandbox,
              scenario: {
                execRefusal: REAL_WRAPPED_OUTPUT_TOO_LARGE_REFUSAL,
              },
            },);
            /**
             What the command printed.
             */
            const result = await runCli({
              args: [
                'exec',
                'dev',
                'yes A | head -c 100000000',
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('larger than Beam passes on',);
            expect(result.stderr,).toContain('mvm pull',);
            expect(result.stderr,).toContain('--pull',);
          },
        },),
        it({
          name: 'names the command and how to get its output when Beam refuses an answer too large, keeping what arrived',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory holding one machine that answers with the real
             refusal and filler around its end.
             */
            const state = await prepareBeamWorld({
              machines: {
                'mvm-dev': standInMachine({
                  memoryGiB: 8,
                  name: 'mvm-dev',
                  tier: 'spot',
                  vcpus: 4,
                },),
              },
              sandbox,
              scenario: {
                execRefusal: `${REAL_OUTPUT_TOO_LARGE_REFUSAL}${LONG_FILLER}\nLAST WORDS`,
              },
            },);
            /**
             What the command printed.
             */
            const result = await runCli({
              args: [
                'exec',
                'dev',
                'yes A | head -c 100000000',
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('yes A | head -c 100000000',);
            expect(result.stderr,).toContain('larger than Beam passes on',);
            expect(result.stderr,).toContain('mvm pull',);
            expect(result.stderr,).toContain('--pull',);
            expect(result.stderr,).toContain('LAST WORDS',);
            expect(result.stderr,).toContain('left out',);
            expect(result.stderr.length,).toBeLessThan(QUOTED_END_CHARACTERS * 8,);
          },
        },),
      ],
    },),
    describe({
      name: runBeam.name,
      children: [
        it({
          name: 'says its deadline ended a command that was still writing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Stand-in command that writes once and stays alive until killed.
             */
            const script = join(
              sandbox.bin,
              'beam',
            );
            await writeExecutable({
              body: 'process.stdout.write(\'started\\n\');\nsetTimeout(function keepAlive() {}, 60_000);',
              name: 'beam',
              sandbox,
            },);
            using _env = withEnv({
              name: 'MVM_BEAM_COMMAND',
              value: JSON.stringify([script,],),
            },);
            await boundLongEnough({
              firstBoundMs: 2_000,
              reached: async function reached(deadlineMs,) {
                /**
                 What the command answered.
                 */
                const answer = await runBeam({
                  args: [
                    'vm',
                    'list',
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
