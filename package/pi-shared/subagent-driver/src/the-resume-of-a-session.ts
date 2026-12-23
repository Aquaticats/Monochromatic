/**
 The step that resumes one run's session after its turn ended: the session file its summary names, the note the agent reads, the
 record of the processes that wake named, and the typed request that starts the shared start sequence again.

 It stands in a file of its own because the step after a unit ended had outgrown the lines a file is allowed, and because a resume is
 the one thing here that spends a whole session of the owner's own: it reads best on its own page.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';
import type {
  NO_CLOCK,
  OwnWorkProcess,
} from './own-work-of-a-run.ts';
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
import type {
  WorktreeStartRequest,
  WorktreeWakeStart,
} from './worktree-start-request.ts';
import type { WakeResumeAnswer, } from './wake-a-run-whose-work-outlives-its-turn.ts';

/**
 Writes the note a resumed agent reads, the record of the processes that wake named, and starts the shared start sequence with the
 typed request that repeats this run.

 @param wake - the run's typed settings, its placement and the shared start sequence the wake calls

 @param runFolder - this run's own folder, where the note and its record are written

 @param runsFolder - folder the driver writes one run folder per run into

 @param wakesSoFar - how many times this run's name has been resumed after its turn ended

 @param stillWorking - the processes this run started that still run at the grace

 @param waitedSeconds - how long the launcher really waited for them, in seconds

 @param runStartedSecondsAfterBoot - the clock this launch classified the work against, which the record carries

 @returns what resuming the session answered

 @example
 ```ts
 const answer = await resumeTheSession({ wake, runFolder: '/runs/a-1', runsFolder: '/runs', wakesSoFar: 0, stillWorking: [], waitedSeconds: 300, runStartedSecondsAfterBoot: 1_000, },);
 ```
 */
export async function resumeTheSession({
  wake,
  runFolder,
  runsFolder,
  wakesSoFar,
  stillWorking,
  waitedSeconds,
  runStartedSecondsAfterBoot,
}: {
  readonly wake: WorktreeWakeStart;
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
      // The session lookup joins this name onto the runs folder, so it takes the folder's name rather than its full path.
      runFolder: basename(runFolder,),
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
     The typed request the shared start sequence is called with: this run's settings, its placement, the note as its prompt, the
     summary's session file and the next wake count, with no run number so the resumed run takes a folder of its own.
     */
    const request: WorktreeStartRequest = {
      options: {
        ...wake.options,
        promptFile: wakePrompt,
      },
      session: sessionFile,
      placement: {
        ...wake.placement,
        lines: [],
      },
      wakesSoFar: wakesSoFar + 1,
    };
    try {
      /**
       What the resumed launch answered.
       */
      const resumed = await wake.start(request,);
      return {
        resumed: true,
        status: resumed.status,
      };
    }
    catch (error) {
      // A direct start that throws is the same answer a launched process that ended without a status gave, so the wake reports
      // the status it ended with rather than taking the launcher down with it.
      console.error(error,);
      return {
        resumed: true,
        status: 1,
      };
    }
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
