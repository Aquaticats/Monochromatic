/**
 Encoding captured pictures with ffmpeg.
 */

import {
  execFile,
} from 'node:child_process';
import {
  rename,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  promisify,
} from 'node:util';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  WindowsDesktopVideoError,
} from './errors.ts';
import {
  concatListText,
} from './frames.ts';
import type {
  EncodeVideoOptions,
} from './recording-types.ts';

/**
 ffmpeg arguments that turn the timed picture list into a GitHub-sized H.264
 video.
 */
const FFMPEG_VIDEO_ARGUMENTS: readonly string[] = [
  '-hide_banner',
  '-loglevel',
  'error',
  '-y',
  '-f',
  'concat',
  '-safe',
  '0',
  '-i',
];

/**
 ffmpeg video output settings after the input path.
 */
const FFMPEG_OUTPUT_ARGUMENTS: readonly string[] = [
  '-vf',
  'fps=30,format=yuv420p',
  '-c:v',
  'libx264',
  '-preset',
  'slow',
  '-tune',
  'animation',
  '-crf',
  '24',
  '-movflags',
  '+faststart',
];

/**
 Specialized promisified execFile, typed through Node's own adapter contract.
 The generic promisify(execFile) form trips strict-void-return; see
 doc/troubleshooting/oxlint-promisify-void-return.md.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Promise-returning ffmpeg runner built from the callback-based execFile API.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Runs ffmpeg once and reports its failure with captured stderr.

 @param args - ffmpeg arguments

 @param signal - abort signal stopping the encoder

 @throws WindowsDesktopVideoError when ffmpeg exits nonzero or is aborted
 */
async function runFfmpeg({
  args,
  signal,
}: {
  readonly args: readonly string[];
  readonly signal?: AbortSignal;
},): Promise<void> {
  try {
    await execFileAsync(
      'ffmpeg',
      [...args,],
      {
        encoding: 'utf8',
        ...signal === undefined ? {} : { signal, },
      },
    );
  }
  catch (error) {
    /**
     Error text reported by ffmpeg when the error carries stderr.
     */
    const stderr = ((typeof error) === 'object') && (error !== null)
      && ('stderr' in error)
      && ((typeof error.stderr) === 'string')
      && (error.stderr
        .length
        > 0)
      ? error.stderr
      : caughtValueText(error,);
    throw new WindowsDesktopVideoError({
      cause: error,
      detail: (signal?.aborted === true)
        ? 'ffmpeg was interrupted'
        : `ffmpeg failed: ${stderr}`,
    },);
  }
}

/**
 Writes the timed picture list, encodes it with ffmpeg and renames the result
 into place.

 @param endMs - recording end time

 @param frames - captured frames in order

 @param outputPath - destination video path

 @param signal - abort signal stopping the encoder

 @param workFolder - folder holding the concat list and temporary video

 @throws WindowsDesktopVideoError when ffmpeg exits nonzero or is aborted

 @example
 ```ts
 await encodeVideo({
   frames: [{ path: '/work/frame-00000.png', timeMs: 0, hash: '0' }],
   endMs: 1000,
   outputPath: '/out/demo.mp4',
   workFolder: '/work',
 });
 ```
 */
export async function encodeVideo({
  endMs,
  frames,
  outputPath,
  signal,
  workFolder,
}: EncodeVideoOptions,): Promise<void> {
  /**
   Concat list file ffmpeg reads.
   */
  const listPath = join(
    workFolder,
    'frames.ffconcat',
  );
  /**
   Temporary video file renamed into place after encoding.
   */
  const temporaryVideo = join(
    workFolder,
    'video.mp4',
  );
  await writeFile(
    listPath,
    concatListText({
      endMs,
      frames,
    },),
    'utf8',
  );
  await runFfmpeg({
    args: [
      ...FFMPEG_VIDEO_ARGUMENTS,
      listPath,
      ...FFMPEG_OUTPUT_ARGUMENTS,
      temporaryVideo,
    ],
    ...signal === undefined ? {} : { signal, },
  },);
  await rename(
    temporaryVideo,
    outputPath,
  );
}
