/**
 Pushing one host file into a Beam machine through `beam vm exec`.

 A small file streams raw bytes into one `cat` command. A larger file is split
 into compressed ranges sent in parallel `beam vm exec` calls, decompressed into
 guest range files, and joined into the destination.

 @module
 */

import { createReadStream, } from 'node:fs';
import { stat, } from 'node:fs/promises';
import { once, } from 'node:events';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ReadonlyDeep, } from 'type-fest';

import { VM_PREFIX, } from '../../config.ts';
import type { ExecResult, } from '../../exec.ts';
import {
  EXEC_TIMEOUT_MS,
  execResultOf,
} from './beam-exec-answer.ts';
import {
  gzipStreamOf,
  PUSH_COMPRESSION_MIN_BYTES,
  PUSH_GZIP_COMMAND,
  PUSH_JOIN_COMMAND,
  PUSH_RAW_COMMAND,
  PUSH_REMOVE_RANGES_COMMAND,
  pushRangesOf,
  type PushRange,
} from './beam-push-ranges.ts';
import { validateBeamName, } from './config.ts';
import {
  maskBeamText,
  runBeam,
} from './runner.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Throws when one guest command exited nonzero, quoting its masked stderr.

 @param result - guest command result

 @param what - description of the failed step

 @throws Error when the guest command exited nonzero
 */
function assertGuestCommandSucceeded({
  result,
  what,
}: {
  readonly result: ReadonlyDeep<ExecResult>;
  readonly what: string;
},): void {
  if (result.exitCode !== 0) {
    throw new Error(
      `${what} exited ${String(result.exitCode,)}: ${
        maskBeamText(result.stderr
          .trim(),)
      }`,
    );
  }
}

/**
 Pushes one host range as a compressed stream into its guest range file.

 @param hostPath - host file the range comes from

 @param range - host bytes to send and the guest range path to write them to

 @param fullName - Beam machine name including mvm's prefix

 @param name - VM name without mvm's prefix, for the error message

 @param destination - overall destination path, for the error message

 @throws Error when the range command fails
 */
