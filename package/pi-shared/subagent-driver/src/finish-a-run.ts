/**
 What a launcher does once its unit has ended: the wake of an agent whose own work outlived its turn, what becomes of the worktree,
 and what becomes of the run's scratch folder under `${HOME}/temp/agent`, which is cleared before the worktree is weighed so that
 no worktree step can skip it.

 The step is kept apart from the launcher that starts the unit so it can be read alone: it is where a run is resumed, where a
 worktree may be removed, and where a scratch folder is cleared beside its `keep/`, and each of the three turns on what the run
 left running.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { reportAStartThatEndedWithoutARun, } from './a-start-that-ended-without-a-run.ts';
import { errorCodeOf, } from './error-code-of.ts';
import {
  endReasonIn,
  onABranchNow,
  statusOf,
} from './end-of-a-run.ts';
import {
  type RunCommand,
  type ShownCommandEnding,
  runCommandShowingItsOutput,
} from './run-command.ts';
import { lastOfPiStandardError, } from './last-of-pi-standard-error.ts';
import {
  SessionFileUnreadableError,
  sessionFileOfRun,
} from './session-file-of-a-run.ts';
import { clearScratchFolderOfARun, } from './scratch-folder-of-a-run.ts';
import {
  type GitRunner,
  removeWorktree,
  worktreeOutcomeOf,
} from './worktree-of-a-run.ts';
import {
  OWN_WORK_NAMED_IN_A_NOTE,
  WOKEN_ABOUT_FILE_NAME,
  type WakeOutcome,
  type WakeResumeAnswer,
  processesAtTheirFolders,
  processesStillWorkingFor,
  wakeIfItsOwnWorkOutlivesItsTurn,
  wakePromptOf,
  wakeResumeWordsOf,
  workWaitMillisecondsOf,
  wokenAboutRecordOf,
} from './wake-a-run-whose-work-outlives-its-turn.ts';
import {
  type LookAtTheRunsWork,
  type OwnWorkProcess,
  describeOwnWorkProcess,
  lookAtTheRunsWork,
  uptimeSecondsIn,
} from './own-work-of-a-run.ts';

/**
 The code the operating system gives a path that is not there, which a launch no wake started answers for the record a wake leaves.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 End reasons whose cause only Pi's own words give: Pi left the run, whether it had taken the prompt (`pi-exited`) or left before it
 took it on any start (`pi-exited-before-prompt`).
 */
const END_REASONS_ONLY_PI_EXPLAINS: ReadonlySet<string> = new Set<string>([
  'pi-exited',
  'pi-exited-before-prompt',
]);

/**
 What finishing one run needs.
 */
export type FinishRequest = {
  /**
   The run's name.
   */
  readonly runName: string;

  /**
   Where the driver wrote this run.
   */
  readonly runFolder: string;

  /**
   Folder the runs live in, which a resumed run's session file is read from.
   */
  readonly runsFolder: string;

  /**
   The status the run's unit ended with, which this step answers with unless the run was resumed.
   */
  readonly unitStatus: number;

  /**
   Whether the manager answered that the unit is not running, which is what a run's end is for its scratch folder: a launcher
   whose own wait gave up leaves the folder whole.
   */
  readonly unitEnded: boolean;

  /**
   The folder every run's scratch lives in, which is absolute: the home directory of the run plus `temp/agent`.
   */
  readonly agentScratchFolder: string;

  /**
   How long the run may last, which bounds the wait for its own work.
   */
  readonly wallSeconds: number;

  /**
   Whether the run works in the checkout itself, which is never resumed and never removed.
   */
  readonly readOnlyInMain: boolean;

  /**
   The worktree the run worked in.
   */
  readonly worktree: string;

  /**
   The checkout whose worktrees the launcher makes.
   */
  readonly checkoutFolder: string;

  /**
   The folder holding one entry per process, `/proc` on a Linux machine.
   */
  readonly processFolder: string;

  /**
   The launcher's own words, which a resumed run is started with again.
   */
  readonly commandLine: readonly string[];

  /**
   The launcher's entry, which the resumed run is started by.
   */
  readonly launcherEntry: string;

  /**
   How many times this run's name has been resumed after its turn ended.
   */
  readonly wakesSoFar: number;

  /**
   The environment the resumed launcher gets.
   */
  readonly environment: NodeJS.ProcessEnv;

  /**
   How one git question is asked.
   */
  readonly git: GitRunner;

  /**
   How one command is run, which a test replaces.
   */
  readonly run: RunCommand;

  /**
   Where a line about what was done goes.
   */
  readonly report: (line: string) => void;

  /**
   How a wait passes time.
   */
  readonly wait: (milliseconds: number) => Promise<void>;

  /**
   Where the step reads the time.
   */
  readonly now: () => number;

  /**
   The clock the machine booted at, as it read when this run's launcher asked its unit to start: the boot clock every process's
   start is on, which tells the work this run started from the work that merely stands where it worked.
   */
  readonly runStartedSecondsAfterBoot?: number;

  /**
   The prompt file this launch was given, which for a launch resumed by a wake is the note of the run before it: the note's own folder
   is where that wake left the processes it named, so a second launch of the same chain knows which of them has had its one wake.
   */
  readonly promptFile?: string;
};

