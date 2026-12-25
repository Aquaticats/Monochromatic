/**
 A file brought back with `mvm --backend beam pull` has the length the machine
 named: a piece that comes back short is read once more, a second short one ends
 the pull with both lengths and writes nothing here, and a file that grew while it
 was read arrives as long as it was at the start.

 On 2026-12-25 a file of 37 megabytes came back as its first ten mebibytes, and the
 pull reported success: `dd` had failed inside its pipeline, whose status is that of
 its last program.

 @module
 */

import { existsSync, } from 'node:fs';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import { PULL_CHUNK_BYTES, } from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  standInMachine,
} from './fixture.beam-world.ts';

//region Fixtures

/**
 Path of the pulled file in the machine.
 */
const GUEST_PATH = '/root/three-pieces.bin';

/**
 Bytes of the last piece, which is shorter than a full one.
 */
const LAST_PIECE_BYTES = 1_024;

/**
 Index of the piece the cases let come back short: neither the first nor the last.
 */
const SHORT_PIECE = 1;

/**
 A file of two full pieces and a short last one, each filled with a byte of its own.
 */
const PAYLOAD: Buffer = Buffer.concat([
  Buffer.alloc(PULL_CHUNK_BYTES, 0x41,),
  Buffer.alloc(PULL_CHUNK_BYTES, 0x42,),
  Buffer.alloc(LAST_PIECE_BYTES, 0x43,),
],);

/**
 Pushes the file into a machine of the stand-in and pulls it back.

 @param sandbox - sandbox of the case

 @param scenario - what the stand-in does to the pull

 @returns the pull's result, the path it writes to, and the stand-in's folder

 @example
 ```ts
 const { pulled, } = await pushAndPull({ sandbox, scenario: {} });
 ```
 */
async function pushAndPull({
  sandbox,
  scenario,
}: {
  readonly sandbox: Sandbox;
  readonly scenario: NonNullable<Parameters<typeof prepareBeamWorld>[0]['scenario']>;
},) {
  /**
   State directory with one machine.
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
    scenario,
  },);
  /**
   Host path the bytes are read from.
   */
  const hostPath = join(
    sandbox.home,
    'three-pieces-in.bin',
  );
  /**
   Host path the pull writes to.
   */
  const outPath = join(
    sandbox.home,
    'three-pieces-out.bin',
  );
  await writeFile(
    hostPath,
    PAYLOAD,
  );
  /**
   The push's result.
   */
  const pushed = await runCli({
    args: [
      'push',
      'dev',
      hostPath,
      GUEST_PATH,
    ],
    backendWords: ['--backend', 'beam',],
    env: beamEnv({ state, },),
    sandbox,
  },);
  expect(pushed.exitCode,).toBe(0,);
  return {
    outPath,
    pulled: await runCli({
      args: [
        'pull',
        'dev',
        GUEST_PATH,
        outPath,
      ],
      backendWords: ['--backend', 'beam',],
      env: beamEnv({ state, },),
      sandbox,
    },),
    state,
  };
}

/**
 How often the pull asked for one piece.

 @param piece - index of the piece

 @param state - the stand-in's folder

 @returns number of calls that named the file and this piece
 */
async function readsOfPiece({
  piece,
  state,
}: {
  readonly piece: number;
  readonly state: string;
},): Promise<number> {
  return (await beamCalls({ state, },))
    .filter(function asksForThePiece(call,) {
      return (call.at(-2,) === GUEST_PATH) && (call.at(-1,) === String(piece,));
    },)
    .length;
}

//endregion Fixtures

await describe({
  name: 'a file pulled from a Beam machine',
  children: [
    it({
      name: 'arrives whole when one of its pieces came back empty once',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const {
          outPath,
          pulled,
          state,
        } = await pushAndPull({
          sandbox,
          scenario: {
            pieceThatComesEmpty: {
              piece: SHORT_PIECE,
              times: 1,
            },
          },
        },);
        expect(pulled.exitCode,).toBe(0,);
        expect((await readFile(outPath,)).equals(PAYLOAD,),).toBe(true,);
        expect(await readsOfPiece({
          piece: SHORT_PIECE,
          state,
        },),).toBe(2,);
        expect(await readsOfPiece({
          piece: 0,
          state,
        },),).toBe(1,);
      },
    },),
    it({
      name: 'is not written at all when a piece comes back empty twice, and the refusal names both lengths',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const {
          outPath,
          pulled,
        } = await pushAndPull({
          sandbox,
          scenario: {
            pieceThatComesEmpty: {
              piece: SHORT_PIECE,
              times: 2,
            },
          },
        },);
        expect(pulled.exitCode,).not.toBe(0,);
        expect(pulled.stderr,).toContain(`the piece that begins at byte ${String(SHORT_PIECE * PULL_CHUNK_BYTES,)} came back with 0 of its ${String(PULL_CHUNK_BYTES,)} bytes`,);
        expect(pulled.stderr,).toContain('Input/output error',);
        expect(existsSync(outPath,),).toBe(false,);
      },
    },),
    it({
      name: 'arrives as long as it was at the start when it grew while it was read',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Length the machine named before the file grew.
         */
        const lengthAtTheStart = PAYLOAD.length - (LAST_PIECE_BYTES / 2);
        const {
          outPath,
          pulled,
        } = await pushAndPull({
          sandbox,
          scenario: { sizeReadBeforeTheFileGrew: lengthAtTheStart, },
        },);
        expect(pulled.exitCode,).toBe(0,);
        expect(
          (await readFile(outPath,)).equals(PAYLOAD.subarray(
            0,
            lengthAtTheStart,
          ),),
        ).toBe(true,);
      },
    },),
  ],
},);
