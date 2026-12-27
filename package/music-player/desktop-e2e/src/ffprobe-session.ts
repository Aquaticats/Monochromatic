/**
 The ffprobe session: a stand-in `ffprobe` in the session's own bin directory hangs after writing its process id, so
 File details of a file Symphonia refuses shows `Reading the file…`, File details of an ordinary file show at once, and
 asking to quit or sending SIGKILL to the app ends the stand-in.

 The scenario runs on Linux only. Point 4 relies on the kernel ending the stand-in when its parent dies
 (`PR_SET_PDEATHSIG`, `end_with_parent` in `audio_file_facts_ffmpeg.rs`); a system where that signal is not supported
 does not ask point 4.

 @example
 ```ts
 import { runFfprobeSession, } from './ffprobe-session.ts';

 await runFfprobeSession(context,);
 ```

 @packageDocumentation
 */

import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  chordKeys,
  focusIs,
  tapKey,
} from './actions.ts';
import { runCommand, } from './command.ts';
import {
  isMenuClosed,
} from './conditions.ts';
import {
  type RunContext,
  startContextSession,
} from './context.ts';
import {
  expect,
} from './errors.ts';
import {
  APP_EXIT_STATUS_ENV,
  APP_EXIT_STATUS_FILE,
  APP_WRAPPER_FILE,
  buildFfprobeLibrary,
  dialogSaysReading,
  ORDINARY_FILE_NAME,
  processIsAlive,
  STAND_IN_PID_ENV,
  STAND_IN_PID_FILE,
  standInPidFrom,
  waitForStandInPid,
  writeExitStatusWrapper,
  writeFfprobeStandIn,
} from './ffprobe-stand-in.ts';
import { pathExists, } from './files.ts';
import { WIDE_WINDOW, } from './layout.ts';
import { waitForPidGone, } from './music-folder-cache-probes.ts';
import {
  countLogLines,
  waitForLogLines,
} from './music-folder-cache-waits-on-the-app-log.ts';
import { pollUntilDeadline, } from './poll.ts';
import {
  press,
} from './press.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';
import type { Session, } from './session.ts';
import {
  EFFECT_SETTLE_MS,
  SESSION_READY_MS,
  STATE_POLL_MS,
  STATE_TIMEOUT_MS,
  STOP_POLL,
} from './timing.ts';
import type { UiState, } from './ui-state.ts';

/**
 Label of the session whose app quits with Ctrl+Q.
 */
const QUIT_SESSION_LABEL = 'ffprobe-quit';

/**
 Label of the session whose app is killed with SIGKILL.
 */
const KILL_SESSION_LABEL = 'ffprobe-kill';

/**
 File the stand-in of the quitting session writes its process id into.
 */
const QUIT_PID_FILE = 'ffprobe-quit-stand-in-pid';

/**
 File the stand-in of the killed session writes its process id into.
 */
const KILL_PID_FILE = 'ffprobe-kill-stand-in-pid';

/**
 File the quitting session's wrapper writes the app's exit code into.
 */
const QUIT_STATUS_FILE = 'ffprobe-quit-app-exit-status';

/**
 File the killed session's wrapper writes the app's exit code into.
 */
const KILL_STATUS_FILE = 'ffprobe-kill-app-exit-status';

/**
 Condition: the wide layout shows the player page with its first folder.

 @param state - a state of the app

 @returns whether a folder is shown and the layout is unfolded

 @example
 ```ts
 isUnfoldedWithFolder(state,);
 ```
 */
function isUnfoldedWithFolder(state: UiState,): boolean {
  return (state.folder !== '') && state.unfolded;
}

/**
 Condition: the track menu is open with its first row highlighted.

 @param state - a state of the app

 @returns whether the menu is open and its ring is on the first row

 @example
 ```ts
 menuHasFirstRow(state,);
 ```
 */
function menuHasFirstRow(state: UiState,): boolean {
  return state.menu_open && (state.menu_ring === 0);
}