/**
 What finishing one run answered.
 */
export type FinishedRun = {
  /**
   The status the launcher exits with.
   */
  readonly status: number;
};

/**
 Reads the processes working in one run's own folders, split by whether this run started them.

 A process that started before this run did is no work of its: on 2026-12-08 a lock-holding process a test of one round had left in
 that round's worktree during its first run was read as the work of the two runs after it, and each of their launchers waited hours for
 it. So the split is made here, once, and every step that acts on the run's work reads the half that is really the run's.

 @param request - the run, the folder its process table is read from, and the boot clock its start was read on

 @returns the processes this run started, and the ones that stood there before it did

 @example
 ```ts
 const look = await ownWorkStillRunning(request,);
 ```
 */
async function ownWorkStillRunning(request: FinishRequest,): Promise<LookAtTheRunsWork> {
  /**
   The processes whose working folder is the run's, as the folder read named them.
   */
  const matching = processesStillWorkingFor({
    runName: request.runName,
    // A run that works in the checkout itself has the whole checkout as its worktree, and every other session works there too: only
    // its run folder and a folder carrying its own name count as its own work.
    worktree: request.readOnlyInMain ? '' : request.worktree,
    runFolder: request.runFolder,
    processes: await processesAtTheirFolders({ processFolder: request.processFolder, },),
    excludingPid: process.pid,
  },);
  return await lookAtTheRunsWork({
    matching: matching.map(function asProcess(entry,) {
      /**
       The words of the `pid command` entry the folder read answered.
       */
      const [pid, ...command] = entry.split(' ',);
      return {
        pid: Number(pid,),
        command: command.join(' ',),
      };
    },),
    processFolder: request.processFolder,
    uptimeSeconds: await uptimeSecondsIn({ processFolder: request.processFolder, },),
    runStartedSecondsAfterBoot: request.runStartedSecondsAfterBoot,
  },);
}

/**
 Reads the processes an earlier wake of this launch's chain named, from the note that launch was started with.

 A wake writes its note into the run folder of the run before it, and it names every process it was about. The launch that continues
 that note holds it as its own prompt file, so the note's folder is where this reads them: a process named there has had its one wake.

 @param promptFile - the prompt file this launch was given, when it was given one

 @returns the processes that wake named, and none when this launch was not started by a wake

 @example
 ```ts
 const named = await wokenAboutIn({ promptFile: '/runs/a-1/wake-prompt.md', });
 ```
 */
