/**
 The stand-in `ffprobe`, the refused and ordinary tracks, and the screenshot reading of File details.

 The stand-in lives in the session's own bin directory, which `sessionEnvironment` puts first on the session's `PATH`,
 and it writes its process id into a file of the run's folder before it hangs forever. A file whose Matroska
 `MuxingApp` element is voided is refused by Symphonia, so File details asks the stand-in.

 @packageDocumentation
 */

import {
  chmod,
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { runCommand, } from './command.ts';
import {
  CheckFailureError,
  expect,
} from './errors.ts';
import { pathExists, } from './files.ts';
import { type Box, } from './image.ts';
import { waveBytes, } from './library.ts';
import { WIDE_WINDOW, } from './layout.ts';
import { pollUntilDeadline, } from './poll.ts';
import {
  STATE_POLL_MS,
  STATE_TIMEOUT_MS,
} from './timing.ts';

/**
 Name of the refused track. Its leading number and word sort it first and name it in the ring title.
 */
export const REFUSED_FILE_NAME = '01 refused.mka';

/**
 Name of the ordinary track, below the refused one.
 */
export const ORDINARY_FILE_NAME = '02 ordinary.wav';

/**
 Name of the stand-in program in the session's bin directory.
 */
export const STAND_IN_PROGRAM = 'ffprobe';

/**
 Environment variable holding the file the stand-in writes its process id into.
 */
export const STAND_IN_PID_ENV = 'FFPROBE_STAND_IN_PID_FILE';

/**
 Environment variable holding the file the exit-status wrapper writes the app's exit code into.
 */
export const APP_EXIT_STATUS_ENV = 'FFPROBE_SESSION_EXIT_STATUS_FILE';

/**
 File the wrapper writes the app's exit code into, relative to the run's folder.
 */
export const APP_EXIT_STATUS_FILE = 'ffprobe-app-exit-status';

/**
 File the stand-in writes its process id into, relative to the run's folder.
 */
export const STAND_IN_PID_FILE = 'ffprobe-stand-in-pid';

/**
 File of the wrapper script that runs the app and records its exit code, relative to the run's folder.
 */
export const APP_WRAPPER_FILE = 'ffprobe-app-wrapper.sh';

/**
 How long the stand-in sleeps: a day, longer than any session. A passed check ends it with the app; a failed check
 ends it in cleanup.
 */
const STAND_IN_SLEEP_SECONDS = '86400';

/**
 Octal mode of the files the scenario runs: owner read, write and run, group and others read and run.
 */
const SCRIPT_MODE = 0o755;

/**
 The three bytes that open the Matroska `MuxingApp` element in the fixture.
 */
const MUXING_APP_OPEN: readonly number[] = [0x4d, 0x80, 0x8d,];

/**
 The two bytes that open a voided element of the same length as the voided bytes.
 */
const VOIDED_OPEN: readonly number[] = [0xec, 0x8e,];

/**
 How many bytes the voided `MuxingApp` element covers, its own opening bytes included.
 */
const MUXING_APP_BYTES = 16;

/**
 Seconds of the ordinary tone.
 */
const ORDINARY_SECONDS = 1;

/**
 Hertz of the ordinary tone.
 */
const ORDINARY_HERTZ = 440;

/**
 Width of the File details card in the wide window (`file_details.slint`, `min(840px, root.width - 32px)`).
 */
const DETAILS_CARD_WIDTH_PX = 840;

/**
 Margin around the tall File details card in the wide window (`file_details.slint`, `root.height - 32px` and `y`
 centered).
 */
const DETAILS_CARD_MARGIN_PX = 32;

/**
 Height from the top of the tall card down past the header and the reading row.
 */
const DETAILS_READING_BOX_HEIGHT_PX = 220;

/**
 The part of the wide window that holds the dialog title and the reading row.
 */
export const DETAILS_READING_BOX: Box = {
  x: (WIDE_WINDOW.width - DETAILS_CARD_WIDTH_PX) / 2,
  y: DETAILS_CARD_MARGIN_PX / 2,
  width: DETAILS_CARD_WIDTH_PX,
  height: DETAILS_READING_BOX_HEIGHT_PX,
};

/**
 Builds the two-track library the scenario opens: the refused Matroska copy whose `MuxingApp` is voided, and an
 ordinary WAV tone.

 @param appDir - directory of the desktop app, which holds its fixtures

 @param library - folder the two tracks are written into

 @throws CheckFailureError when the fixture has no `MuxingApp` element

 @example
 ```ts
 await buildFfprobeLibrary({ appDir: '/work/desktop-app', library: '/work/library', },);
 ```
 */
export async function buildFfprobeLibrary(
  {
    appDir,
    library,
  }: {
    readonly appDir: string;
    readonly library: string;
  },
): Promise<void> {
  await rm(
    library,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    library,
    { recursive: true, },
  );
  /**
   The invented Matroska fixture whose `MuxingApp` is voided so Symphonia refuses it.
   */
  const refused = await readFile(
    join(
      appDir,
      'fixture',
      'invented-matroska.mka',
    ),
  );
  /**
   Where the `MuxingApp` element starts.
   */
  const at = refused.indexOf(Buffer.from(MUXING_APP_OPEN,),);
  if (at < 0)
    throw new CheckFailureError('the invented Matroska fixture has no MuxingApp element to void',);
  refused.fill(
    0,
    at,
    at + MUXING_APP_BYTES,
  );
  refused[at] = VOIDED_OPEN[0] ?? 0;
  refused[at + 1] = VOIDED_OPEN[1] ?? 0;
  await Promise.all([
    writeFile(
      join(
        library,
        REFUSED_FILE_NAME,
      ),
      refused,
    ),
    writeFile(
      join(
        library,
        ORDINARY_FILE_NAME,
      ),
      waveBytes({
        seconds: ORDINARY_SECONDS,
        hertz: ORDINARY_HERTZ,
      },),
    ),
  ],);
}

/**
 Writes the stand-in `ffprobe` that records its process id and then sleeps forever.

 @param binDir - the session's own bin directory, which comes first on its `PATH`

 @example
 ```ts
 await writeFfprobeStandIn({ binDir: '/work/run/bin', },);
 ```
 */
export async function writeFfprobeStandIn(
  {
    binDir,
  }: {
    readonly binDir: string;
  },
): Promise<void> {
  /**
   Path of the stand-in program.
   */
  const path = join(
    binDir,
    STAND_IN_PROGRAM,
  );
  await writeFile(
    path,
    `#!/bin/sh\nprintf '%s\\n' "$$" > "$${STAND_IN_PID_ENV}"\nexec sleep ${STAND_IN_SLEEP_SECONDS}\n`,
  );
  await chmod(
    path,
    SCRIPT_MODE,
  );
}

/**
 Writes the wrapper placed before the app binary that records the app's exit code.

 @param path - where the wrapper script goes

 @example
 ```ts
 await writeExitStatusWrapper({ path: '/work/run/app-wrapper.sh', },);
 ```
 */
export async function writeExitStatusWrapper(
  {
    path,
  }: {
    readonly path: string;
  },
): Promise<void> {
  await writeFile(
    path,
    `#!/bin/sh\n"$@"\nstatus=$?\nprintf '%s\\n' "$status" > "$${APP_EXIT_STATUS_ENV}"\nexit "$status"\n`,
  );
  await chmod(
    path,
    SCRIPT_MODE,
  );
}

/**
 Reads the stand-in's process id from its file, or the empty string when the file has not appeared yet or is empty.

 @param pidFile - file the stand-in writes its process id into

 @returns the process id as digits, or the empty string

 @example
 ```ts
 const pid = await standInPidFrom({ pidFile: '/work/run/ffprobe-stand-in-pid', },);
 ```
 */
export async function standInPidFrom(
  {
    pidFile,
  }: {
    readonly pidFile: string;
  },
): Promise<string> {
  if (!(await pathExists(pidFile,)))
    return '';
  /**
   Text the stand-in wrote.
   */
  const text = (await readFile(
    pidFile,
    'utf8',
  )).trim();
  return /^\d+$/.test(text,) ? text : '';
}

/**
 Waits until the stand-in has written a process id and returns it.

 @param pidFile - file the stand-in writes its process id into

 @returns the process id as digits

 @throws CheckFailureError when the file holds no process id in time

 @example
 ```ts
 const pid = await waitForStandInPid({ pidFile: '/work/run/ffprobe-stand-in-pid', },);
 ```
 */
export async function waitForStandInPid(
  {
    pidFile,
  }: {
    readonly pidFile: string;
  },
): Promise<string> {
  /**
   The process id once read.
   */
  let pid = '';
  /**
   Whether the file held a process id in time.
   */
  const seen = await pollUntilDeadline({
    timeoutMs: STATE_TIMEOUT_MS,
    intervalMs: STATE_POLL_MS,
    check: async function pidWritten(): Promise<boolean> {
      pid = await standInPidFrom({ pidFile, },);
      return pid !== '';
    },
  },);
  expect({
    condition: seen,
    message: `the stand-in ffprobe wrote no process id into ${pidFile}`,
  },);
  return pid;
}

/**
 Tells whether a process is present in `/proc`.

 @param pid - process id as digits

 @returns whether `/proc/<pid>` exists

 @example
 ```ts
 await processIsAlive({ pid: '4242', },); // true
 ```
 */
export async function processIsAlive(
  {
    pid,
  }: {
    readonly pid: string;
  },
): Promise<boolean> {
  return await pathExists(`/proc/${pid}`,);
}

/**
 Reads the letters and digits Tesseract draws in a rectangle of a screenshot.

 @param shot - path of the screenshot

 @param box - rectangle to read

 @returns the words read, as letters and digits only, lowercase

 @throws CheckFailureError when ImageMagick or Tesseract fails

 @example
 ```ts
 await wordsDrawnIn({ shot: '/work/shots/ffprobe.png', box: DETAILS_READING_BOX, },);
 ```
 */
async function wordsDrawnIn(
  {
    shot,
    box,
  }: {
    readonly box: Box;
    readonly shot: string;
  },
): Promise<string> {
  /**
   The rectangle cut out and enlarged, which small text needs to be read.
   */
  const cut = `${shot}.cut.png`;
  /**
   What ImageMagick answered.
   */
  const cropped = await runCommand({
    command: 'magick',
    args: [
      shot,
      '-crop',
      `${box.width}x${box.height}+${box.x}+${box.y}`,
      '+repage',
      '-resize',
      '300%',
      cut,
    ],
  },);
  expect({
    condition: cropped.status === 0,
    message: `magick could not cut the reading row out: ${cropped.stderr}`,
  },);
  /**
   What Tesseract read.
   */
  const read = await runCommand({
    command: 'tesseract',
    args: [
      cut,
      'stdout',
    ],
  },);
  expect({
    condition: read.status === 0,
    message: `tesseract could not read the reading row: ${read.stderr}`,
  },);
  return lettersOf(read.stdout,);
}

/**
 Keeps the letters and digits of a text, lowercase, so wrapping and punctuation do not matter to a comparison.

 @param text - any text

 @returns the letters and digits

 @example
 ```ts
 lettersOf('Reading the file…'); // 'readingthefile'
 ```
 */
function lettersOf(text: string,): string {
  /**
   The characters of the text, lowercase.
   */
  const characters = Array.from(text.toLowerCase(),);
  return characters
    .filter(function isLetterOrDigit(character,): boolean {
      return ((character >= 'a') && (character <= 'z')) || ((character >= '0') && (character <= '9'));
    },)
    .join('',);
}

/**
 Checks that the open File details dialog visibly says `Reading the file…`.

 @param shot - path of the screenshot of the open dialog

 @returns the words read from the dialog's reading area

 @throws CheckFailureError when the reading text is not drawn there

 @example
 ```ts
 await dialogSaysReading({ shot: '/work/shots/ffprobe.png', },);
 ```
 */
export async function dialogSaysReading(
  {
    shot,
  }: {
    readonly shot: string;
  },
): Promise<string> {
  /**
   The words drawn in the dialog's reading area.
   */
  const words = await wordsDrawnIn({
    shot,
    box: DETAILS_READING_BOX,
  },);
  expect({
    condition: words.includes('readingthefile',),
    message: `the File details dialog does not say "Reading the file…": it reads "${words}"`,
  },);
  return words;
}
