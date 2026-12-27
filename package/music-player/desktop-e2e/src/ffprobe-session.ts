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
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { runCommand, } from './command.ts';
import type { RunContext, } from './context.ts';
import { expect, } from './errors.ts';
import { dialogSaysReading, } from './ffprobe-dialog-reading.ts';
import {
  showOrdinaryFileDetails,
  showRefusedFileDetails,
} from './ffprobe-session-details.ts';
import {
  endStandInIfAlive,
  recordedExitCode,
  runningStandInPid,
} from './ffprobe-session-end.ts';
import { startFfprobeSession, } from './ffprobe-session-steps.ts';
import {
  APP_WRAPPER_FILE,
  buildFfprobeLibrary,
  ORDINARY_FILE_NAME,
  writeExitStatusWrapper,
  writeFfprobeStandIn,
} from './ffprobe-stand-in.ts';
import { waitForPidGone, } from './music-folder-cache-probes.ts';
import { quitAndWaitProcessGone, } from './quit-and-wait-process-gone.ts';
import { restoredOnExit, } from './restore-on-exit.ts';
import {
  EFFECT_SETTLE_MS,
  STOP_POLL,
} from './timing.ts';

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
  /**
   Directory of the desktop app, which holds the fixture the refused copy is made from.
   */
  const appDir = context.config.appDir;
  await buildFfprobeLibrary({
    appDir,
    library,
  },);
  await mkdir(
    binDir,
    { recursive: true, },
  );
  await writeFfprobeStandIn({ binDir, },);
  await writeExitStatusWrapper({ path: wrapperPath, },);
  recorder.setGroup('ffprobe',);
  /**
   Ends the stand-ins when a check failed before the app could end them.
   */
  await using _standInCleanup = restoredOnExit(async function endStandIns(): Promise<void> {
    await endStandInIfAlive({ pidFile: quitPidFile, },);
    await endStandInIfAlive({ pidFile: killPidFile, },);
  },);
  {
    /**
     The session whose app quits with Ctrl+Q.
     */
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
        const pid = await runningStandInPid({
          pidFile: quitPidFile,
          when: 'after the refused file entered the reading state',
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
        const pid = await runningStandInPid({
          pidFile: quitPidFile,
          when: 'before Ctrl+Q',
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
    /**
     The session whose app is killed with SIGKILL.
     */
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
        const pid = await runningStandInPid({
          pidFile: killPidFile,
          when: 'before SIGKILL',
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