async function wokenAboutIn({
  promptFile,
}: {
  readonly promptFile?: string;
},): Promise<readonly OwnWorkProcess[]> {
  if (promptFile === undefined) {
    return [];
  }
  /**
   The record that wake left beside its note.
   */
  const file = join(
    dirname(promptFile,),
    WOKEN_ABOUT_FILE_NAME,
  );
  try {
    /**
     What the record holds: one process per line, as its number and the boot clock it started on.
     */
    const shown = await readFile(
      file,
      'utf8',
    );
    return shown.split('\n',)
      .filter(function isALine(line,) {
        return line.trim() !== '';
      },)
      .flatMap(function asProcess(line,): readonly OwnWorkProcess[] {
        /**
         The two numbers the line carries.
         */
        const [pid, started] = line.trim()
          .split(' ',);
        /**
         The process number, and when it started.
         */
        const number = Number(pid,);
        const startedSecondsAfterBoot = Number(started,);
        if ((!Number.isFinite(number,)) || (!Number.isFinite(startedSecondsAfterBoot,))) {
          return [];
        }
        return [{
          pid: number,
          command: '',
          commandHead: '',
          ageSeconds: 0,
          unitName: '',
          startedSecondsAfterBoot,
        },];
      },);
  }
  catch (error) {
    // A launch that no wake started has no such record, which is the empty answer; any other refusal would hide what that wake said.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}

/**
 Reads the note a resumed agent gets and starts the launcher that carries it.

 @param request - the run being finished

 @param stillWorking - the run's own work that still runs

 @returns what resuming the session answered

 @example
 ```ts
 const answer = await resumeTheSession({ request, stillWorking: [], },);
 ```
 */
async function resumeTheSession({
  request,
  stillWorking,
  waitedSeconds,
}: {
  readonly request: FinishRequest;
  readonly stillWorking: readonly OwnWorkProcess[];
  readonly waitedSeconds: number;
},): Promise<WakeResumeAnswer> {
  try {
    /**
     The session file the finished run's summary names, which is what a resumed run continues.
     */
    const sessionFile = await sessionFileOfRun({
      runsFolder: request.runsFolder,
      runFolder: request.runFolder,
    },);
    /**
     Where the note the resumed agent reads is written.
     */
    const wakePrompt = join(
      request.runFolder,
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
        request.runFolder,
        WOKEN_ABOUT_FILE_NAME,
      ),
      wokenAboutRecordOf({ processes: stillWorking, },),
      { encoding: 'utf8', },
    );
    /**
     What the resumed launch answered.
     */
    const resumed: ShownCommandEnding = await runCommandShowingItsOutput({
      command: process.execPath,
      words: [
        request.launcherEntry,
        ...wakeResumeWordsOf({
          commandLine: request.commandLine,
          wakePrompt,
          sessionFile,
        },),
      ],
      environment: {
        ...request.environment,
        PI_RUN_WAKES: String(request.wakesSoFar + 1,),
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

/**
 Finishes one run: reads why it ended, wakes an agent whose own work outlived its turn, and decides what becomes of its worktree.

 A run that is resumed answers with the status the resumed launcher ended with; every other run answers with the status its unit
 ended with.

 @param request - the run, its worktree, its scratch folder, how it ended, and the seams a test replaces

 @returns the status the launcher exits with

 @example
 ```ts
 const finished = await finishTheRun({ runName: 'a', runFolder: '/runs/a-1', unitStatus: 0, unitEnded: true, agentScratchFolder: '/home/a/temp/agent', wallSeconds: 600, readOnlyInMain: false, worktree: '/repo/.claude/worktrees/pi-a', checkoutFolder: '/repo', processFolder: '/proc', runsFolder: '/runs', commandLine: [], launcherEntry: '/pkg/src/start-pi-run-in-a-worktree.ts', wakesSoFar: 0, environment: process.env, git, run, report: console.log, wait, now: Date.now, },);
 ```
 */
export async function finishTheRun(request: FinishRequest,): Promise<FinishedRun> {
  /**
   Why the run ended, or nothing when it wrote no summary.
   */
  const { endReason, } = await endReasonIn({ folder: request.runFolder, },);

  // A run whose unit failed says how its start ended, in the line the start left: a driver that stopped before it could write a
  // summary leaves nothing else, and the launcher's own output is where a caller of a start looks.
  if (request.unitStatus !== 0) {
    await reportAStartThatEndedWithoutARun({
      runFolder: request.runFolder,
      report: request.report,
    },);
  }

  /**
   What the step after the unit ended found and did, which is nothing at all for a run that ended for any reason but finishing
   its turn.
   */
  const wake: WakeOutcome = ((endReason === 'idle') && (!request.readOnlyInMain))
    ? await wakeIfItsOwnWorkOutlivesItsTurn({
      runName: request.runName,
      wallSeconds: request.wallSeconds,
      wakesSoFar: request.wakesSoFar,
      // The wait is this step's own grace and never the run's wall clock: the run has ended, its record is written and its unit is
      // gone, so a process it left working may not hold the launcher, and the round's name, for the hours a wall clock allows
      // (`wake-a-run-whose-work-outlives-its-turn.ts`, `OWN_WORK_GRACE_SECONDS`).
      waitMilliseconds: workWaitMillisecondsOf({
        environment: request.environment,
        wallSeconds: request.wallSeconds,
      },),
      readOwnWork: async function readOwnWork() {
        return await ownWorkStillRunning(request,);
      },
      report: request.report,
      wait: request.wait,
      now: request.now,
      // The processes an earlier wake of this launch's chain named, which have had their one wake and are never woken about again.
      wokenAbout: await wokenAboutIn({ ...((request.promptFile === undefined) ? {} : { promptFile: request.promptFile }) },),
      resume: async function resume({ stillWorking, waitedSeconds, },): Promise<WakeResumeAnswer> {
        return await resumeTheSession({
          request,
          stillWorking,
          waitedSeconds,
        },);
      },
    },)
    : { step: 'nothing-to-wake', };

  if ((wake.step === 'could-not-resume') || (wake.step === 'work-still-runs')) {
    request.report(`${request.runName}: the agent was not resumed (${(wake.step === 'could-not-resume') ? wake.problem : 'its work still runs'})`,);
  }
  if (wake.step === 'resumed') {
    request.report(`${request.runName}: resumed run ended with status ${String(wake.status,)}`,);
    return { status: (wake.status === 0) ? 0 : (wake.status ?? 1), };
  }
  /**
   What the run's own work still runs, which keeps the worktree as it is while it does.
   */
  const ownWorkLeftRunning = ((wake.step === 'could-not-resume') || (wake.step === 'work-still-runs'))
    ? wake.ownWork
    : [];

  // The run's scratch folder goes before the worktree is weighed, because nothing in it may be skipped by a worktree step that
  // fails: what the agent left beside its `keep/` is a build folder, a checkout or a fixture repository that nothing needs once the
  // run has ended, and leaving it was what put 346 folders under `~/temp/agent` by 2026-11-27 (issue 6618). What stays is the
  // report, the logs and the measurements a reader of the report needs, and a run that is resumed finds them because its `keep/`
  // was never touched.
  /**
   What became of the run's scratch folder.
   */
  const scratch = await clearScratchFolderOfARun({
    agentScratchFolder: request.agentScratchFolder,
    runsFolder: request.runsFolder,
    runFolder: request.runFolder,
    runName: request.runName,
    unitEnded: request.unitEnded,
    // Read here rather than taken from the wake above: the wake weighs a run's own work only for one that finished its turn, and a
    // run that ended on a cap or an error may still have a build in the folder that writes into its scratch by absolute path.
    ownWorkStillRuns: (await ownWorkStillRunning(request,)).startedByTheRun.length > 0,
    processFolder: request.processFolder,
  },);
  request.report(`${request.runName}: ${scratch.line}`,);

  /**
   Whether the worktree's HEAD is a branch.
   */
  const onABranch = await onABranchNow({
    readOnlyInMain: request.readOnlyInMain,
    run: request.run,
    worktree: request.worktree,
  },);

  /**
   What is to be done with the worktree, which is nothing while the run's own work still runs in it: a removal would take the
   folder of a build or a reproduction the run left working, and a wake would have nothing to return to.
   */
  const outcome = (ownWorkLeftRunning.length > 0)
    ? {
      action: 'keep' as const,
      line: `worktree kept, the run's own work still runs in it (${ownWorkLeftRunning.slice(
        0,
        OWN_WORK_NAMED_IN_A_NOTE,
      )
        .map(function described(process,) {
          return describeOwnWorkProcess({ process, },);
        },)
        .join('; ',)})`,
    }
    : worktreeOutcomeOf({
      readOnlyInMain: request.readOnlyInMain,
      ...(endReason === undefined ? {} : { endReason, }),
      onABranch,
      ...await statusOf({
        readOnlyInMain: request.readOnlyInMain,
        ...(endReason === undefined ? {} : { endReason, }),
        onABranch,
        run: request.run,
        worktree: request.worktree,
      },),
    },);
  if (outcome.action === 'keep') {
    request.report(`${request.runName}: ${outcome.line}`,);
  }
  if (outcome.action === 'remove') {
    request.report(`${request.runName}: ${await removeWorktree({
      git: request.git,
      checkoutFolder: request.checkoutFolder,
      worktree: request.worktree,
    },)}`,);
  }
  // A run whose Pi left before the run got going is the one ending whose reason only Pi can give: a load failure, a refused
  // provider, a missing module all reach its standard error and nothing else. It is reported last, because a batch's one line
  // per entry is the last line of what a start printed, and `status 1 Memory peak: 12M` was what it said instead.
  if ((request.unitStatus !== 0) && ((endReason === undefined) || END_REASONS_ONLY_PI_EXPLAINS.has(endReason,))) {
    /**
     Where the driver kept what Pi printed.
     */
    const standardErrorFile = join(
      request.runFolder,
      'stderr.log',
    );
    /**
     The last of what Pi printed, and the reason among it.
     */
    const piStandardError = await lastOfPiStandardError({
      file: standardErrorFile,
    },);
    /**
     The lines Pi printed, in the order it printed them.
     */
    const piLines = piStandardError.lines;
    /**
     Whether Pi printed anything at all, which a run whose Pi never started did not.
     */
    const piSaidSomething = (piLines.length > 0);
    if (piSaidSomething) {
      request.report(`${request.runName}: the last of what Pi printed, from ${standardErrorFile}:`,);
      for (const line of piLines) {
        request.report(line,);
      }
      if (piStandardError.reason !== undefined) {
        request.report(`Pi's own reason: ${piStandardError.reason}`,);
      }
    }
  }
  return { status: request.unitStatus, };
}