/**
 Names the file in the ring.

 @param state - a state of the app

 @returns the title of the row under the ring

 @example
 ```ts
 ringTitleOf(state); // '01 refused'
 ```
 */
function ringTitleOf(state: UiState,): string {
  return state.ring_track_title;
}

/**
 Writes the stand-in, the wrapper and the two-track library, and starts one session on them.

 @param context - the run's context

 @param label - names the session and its scratch configuration

 @param library - folder with the refused and ordinary tracks

 @param pidFile - file the stand-in writes its process id into

 @param statusFile - file the wrapper writes the app's exit code into

 @param wrapperPath - wrapper placed before the app binary

 @returns the running session with its app process looked up

 @throws CheckFailureError when the session never shows the player page or the app process is not found

 @example
 ```ts
 await using session = await startFfprobeSession({ context, label: 'ffprobe-quit', library, pidFile, statusFile, wrapperPath, },);
 ```
 */
async function startFfprobeSession(
  {
    context,
    label,
    library,
    pidFile,
    statusFile,
    wrapperPath,
  }: {
    readonly context: RunContext;
    readonly label: string;
    readonly library: string;
    readonly pidFile: string;
    readonly statusFile: string;
    readonly wrapperPath: string;
  },
): Promise<Session> {
  /**
   The running session.
   */
  const session = await startContextSession({
    context,
    options: {
      ...WIDE_WINDOW,
      scheme: 'dark',
      accent: '3B82F6',
      library,
      label,
      extraEnv: {
        [STAND_IN_PID_ENV]: pidFile,
        [APP_EXIT_STATUS_ENV]: statusFile,
      },
      appPrefix: [wrapperPath,],
    },
  },);
  await session.waitState({
    predicate: isUnfoldedWithFolder,
    what: `the unfolded player page with its first folder of ${label}`,
    timeoutMs: SESSION_READY_MS,
  },);
  /**
   Process id of the app, or empty when none was found.
   */
  const pid = await session.findAppPid();
  expect({
    condition: pid !== '',
    message: `no process of the app was found for ${label}`,
  },);
  return session;
}

/**
 Puts the keyboard on the track list, unless it is there already.

 @param session - the running session

 @example
 ```ts
 await focusTrackList(session,);
 ```
 */
async function focusTrackList(session: Session,): Promise<void> {
  if ((await session.last()).focus === 'track-list')
    return;
  await press({
    session,
    act: chordKeys({
      mods: ['alt',],
      key: '2',
    },),
    until: focusIs('track-list',),
    what: 'focus on the track list',
  },);
}

/**
 Waits until the ring is on a row whose title contains a text.

 @param session - the running session

 @param text - text the row title must contain

 @param what - words for the timeout message

 @throws CheckFailureError when no row with that title gets the ring in time

 @example
 ```ts
 await waitForRingTitle({ session, text: 'refused', what: 'Home selecting the refused file', },);
 ```
 */
async function waitForRingTitle(
  {
    session,
    text,
    what,
  }: {
    readonly session: Session;
    readonly text: string;
    readonly what: string;
  },
): Promise<void> {
  /**
   Whether a row with that title got the ring in time.
   */
  const there = await pollUntilDeadline({
    timeoutMs: STATE_TIMEOUT_MS,
    intervalMs: STATE_POLL_MS,
    check: async function ringHasText(): Promise<boolean> {
      return ringTitleOf(await session.last(),).includes(text,);
    },
  },);
  expect({
    condition: there,
    message: `${what}: the ring is on "${ringTitleOf(await session.last(),)}", not a row titled like "${text}"`,
  },);
}

/**
 Opens the track menu with its first row highlighted.

 @param session - the running session

 @example
 ```ts
 await openTrackMenu(session,);
 ```
 */
async function openTrackMenu(session: Session,): Promise<void> {
  await press({
    session,
    act: chordKeys({
      mods: ['alt',],
      key: 'enter',
    },),
    until: menuHasFirstRow,
    what: 'the track menu with its first row highlighted',
  },);
}

