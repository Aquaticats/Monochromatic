/**
 Guest operations, recording limits and ffmpeg video encoding on the host.
 */

import { execFile, } from 'node:child_process';
import {
  rename,
  writeFile,
} from 'node:fs/promises';
import { promisify, } from 'node:util';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { VM_PREFIX, } from '@monochromatic-dev/mvm-cli/ts/config.ts';
import { create, } from '@monochromatic-dev/mvm-cli/ts/create.ts';
import { destroy, } from '@monochromatic-dev/mvm-cli/ts/destroy.ts';
import {
  type ExecResult,
  exec as runGuest,
} from '@monochromatic-dev/mvm-cli/ts/exec.ts';
import { pushFile as pushGuestFile, } from '@monochromatic-dev/mvm-cli/ts/file-transfer.ts';
import { list, } from '@monochromatic-dev/mvm-cli/ts/list.ts';
import { virsh, } from '@monochromatic-dev/mvm-cli/ts/virsh.ts';
import { isAbortSignalAborted, } from '@monochromatic-dev/terminal-recording-recorder/ts/abort-signal-state.ts';
import {
  RecordingEnvironmentError,
  RecordingInterruptedError,
} from '@monochromatic-dev/terminal-recording-recorder/ts/errors.ts';

/**
 Recording limits and encoder settings.
 */
export const LIMITS = {
  guestName: 'readme-win-rec-1',
  guestPrefix: 'readme-win-rec-',
  image: 'windows-desktop',
  vcpus: 4,
  memoryGiB: 6,
  keyHoldMs: 25,
  typeIntervalMs: 40,
  enterPauseMs: 180,
  settlePauseMs: 1_500,
  pollPauseMs: 250,
  setupTimeoutMs: 60_000,
  triesToOpen: 3,
  openQuestions: 40,
  keyQuestions: 8,
  clicksForTheKeyboard: 2,
  screenWidth: 1_024,
  screenHeight: 768,
  pointerAxisMaximum: 32_767,
  pointerMoves: 20,
  pointerMovePauseMs: 25,
  pointerRestMs: 900,
  clockToleranceSeconds: 120,
  minimumFrameMs: 1,
  framesPerSecond: 30,
  millisecondsPerSecond: 1_000,
  decimalPlaces: 3,
} as const;

/**
 Event of the guest's own mouse, in the words of QEMU's `input-send-event`.
 */
export type PointerEvent
  = | {
    readonly type: 'abs';
    readonly data: {
      readonly axis: 'x' | 'y';
      readonly value: number
    }
  }
    | {
      readonly type: 'btn';
      readonly data: {
        readonly button: 'left';
        readonly down: boolean
      }
    };

/**
 Host guest operations a recording needs.
 */
export type RecordingEnvironment = {
  readonly listGuestNames: () => Promise<readonly string[]>;
  readonly createGuest: () => Promise<void>;
  readonly destroyGuest: () => Promise<void>;
  readonly exec: (command: string,) => Promise<ExecResult>;
  readonly pushFile: (file: {
    readonly hostPath: string;
    readonly guestPath: string
  },) => Promise<void>;
  readonly sendKey: (qemuKey: string,) => Promise<void>;
  readonly sendPointerEvents: (events: readonly PointerEvent[],) => Promise<void>;
  readonly screenshot: (file: string,) => Promise<void>;
};

/**
 Promisified execFile typed through Node's adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Promise-returning ffmpeg runner.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Creates the real host environment backed by mvm.

 @returns guest operations for the recording

 @internal
 */
