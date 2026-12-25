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
 Pulls a file out of a Beam machine through compressed `base64` chunks in
 `beam vm exec`.

 @param guestPath - source path on the machine

 @param name - VM name without the mvm- prefix

 @returns file contents

 @throws Error when the guest command fails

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
        /**
         What one chunk's compressed base64 command answered.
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
            `dd if="$1" bs=${String(PULL_CHUNK_BYTES,)} skip="$2" count=1 2>/dev/null | gzip -c | base64`,
            'sh',
            guestPath,
            String(block,),
          ],
          deadlineMs: EXEC_TIMEOUT_MS,
        },);
        /**
         The chunk command's result.
         */
        const result = execResultOf({
          answer,
          command: `dd if="${guestPath}" bs=${String(PULL_CHUNK_BYTES,)} skip="${String(block,)}" count=1 2>/dev/null | gzip -c | base64`,
        },);
        if (result.exitCode !== 0) {
          throw new Error(
            `pulling ${guestPath} from ${name} block ${String(block,)} exited ${String(result.exitCode,)}: ${
              maskBeamText(result.stderr
                .trim(),)
            }`,
          );
        }
        return await gunzipBuffer(Buffer.from(
          result.stdout,
          'base64',
        ),);
      },
    ),
  );
  return Buffer.concat(chunks,);
}
