/**
 Capturing a series of screen pictures and turning their real times into an
 ffmpeg concat list.
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  WindowsDesktopVideoError,
} from './errors.ts';
import {
  MILLISECONDS_PER_SECOND,
  type CapturedFrame,
  type RecordingEnvironment,
} from './recording-types.ts';
import {
  isAborted,
} from './steps.ts';

/**
 Milliseconds between the first screenshot and the end of the recording loop,
 used as the last frame's duration floor.
 */
const MINIMUM_FRAME_DURATION_MS = 1;

/**
 Digits in the numeric suffix of frame file names.
 */
const FRAME_INDEX_DIGITS = 5;

/**
 Decimal places written for a frame duration in seconds.
 */
const FRAME_DURATION_DECIMAL_PLACES = 3;

/**
 First prime used by the frame byte hash.
 */
const FNV_OFFSET_BASIS = 2_166_136_261;

/**
 Multiplier used by the frame byte hash.
 */
const FNV_PRIME = 16_777_619;

/**
 Captures screens until the state says stop or the signal aborts.

 @param environment - guest operations

 @param frames - array receiving captured frames

 @param failure - holder receiving a capture failure

 @param guestName - guest being recorded

 @param root - work folder receiving frame pictures

 @param state - capture running flag

 @param signal - abort signal


 @example
 ```ts
 await captureFrames({ environment, failure, frames, guestName, root, state });
 ```
  */
export async function captureFrames({
  environment,
  failure,
  frames,
  guestName,
  root,
  signal,
  state,
}: {
  readonly environment: RecordingEnvironment;
  readonly failure: { error?: Error; };
  readonly frames: CapturedFrame[];
  readonly guestName: string;
  readonly root: string;
  readonly signal?: AbortSignal;
  readonly state: { running: boolean; };
},): Promise<void> {
  for (let index = 0; state.running && (!isAborted(signal)); index += 1) {
    /**
     Picture file written by this capture.
     */
    const path = join(
      root,
      `frame-${String(index,)
        .padStart(
          FRAME_INDEX_DIGITS,
          '0',
        )}.png`,
    );
    /**
     Time the picture was requested, before ffmpeg would read it.
     */
    const timeMs = environment.now();
    try {
      // oxlint-disable-next-line no-await-in-loop -- pictures are taken one after another.
      await environment.screenshot({
        file: path,
        name: guestName,
      },);
      /**
       Bytes of the captured PNG frame.
       */
      // oxlint-disable-next-line no-await-in-loop -- the picture is hashed before the next one.
      const bytes = await readFile(path,);
      /**
       Stable digest of this frame's bytes.
       */
      const hash = createFrameHash(bytes,);
      frames.push({
        timeMs,
        path,
        hash,
      },);
    }
    catch (error) {
      failure.error = Error.isError(error,)
        ? error
        : new WindowsDesktopVideoError({
          cause: error,
          detail: caughtValueText(error,),
        },);
      return;
    }
  }
}

/**
 Stable digest of one frame's bytes.

 @param bytes - PNG bytes

 @returns hex digest

 @example
 ```ts
 createFrameHash(Buffer.from('x'));
 ```
 */
function createFrameHash(bytes: Buffer,): string {
  /**
   Running hash before mixing the frame bytes.
   */
  const folded = Array.from(bytes,)
    .reduce(
    function mix(
      hash,
      byte,
    ): number {
      /**
       Hash with the next byte XORed in.
       */
      const mixed = hash ^ byte;
      return Math.imul(
        mixed,
        FNV_PRIME,
      );
    },
    FNV_OFFSET_BASIS,
    );
  return (folded >>> 0).toString(16,);
}

/**
 Escapes a path for one single-quoted ffmpeg concat file line.

 @param path - absolute frame path

 @returns escaped path text
 */
function escapeConcatPath(path: string,): string {
  return path.replaceAll(
    '\'',
    String.raw`'\''`,
  );
}

/**
 Builds an ffmpeg concat demuxer document preserving each picture's real time.

 @param endMs - recording end time

 @param frames - captured frames in order

 @returns concat list text

 @throws WindowsDesktopVideoError when no frame was captured


 @example
 ```ts
 concatListText({ endMs: 1000, frames });
 ```
  */
export function concatListText({
  endMs,
  frames,
}: {
  readonly endMs: number;
  readonly frames: readonly CapturedFrame[];
},): string {
  /**
   Last captured frame, repeated at the end so ffmpeg holds it.
   */
  const last = frames.at(-1,);
  if (last === undefined) {
    throw new WindowsDesktopVideoError({ detail: 'no screen picture was captured', },);
  }
  /**
   Concat file lines in output order.
   */
  const lines: string[] = ['ffconcat version 1.0',];
  for (let index = 0; index < frames.length; index += 1) {
    /**
     Frame whose duration is written now.
     */
    const frame = frames[index];
    if (frame === undefined)
      continue;
    /**
     Following frame, whose time ends this frame's duration.
     */
    const next = frames[index + 1];
    /**
     Duration of this picture in milliseconds.
     */
    const durationMs = Math.max(
      MINIMUM_FRAME_DURATION_MS,
      (next?.timeMs ?? endMs) - frame.timeMs,
    );
    lines.push(
      `file '${escapeConcatPath(frame.path,)}'`,
      `duration ${(durationMs / MILLISECONDS_PER_SECOND).toFixed(FRAME_DURATION_DECIMAL_PLACES,)}`,
    );
  }
  lines.push(`file '${escapeConcatPath(last.path,)}'`,);
  return `${lines.join('\n',)}\n`;
}