/**
 Chooses File details from the open track menu.

 @param session - the running session

 @example
 ```ts
 await chooseFileDetails(session,);
 ```
 */
async function chooseFileDetails(session: Session,): Promise<void> {
  await press({
    session,
    act: tapKey('d',),
    until: isMenuClosed,
    what: 'the menu closing after D opens File details',
  },);
}

/**
 Selects the refused track from the unfocused track list and opens its File details.

 @param session - the running session

 @throws CheckFailureError when the menu does not close or the reading line never appears

 @example
 ```ts
 await showRefusedFileDetails(session,);
 ```
 */
async function showRefusedFileDetails(session: Session,): Promise<void> {
  await focusTrackList(session,);
  await session.tap('home',);
  await waitForRingTitle({
    session,
    text: 'refused',
    what: 'Home selecting the refused file',
  },);
  await openTrackMenu(session,);
  await chooseFileDetails(session,);
  /**
   Whether the app logged the reading line in time.
   */
  const reading = await waitForLogLines({
    session,
    text: 'file details reading',
    atLeast: 1,
    timeoutMs: STATE_TIMEOUT_MS,
  },);
  expect({
    condition: reading,
    message: 'File details of the refused file never entered the reading state',
  },);
}

/**
 Selects the ordinary track, opens its File details, and checks that it shows without entering the reading state.

 @param session - the running session

 @returns how many reading lines the session had before and after

 @throws CheckFailureError when the dialog never shows or enters the reading state

 @example
 ```ts
 await showOrdinaryFileDetails(session,);
 ```
 */
async function showOrdinaryFileDetails(session: Session,): Promise<number> {
  await session.tap('escape',);
  await wait(EFFECT_SETTLE_MS,);
  await focusTrackList(session,);
  /**
   State after the refused dialog closed.
   */
  const afterEscape = await session.last();
  if (!afterEscape.ring_track_title.includes('ordinary',)) {
    if (!afterEscape.ring_track_title.includes('refused',)) {
      await session.tap('home',);
      await waitForRingTitle({
        session,
        text: 'refused',
        what: 'Home selecting the refused file again',
      },);
    }
    await session.tap('down',);
    await waitForRingTitle({
      session,
      text: 'ordinary',
      what: 'Down selecting the ordinary file',
    },);
  }
  await openTrackMenu(session,);
  /**
   How many lines of each kind the session logged before the ordinary file's menu choice.
   */
  const before = {
    reading: await countLogLines({
      session,
      text: 'file details reading',
    },),
    shown: await countLogLines({
      session,
      text: 'file details shown',
    },),
  };
  await chooseFileDetails(session,);
  /**
   Whether the ordinary file's facts arrived in time.
   */
  const shown = await waitForLogLines({
    session,
    text: 'file details shown',
    atLeast: before.shown + 1,
    timeoutMs: STATE_TIMEOUT_MS,
  },);
  expect({
    condition: shown,
    message: 'File details of the ordinary file did not show its facts',
  },);
  /**
   How many reading lines the session has now.
   */
  const readingAfter = await countLogLines({
    session,
    text: 'file details reading',
  },);
  expect({
    condition: readingAfter === before.reading,
    message: `File details of the ordinary file entered the reading state instead of showing at once (${before.reading} reading lines before, ${readingAfter} after)`,
  },);
  return before.reading;
}

/**
 Reads the app's exit code recorded by the wrapper.

 @param statusFile - file the wrapper writes into

 @returns the exit code text, or the empty string when the file did not appear in time

 @example
 ```ts
 await recordedExitCode({ statusFile: '/work/run/ffprobe-app-exit-status', },);
 ```
 */
async function recordedExitCode(
  {
    statusFile,
  }: {
    readonly statusFile: string;
  },
): Promise<string> {
  /**
   Whether the status file appeared in time.
   */
  const appeared = await pollUntilDeadline({
    timeoutMs: STATE_TIMEOUT_MS,
    intervalMs: STATE_POLL_MS,
    check: async function statusWritten(): Promise<boolean> {
      return await pathExists(statusFile,);
    },
  },);
  if (!appeared)
    return '';
  return (await readFile(
    statusFile,
    'utf8',
  )).trim();
}