async function pushRange({
  destination,
  fullName,
  hostPath,
  name,
  range,
}: {
  readonly destination: string;
  readonly fullName: string;
  readonly hostPath: string;
  readonly name: string;
  readonly range: PushRange;
},): Promise<void> {
  /**
   Compressed bytes of this range, destroyed however the call ends.
   */
  const stream = gzipStreamOf({
    end: range.end,
    hostPath,
    start: range.start,
  },);
  /**
   Closes the compressed stream when the call ends.
   */
  using _closing = {
    [Symbol.dispose](): void {
      if (!stream.destroyed)
        stream.destroy();
    },
  };
  /**
   What this range's guest command answered.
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
      PUSH_GZIP_COMMAND,
      'sh',
      range.guestPath,
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
    stdinStream: stream,
  },);
  assertGuestCommandSucceeded({
    result: execResultOf({
      answer,
      command: `sh -c ${PUSH_GZIP_COMMAND} sh ${range.guestPath}`,
    },),
    what: `pushing ${hostPath} into ${name} at ${destination} range ${range.guestPath}`,
  },);
}

/**
 Removes guest range files left by a failed push, logging rather than hiding the
 original failure when removal itself fails.

 @param fullName - Beam machine name including mvm's prefix

 @param name - VM name without mvm's prefix, for the log line

 @param ranges - ranges to remove
 */
async function removeRangesQuietly({
  fullName,
  name,
  ranges,
}: {
  readonly fullName: string;
  readonly name: string;
  readonly ranges: readonly PushRange[];
},): Promise<void> {
  /**
   Logger scoped to this cleanup.
   */
  const rl = tagged({
    tag: removeRangesQuietly.name,
    l,
  },);
  try {
    /**
     What the removal command answered.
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
        PUSH_REMOVE_RANGES_COMMAND,
        'mvm-push-ranges',
        ...ranges.map(function rangePath(range: PushRange,): string {
          return range.guestPath;
        },),
      ],
      deadlineMs: EXEC_TIMEOUT_MS,
    },);
    /**
     The removal command's result.
     */
    const result = execResultOf({
      answer,
      command: `sh -c ${PUSH_REMOVE_RANGES_COMMAND}`,
    },);
    if (result.exitCode !== 0) {
      rl.warn(
        `removing the temporary ranges of a failed push to ${name} exited ${String(result.exitCode,)}: ${
          maskBeamText(result.stderr
            .trim(),)
        }`,
      );
    }
  }
  catch (error: unknown) {
    rl.warn(`removing the temporary ranges of a failed push to ${name} failed: ${caughtValueText(error,)}`,);
  }
}

/**
 Pushes a host file into a Beam machine through `beam vm exec`.

 @param guestPath - destination path on the machine

 @param hostPath - local source path

 @param name - VM name without the mvm- prefix

 @returns the guest path the file was written to

 @throws Error when the guest command fails

 @example
 ```ts
 await beamPush({ guestPath: '/root/a', hostPath: '/tmp/a', name: 'dev-01' });
 ```
 */
export async function beamPush({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  validateBeamName(name,);
  /**
   Logger scoped to this push.
   */
  const rl = tagged({
    tag: beamPush.name,
    l,
  },);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Host file's size in bytes, which decides whether the file is compressed and
   split into ranges.
   */
  const { size, } = await stat(hostPath,);
  if (size < PUSH_COMPRESSION_MIN_BYTES) {
    /**
     The host file's bytes, streamed so a snapshot larger than a JavaScript
     string never has to be encoded into one.
     */
    const stream = createReadStream(hostPath,);
    /**
     Closes the read stream however the command ends.
     */
    using _closingStream = {
      [Symbol.dispose](): void {
        stream.destroy();
      },
    };
    await once(
      stream,
      'open',
    );
    /**
     What the write command answered.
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
        PUSH_RAW_COMMAND,
        'sh',
        guestPath,
      ],
      deadlineMs: EXEC_TIMEOUT_MS,
      stdinStream: stream,
    },);
    assertGuestCommandSucceeded({
      result: execResultOf({
        answer,
        command: `sh -c ${PUSH_RAW_COMMAND} sh ${guestPath}`,
      },),
      what: `pushing ${hostPath} into ${name} at ${guestPath}`,
    },);
    return guestPath;
  }
  /**
   Ranges the file is sent in, in host file order.
   */
  const ranges = pushRangesOf({
    guestPath,
    size,
  },);
  if (ranges.length === 1) {
    /**
     Single range sent straight to the destination.
     */
    const [onlyRange,] = ranges;
    if (onlyRange === undefined)
      throw new Error('a compressed push built no range',);
    await pushRange({
      destination: guestPath,
      fullName,
      hostPath,
      name,
      range: {
        ...onlyRange,
        guestPath,
      },
    },);
    return guestPath;
  }
  rl.debug(`pushing ${String(size,)} bytes in ${String(ranges.length,)} compressed ranges`,);
  /**
   Every range call's settled result, so one failure does not abandon uploads
   still running.
   */
  const settled = await Promise.allSettled(ranges.map(async function sendRange(
    range: PushRange,
  ): Promise<void> {
    await pushRange({
      destination: guestPath,
      fullName,
      hostPath,
      name,
      range,
    },);
  },),);
  for (const result of settled) {
    if (result.status === 'rejected') {
      // oxlint-disable-next-line no-await-in-loop -- the first failed range ends the wait after cleanup
      await removeRangesQuietly({
        fullName,
        name,
        ranges,
      },);
      throw result.reason;
    }
  }
  try {
    /**
     What the join command answered.
     */
    const joinAnswer = await runBeam({
      args: [
        'vm',
        'exec',
        '--cwd',
        '/root',
        fullName,
        '--',
        'sh',
        '-c',
        PUSH_JOIN_COMMAND,
        'mvm-push-join',
        guestPath,
        ...ranges.map(function rangePath(range: PushRange,): string {
          return range.guestPath;
        },),
      ],
      deadlineMs: EXEC_TIMEOUT_MS,
    },);
    assertGuestCommandSucceeded({
      result: execResultOf({
        answer: joinAnswer,
        command: `sh -c ${PUSH_JOIN_COMMAND} mvm-push-join ${guestPath}`,
      },),
      what: `joining the pushed ranges for ${hostPath} in ${name} at ${guestPath}`,
    },);
  }
  catch (error: unknown) {
    await removeRangesQuietly({
      fullName,
      name,
      ranges,
    },);
    throw error;
  }
  return guestPath;
}
