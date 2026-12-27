/**
 The stand-in `ffprobe`, the refused and ordinary tracks, and the process ids the scenario checks.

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

import {
  CheckFailureError,
  expect,
} from './errors.ts';
import { pathExists, } from './files.ts';
import { waveBytes, } from './library.ts';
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
const MUXING_APP_OPEN: Buffer = Buffer.from(
  'M\u0080\u008D',
  'latin1',
);

/**
 The two bytes that open a voided element of the same length as the voided bytes.
 */
const VOIDED_OPEN: Buffer = Buffer.from(
  '\u00EC\u008E',
  'latin1',
);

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
  const at = refused.indexOf(MUXING_APP_OPEN,);
  if (at === (-1))
    throw new CheckFailureError('the invented Matroska fixture has no MuxingApp element to void',);
  refused.fill(
    0,
    at,
    at + MUXING_APP_BYTES,
  );
  refused.set(
    VOIDED_OPEN,
    at,
  );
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
  return allDigits(text,) ? text : '';
}

/**
 Tells whether a text is one or more ASCII digits.

 @param text - any text

 @returns whether every character is an ASCII digit and the text is not empty

 @example
 ```ts
 allDigits('4242'); // true
 allDigits('4242a'); // false
 ```
 */
function allDigits(text: string,): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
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
