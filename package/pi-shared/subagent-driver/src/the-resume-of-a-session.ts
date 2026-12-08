/**
 The step that resumes one run's session after its turn ended: the session file its summary names, the note the agent reads, the
 record of the processes that wake named, and the launcher it starts again.

 It stands in a file of its own because the step after a unit ended had outgrown the lines a file is allowed, and because a resume is
 the one thing here that spends a whole session of the owner's own: it reads best on its own page.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import type {
  NO_CLOCK,
  OwnWorkProcess,
} from './own-work-of-a-run.ts';
import {
  runCommandShowingItsOutput,
  type ShownCommandEnding,
} from './run-command.ts';
import {
  SessionFileUnreadableError,
  sessionFileOfRun,
} from './session-file-of-a-run.ts';
import {
  WOKEN_ABOUT_FILE_NAME,
  clockRecordedFor,
  wakePromptOf,
  wokenAboutRecordOf,
} from './the-words-of-a-wake.ts';
import {
  type WakeResumeAnswer,
  wakeResumeWordsOf,
} from './wake-a-run-whose-work-outlives-its-turn.ts';

/**
 Writes the note a resumed agent reads, the record of the processes that wake named, and starts the launcher that carries them.

 @param commandLine - the launcher's own words, which a resumed run is started with again

 @param launcherEntry - the launcher's entry, which the resumed run is started by

 @param environment - the environment the resumed launcher gets

 @param runFolder - this run's own folder, where the note and its record are written

 @param runsFolder - folder the driver writes one run folder per run into

 @param wakesSoFar - how many times this run's name has been resumed after its turn ended

 @param stillWorking - the processes this run started that still run at the grace

 @param waitedSeconds - how long the launcher really waited for them, in seconds

 @param runStartedSecondsAfterBoot - the clock this launch classified the work against, which the record carries

 @returns what resuming the session answered

 @example
 ```ts
 const answer = await resumeTheSession({ commandLine: [], launcherEntry: '/pkg/src/start-pi-run-in-a-worktree.ts', environment: process.env, runFolder: '/runs/a-1', runsFolder: '/runs', wakesSoFar: 0, stillWorking: [], waitedSeconds: 300, runStartedSecondsAfterBoot: 1_000, },);
 ```
 */
export async function resumeTheSession({
  commandLine,
  launcherEntry,
  environment,
  runFolder,
  runsFolder,
  wakesSoFar,
  stillWorking,
  waitedSeconds,
  runStartedSecondsAfterBoot,
}: {
  readonly commandLine: readonly string[];
  readonly launcherEntry: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly runFolder: string;
  readonly runsFolder: string;
  readonly wakesSoFar: number;
  readonly stillWorking: readonly OwnWorkProcess[];
  readonly waitedSeconds: number;
  readonly runStartedSecondsAfterBoot: number | typeof NO_CLOCK;
},): Promise<WakeResumeAnswer> {
  try {
    /**
     The session file the finished run's summary names, which is what a resumed run continues.
     */
    const sessionFile = await sessionFileOfRun({
      runsFolder,
      runFolder,
    },);
    /**
     Where the note the resumed agent reads is written.
     */
    const wakePrompt = join(
      runFolder,
      'wake-prompt.md',
    );
    await writeFile(
      wakePrompt,
      wakePromptOf({
        stillWorking,
        waitedSeconds,
      },),
      { encoding: 'utf8', },
    );
    // The record of what the note was about stands beside it, so the launch that continues this note knows each of those processes
    // has had its one wake: no process is ever woken about twice.
    await writeFile(
      join(
        runFolder,
        WOKEN_ABOUT_FILE_NAME,
      ),
      wokenAboutRecordOf({
        // The clock this launch classified the work against, so the launch that continues this note classifies it the same way.
        runStartedSecondsAfterBoot: clockRecordedFor({
          runStartedSecondsAfterBoot,
        },),
        processes: stillWorking,
      },),
      { encoding: 'utf8', },
    );
    /**
     What the resumed launch answered.
     */
    const resumed: ShownCommandEnding = await runCommandShowingItsOutput({
      command: process.execPath,
      words: [
        launcherEntry,
        ...wakeResumeWordsOf({
          commandLine,
          wakePrompt,
          sessionFile,
        },),
      ],
      environment: {
        ...environment,
        PI_RUN_WAKES: String(wakesSoFar + 1,),
      },
    },);
    return {
      resumed: true,
      ...((resumed.status === undefined) ? {} : { status: resumed.status, }),
    };
  }
  catch (error) {
    // A run whose summary names no session cannot be resumed; its worktree is kept because its work may still be there.
    if (error instanceof SessionFileUnreadableError) {
      return {
        resumed: false,
        problem: error.message,
      };
    }
    throw error;
  }
}