export function createRealEnvironment(): RecordingEnvironment {
  return {
    async listGuestNames(): Promise<readonly string[]> {
      return (await list()).map(function machineName(machine,): string {
        return machine.name;
      },);
    },
    async createGuest(): Promise<void> {
      await create({
        image: LIMITS.image,
        memoryGiB: LIMITS.memoryGiB,
        name: LIMITS.guestName,
        network: 'none',
        vcpus: LIMITS.vcpus,
      },);
    },
    async destroyGuest(): Promise<void> {
      await destroy({
        by: 'name',
        word: LIMITS.guestName,
      },);
    },
    async exec(command: string,): Promise<ExecResult> {
      return await runGuest({
        name: LIMITS.guestName,
        words: [command,],
      },);
    },
    async pushFile(file: {
      readonly hostPath: string;
      readonly guestPath: string
    },): Promise<void> {
      await pushGuestFile({
        guestPath: file.guestPath,
        hostPath: file.hostPath,
        name: LIMITS.guestName,
      },);
    },
    async sendKey(qemuKey: string,): Promise<void> {
      await virsh({
        args: [
          'qemu-monitor-command',
          `${VM_PREFIX}${LIMITS.guestName}`,
          '--hmp',
          `sendkey ${qemuKey} ${String(LIMITS.keyHoldMs,)}`,
        ],
      },);
    },
    async sendPointerEvents(events: readonly PointerEvent[],): Promise<void> {
      await virsh({
        args: [
          'qemu-monitor-command',
          `${VM_PREFIX}${LIMITS.guestName}`,
          JSON.stringify({
            arguments: { events, },
            execute: 'input-send-event',
          },),
        ],
      },);
    },
    async screenshot(file: string,): Promise<void> {
      await virsh({
        args: [
          'screenshot',
          `${VM_PREFIX}${LIMITS.guestName}`,
          '--file',
          file,
        ],
      },);
    },
  };
}

/**
 Encodes captured frames into an H.264 video.

 The poster is shown for one frame before the recording,
 because a player shows a video's first picture until someone presses play.

 @param options - frames, poster, end time, output and work folder

 @internal
 */
export async function encodeVideo(options: {
  readonly frames: readonly {
    readonly path: string;
    readonly timeMs: number
  }[];
  readonly poster: {
    readonly path: string
  };
  readonly endMs: number;
  readonly outputPath: string;
  readonly workFolder: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  /**
   Encode options unpacked for this call.
   */
  const {
    endMs,
    frames,
    outputPath,
    poster,
    signal,
    workFolder,
  } = options;
  /**
   Last frame, repeated so ffmpeg holds it.
   */
  const last = frames.at(-1,);
  if (last === undefined) {
    throw new RecordingEnvironmentError('no screen picture was captured',);
  }
  /**
   Concat list file ffmpeg reads.
   */
  const listPath = `${workFolder}/frames.ffconcat`;
  /**
   Temporary video file renamed into place.
   */
  const temporary = `${workFolder}/video.mp4`;
  await writeFile(
    listPath,
    [
      'ffconcat version 1.0',
      `file '${poster.path}'\nduration ${(1 / LIMITS.framesPerSecond).toFixed(LIMITS.decimalPlaces,)}`,
      ...frames.map(function entry(
        frame,
        index,
      ): string {
        /**
         Following frame ending this picture's time.
         */
        const next = frames[index + 1];
        /**
         Picture end time in milliseconds.
         */
        const frameEnd = next === undefined ? endMs : next.timeMs;
        /**
         Duration of this picture in milliseconds.
         */
        const duration = Math.max(
          LIMITS.minimumFrameMs,
          frameEnd - frame.timeMs,
        );
        return `file '${frame.path}'\nduration ${(duration / LIMITS.millisecondsPerSecond).toFixed(LIMITS.decimalPlaces,)}`;
      },),
      `file '${last.path}'`,
      '',
    ].join('\n',),
    'utf8',
  );
  /**
   ffmpeg arguments for this encode.
   */
  const args = '-hide_banner -loglevel error -y -f concat -safe 0 -i'.split(' ',);
  args.push(
    listPath,
    ...`-vf fps=${String(LIMITS.framesPerSecond,)},format=yuv420p -c:v libx264 -crf 24 -movflags +faststart`.split(' ',),
    temporary,
  );
  try {
    await execFileAsync(
      'ffmpeg',
      args,
      signal === undefined ? {} : { signal, },
    );
  }
  catch (error) {
    throw isAbortSignalAborted(signal,)
      ? new RecordingInterruptedError(
        'ffmpeg was interrupted',
        { cause: error, },
      )
      : new RecordingEnvironmentError(`ffmpeg failed: ${caughtValueText(error,)}`,);
  }
  await rename(
    temporary,
    outputPath,
  );
}
