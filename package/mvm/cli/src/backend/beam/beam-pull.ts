/**
 Pulling one file out of a Beam machine through compressed `base64` chunks in
 `beam vm exec`.

 Each chunk is gzip-compressed inside the guest before base64, so the JSON
 answer carries fewer bytes while its worst case stays below the CLI's gRPC
 message ceiling.

 @module
 */

import { promisify, } from 'node:util';
import { gunzip, } from 'node:zlib';

import { VM_PREFIX, } from '../../config.ts';
import {
  EXEC_TIMEOUT_MS,
  execResultOf,
} from './beam-exec-answer.ts';
import { validateBeamName, } from './config.ts';
import {
  maskBeamText,
  runBeam,
} from './runner.ts';

/**
 Bytes of a pulled file one `beam vm exec` call reads before base64.

 Ten mebibytes of gzip output becomes at most about fourteen mebibytes of base64,
 below the sixteen-mebibyte gRPC message limit that made a larger file fail with
 ResourceExhausted, while cutting the round trips of a hundred-mebibyte pull.
 */
export const PULL_CHUNK_BYTES: number = 10_485_760;

/**
 Decompresses one gzip buffer without blocking the event loop.

 @param input - gzip bytes to decompress

 @returns decompressed bytes
 */
async function gunzipBuffer(input: Buffer,): Promise<Buffer> {
  return await promisify(gunzip,)(input,);
}

/**
 Guest script that prints one piece of a file, compressed and as text. `fullblock`
 makes `dd` read on until the piece is full or the file ends, and `status=none`
 leaves only its errors on standard error. The pipeline ends with the status of
 `base64`, so a failed `dd` shows only in the length of what came back.
 */
const PIECE_READ_SCRIPT = `dd if="$1" bs=${String(PULL_CHUNK_BYTES,)} skip="$2" count=1 iflag=fullblock status=none | gzip -c | base64`;

/**
 One piece of a guest file as one read brought it back.
 */
type ReadPiece = {
  readonly bytes: Buffer;
  readonly said: string;
};

/**
 Reads one piece of a guest file once.

 @param block - index of the piece, counted from the start of the file

 @param fullName - full machine name Beam knows the machine by

 @param guestPath - source path on the machine

 @param name - VM name without the mvm- prefix

 @returns the bytes that came back, and what the guest said on standard error

 @throws Error when the guest command fails
 */
async function readPieceOnce({
  block,
  fullName,
  guestPath,
  name,
}: {
  readonly block: number;
  readonly fullName: string;
  readonly guestPath: string;
  readonly name: string;
},): Promise<ReadPiece> {
  /**
   What the piece's command answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'exec',
      '--cwd',
      '/root',
      fullName,
      '--',
      'sh',
      '-c',
      PIECE_READ_SCRIPT,
      'sh',
      guestPath,
      String(block,),
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
  },);
  /**
   The piece command's result.
   */
  const result = execResultOf({
    answer,
    command: `${PIECE_READ_SCRIPT} (piece ${String(block,)} of ${guestPath})`,
  },);
  /**
   What the guest wrote on standard error.
   */
  const said = maskBeamText(result.stderr
    .trim(),);
  if (result.exitCode !== 0)
    throw new Error(`pulling ${guestPath} from ${name} block ${String(block,)} exited ${String(result.exitCode,)}: ${said}`);
  return {
    bytes: await gunzipBuffer(Buffer.from(
      result.stdout,
      'base64',
    ),),
    said,
  };
}

/**
 Reads one piece of a guest file and compares its length with the length it must
 have: a piece that came short is read once more, and a second short one ends the
 pull. A piece that came longer is cut, because the file grew after its size was
 read and the pull brings the file as long as it was then.

 @param block - index of the piece, counted from the start of the file

 @param fullName - full machine name Beam knows the machine by

 @param guestPath - source path on the machine

 @param name - VM name without the mvm- prefix

 @param size - length of the guest file, read before its pieces

 @returns the piece, as long as it must be

 @throws Error when the piece came short twice
 */
async function readWholePiece({
  block,
  fullName,
  guestPath,
  name,
  size,
}: {
  readonly block: number;
  readonly fullName: string;
  readonly guestPath: string;
  readonly name: string;
  readonly size: number;
},): Promise<Buffer> {
  /**
   Where the piece begins in the file.
   */
  const start = block * PULL_CHUNK_BYTES;
  /**
   Bytes the piece must hold: a full piece, or what is left at the end.
   */
  const expected = Math.min(
    PULL_CHUNK_BYTES,
    size - start,
  );
  /**
   What names the piece in both reads.
   */
  const piece = {
    block,
    fullName,
    guestPath,
    name,
  };
  /**
   The piece as the first read brought it.
   */
  const first = await readPieceOnce(piece,);
  /**
   The piece after a second read, made only when the first came short.
   */
  const read = (first.bytes
    .length
    < expected)
    ? await readPieceOnce(piece,)
    : first;
  if (read.bytes
    .length
    < expected) {
    throw new Error(
      `pulling ${guestPath} from ${name} stopped, and nothing was written here: the piece that begins at byte ${String(start,)} came back with ${
        String(read.bytes
          .length,)
      } of its ${String(expected,)} bytes, in two reads${(read.said === '') ? '' : ` (the machine said: ${read.said})`}. The file became shorter while it was read, or the machine could not read it`,
    );
  }
  return read.bytes
    .subarray(
    0,
    expected,
    );
}

/**
 Pulls a file out of a Beam machine through compressed `base64` chunks in
 `beam vm exec`. Every piece has the length the size read at the start gives it,
 so the file arrives whole or the pull says that it did not.

 @param guestPath - source path on the machine

 @param name - VM name without the mvm- prefix

 @returns file contents

 @throws Error when the guest command fails or a piece comes back short twice

 @example
 ```ts
 const bytes = await beamPull({ guestPath: '/root/out.txt', name: 'dev-01' });
 ```
 */
export async function beamPull({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): Promise<Buffer> {
  validateBeamName(name,);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   What the size command answered.
   */
  const sizeAnswer = await runBeam({
    args: [
      'vm',
      'exec',
      '--cwd',
      '/root',
      fullName,
      '--',
      'stat',
      '--format=%s',
      '--',
      guestPath,
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
  },);
  /**
   The size command's result.
   */
  const sizeResult = execResultOf({
    answer: sizeAnswer,
    command: `stat --format=%s -- ${guestPath}`,
  },);
  if (sizeResult.exitCode !== 0) {
    throw new Error(
      `pulling ${guestPath} from ${name} exited ${String(sizeResult.exitCode,)}: ${
        maskBeamText(sizeResult.stderr
          .trim(),)
      }`,
    );
  }
  /**
   The size command's own text, trimmed once.
   */
  const sizeText = sizeResult.stdout
    .trim();
  /**
   Length of the guest file in bytes.
   */
  const size = Math.trunc(Number(sizeText,),);
  if ((!Number.isSafeInteger(size,)) || (size < 0))
    throw new Error(`pulling ${guestPath} from ${name} read the size '${sizeText}'`);
  /**
   Every decompressed chunk read so far, in file order.
   */
  const chunks = await Promise.all(
    Array.from(
      { length: Math.ceil(size / PULL_CHUNK_BYTES,), },
      async function pullBlock(
        _unused: unknown,
        block: number,
      ): Promise<Buffer> {
        return await readWholePiece({
          block,
          fullName,
          guestPath,
          name,
          size,
        },);
      },
    ),
  );
  return Buffer.concat(chunks,);
}