/**
 Ends the stand-in when a check failed before the app could end it.

 @param pidFile - file the stand-in writes its process id into

 @example
 ```ts
 await endStandInIfAlive({ pidFile: '/work/run/ffprobe-stand-in-pid', },);
 ```
 */
async function endStandInIfAlive(
  {
    pidFile,
  }: {
    readonly pidFile: string;
  },
): Promise<void> {
  /**
   The stand-in's process id, or empty when none was written.
   */
  const pid = await standInPidFrom({ pidFile, },);
  if ((pid === '') || !(await processIsAlive({ pid, },)))
    return;
  await runCommand({
    command: 'kill',
    args: [
      '-s',
      'SIGKILL',
      pid,
    ],
  },);
}

/**
 Runs the ffprobe session from start to the end of both sessions.

 @param context - the run's context

 @throws CheckFailureError when the sessions cannot start or the library cannot be built

 @example
 ```ts
 await runFfprobeSession(context,);
 ```
 */
export async function runFfprobeSession(context: RunContext,): Promise<void> {
  /**
   The recorder of the run.
   */
  const { recorder, } = context;
  /**
   Library folder holding the refused and ordinary tracks.
   */
  const library = join(
    context.base,
    'ffprobe-library',
  );
  /**
   Directory of the session's own stubs.
   */
  const binDir = join(
    context.base,
    'bin',
  );
  /**
   Path of the wrapper script placed before the app binary.
   */
  const wrapperPath = join(
    context.base,
    APP_WRAPPER_FILE,
  );
  /**
   Path of the stand-in's process-id file of the quitting session.
   */
  const quitPidFile = join(
    context.base,
    QUIT_PID_FILE,
  );
  /**
   Path of the stand-in's process-id file of the killed session.
   */
  const killPidFile = join(
    context.base,
    KILL_PID_FILE,
  );
  await buildFfprobeLibrary({
    appDir: context.config.appDir,
    library,
  },);
  await mkdir(
    binDir,
    { recursive: true, },
  );
  await writeFfprobeStandIn({ binDir, },);
  await writeExitStatusWrapper({ path: wrapperPath, },);
  recorder.setGroup('ffprobe',);

  try {
    {
      await using session = await startFfprobeSession({
        context,
        label: QUIT_SESSION_LABEL,
        library,
        pidFile: quitPidFile,
        statusFile: join(
          context.base,
          QUIT_STATUS_FILE,
        ),
        wrapperPath,
      },);
      await recorder.check({
        id: 'ffprobe/refused-file-reading',
        title: 'File details of the refused file says "Reading the file…" while the stand-in ffprobe runs',
        body: async function refusedFileReads(): Promise<string> {
          await showRefusedFileDetails(session,);
          /**
           Process id of the running stand-in.
           */
          const pid = await waitForStandInPid({ pidFile: quitPidFile, },);
          expect({
            condition: await processIsAlive({ pid, },),
            message: `the stand-in ffprobe ${pid} wrote its process id but is not running`,
          },);
          /**
           Screenshot of the open File details dialog.
           */
          const shot = await session.shot('ffprobe-refused-reading',);
          /**
           Words read from the dialog's reading area.
           */
          const words = await dialogSaysReading({ shot, },);
          return `dialog says "Reading the file…" (${words}) while stand-in ffprobe ${pid} runs`;
        },
      },);
      await recorder.check({
        id: 'ffprobe/ordinary-file-shown-at-once',
        title: 'Escape closes the refused file dialog and File details of the ordinary file show its facts at once',
        body: async function ordinaryFileShowsAtOnce(): Promise<string> {
          /**
           Reading line count before the ordinary file's dialog opened.
           */
          const readingBefore = await showOrdinaryFileDetails(session,);
          return `${ORDINARY_FILE_NAME} showed its facts without a "Reading the file…" state (reading lines stayed ${readingBefore})`;
        },
      },);
      await recorder.check({
        id: 'ffprobe/quit-ends-stand-in',
        title: 'Ctrl+Q while the stand-in runs ends the app within the quit bound with exit code 0 and the stand-in is gone',
        body: async function quitEndsStandIn(): Promise<string> {
          /**
           Process id of the running stand-in.
           */
          const pid = await waitForStandInPid({ pidFile: quitPidFile, },);
          expect({
            condition: await processIsAlive({ pid, },),
            message: `the stand-in ffprobe ${pid} is not running before Ctrl+Q`,
          },);
          await session.tap('escape',);
          await wait(EFFECT_SETTLE_MS,);
          /**
           Process id of the app that ended.
           */
          const appPid = await quitAndWaitProcessGone(session,);
          /**
           Exit code recorded by the wrapper.
           */
          const status = await recordedExitCode({
            statusFile: join(
              context.base,
              QUIT_STATUS_FILE,
            ),
          },);
          expect({
            condition: status === '0',
            message: `the app exited with status ${status === '' ? 'not recorded' : status} after Ctrl+Q`,
          },);
          /**
           Whether the stand-in left `/proc`.
           */
          const gone = await waitForPidGone({
            pid,
            attempts: STOP_POLL.attempts,
          },);
          expect({
            condition: gone,
            message: `the stand-in ffprobe ${pid} still runs after Ctrl+Q ended app ${appPid}`,
          },);
          return `Ctrl+Q ended app ${appPid} with exit code 0 within the quit bound and stand-in ffprobe ${pid} was gone`;
        },
      },);
    }
    {
      await using session = await startFfprobeSession({
        context,
        label: KILL_SESSION_LABEL,
        library,
        pidFile: killPidFile,
        statusFile: join(
          context.base,
          KILL_STATUS_FILE,
        ),
        wrapperPath,
      },);
      await recorder.check({
        id: 'ffprobe/sigkill-ends-stand-in',
        title: 'SIGKILL of the app while the stand-in runs ends the stand-in',
        body: async function sigkillEndsStandIn(): Promise<string> {
          await showRefusedFileDetails(session,);
          /**
           Process id of the running stand-in.
           */
          const pid = await waitForStandInPid({ pidFile: killPidFile, },);
          expect({
            condition: await processIsAlive({ pid, },),
            message: `the stand-in ffprobe ${pid} is not running before SIGKILL`,
          },);
          /**
           Process id of the app.
           */
          const appPid = await session.findAppPid();
          expect({
            condition: appPid !== '',
            message: 'the app process was not found before SIGKILL',
          },);
          /**
           Result of killing the app process itself, so the stand-in is ended by its parent's death and not by the unit.
           */
          const killed = await runCommand({
            command: 'kill',
            args: [
              '-s',
              'SIGKILL',
              appPid,
            ],
          },);
          expect({
            condition: killed.status === 0,
            message: `SIGKILL of app ${appPid} failed: ${killed.stderr}`,
          },);
          /**
           Whether the app left `/proc`.
           */
          const appGone = await waitForPidGone({
            pid: appPid,
            attempts: STOP_POLL.attempts,
          },);
          expect({
            condition: appGone,
            message: `the app process ${appPid} still runs after SIGKILL`,
          },);
          /**
           Whether the stand-in left `/proc`.
           */
          const gone = await waitForPidGone({
            pid,
            attempts: STOP_POLL.attempts,
          },);
          expect({
            condition: gone,
            message: `the stand-in ffprobe ${pid} still runs after SIGKILL ended app ${appPid}`,
          },);
          return `SIGKILL ended app ${appPid} and stand-in ffprobe ${pid} was gone`;
        },
      },);
    }
  }
  finally {
    await endStandInIfAlive({ pidFile: quitPidFile, },);
    await endStandInIfAlive({ pidFile: killPidFile, },);
  }
}
