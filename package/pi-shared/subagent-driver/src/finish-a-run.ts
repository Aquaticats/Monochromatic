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
import { writeTheMarkdownLineBreaksOfAFinishedRun, } from './fixing-the-line-breaks-of-a-runs-markdown.ts';
import { writeThePnpmLockCheckOfAFinishedRun, } from './writing-the-pnpm-lock-check-of-a-finished-run.ts';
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
import { resumeTheSession, } from './the-resume-of-a-session.ts';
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
  type WakeOutcome,
  type WakeResumeAnswer,
  wakeIfItsOwnWorkOutlivesItsTurn,
  wakeResumeWordsOf,
  workWaitMillisecondsOf,
} from './wake-a-run-whose-work-outlives-its-turn.ts';
import {
  type LookAtTheRunsWork,
  type OwnWorkProcess,
  NO_CLOCK,
  lookAtTheRunsWork,
  theEarlierRunClock,
  uptimeSecondsIn,
} from './own-work-of-a-run.ts';
import {
  processesAtTheirFolders,
  processesStillWorkingFor,
} from './processes-in-a-runs-folders.ts';
import {
  NO_PROMPT_FILE,
  WOKEN_ABOUT_FILE_NAME,
  clockRecordedFor,
  describeOwnWorkProcess,
  wakePromptOf,
  wokenAboutIn,
  wokenAboutRecordOf,
} from './the-words-of-a-wake.ts';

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
   The commit or branch the run's branch began at, which the Markdown step reads the branch's changed files against.
   */
  readonly base: string;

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

   The sentinel {@link NO_CLOCK} means the clock could not be read, and then every process standing in the run's folders reads as
   the run's own.
   */
  readonly runStartedSecondsAfterBoot?: number | typeof NO_CLOCK;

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
async function ownWorkStillRunning({
  request,
  runStartedSecondsAfterBoot,
}: {
  readonly request: FinishRequest;
  readonly runStartedSecondsAfterBoot: number | typeof NO_CLOCK;
},): Promise<LookAtTheRunsWork> {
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
    runStartedSecondsAfterBoot,
  },);
}

/**
 Finishes one run: reads why it ended, wakes an agent whose own work outlived its turn, and decides what becomes of its worktree.

 A run that is resumed answers with the status the resumed launcher ended with; every other run answers with the status its unit
 ended with.

 @param finishing - the run, its worktree, its scratch folder, how it ended, and the seams a test replaces

 @returns the status the launcher exits with

 @example
 ```ts
 const finished = await finishTheRun({ runName: 'a', runFolder: '/runs/a-1', unitStatus: 0, unitEnded: true, agentScratchFolder: '/home/a/temp/agent', wallSeconds: 600, readOnlyInMain: false, worktree: '/repo/.claude/worktrees/pi-a', checkoutFolder: '/repo', processFolder: '/proc', runsFolder: '/runs', commandLine: [], launcherEntry: '/pkg/src/start-pi-run-in-a-worktree.ts', wakesSoFar: 0, environment: process.env, git, run, report: console.log, wait, now: Date.now, },);
 ```
 */
export async function finishTheRun(finishing: FinishRequest,): Promise<FinishedRun> {
  /**
   What an earlier wake of this launch's chain named: the clock the first launcher of the run read, and the processes that have had
   their one wake.
   */
  const wokenAbout = await wokenAboutIn({
    promptFile: finishing.promptFile ?? NO_PROMPT_FILE,
  },);
  /**
   Whether the record this launch found carries no clock of the run before it at all: no record file, or a record whose first line
   names no `run-start`.
   */
  const recordCarriesNoClock = (typeof wokenAbout.runStartedSecondsAfterBoot) === 'symbol';
  /**
   Whether this launch is a resumed one, which a wake started: `PI_RUN_WAKES` above zero is what both this package's wake and
   `main`'s set.
   */
  const isAResumedLaunch = finishing.wakesSoFar > 0;
  /**
   The clock this launch classifies a process against: the earlier of its own and the one that wake recorded.

   A resumed launch that finds no clock in the record cannot know when its run began: `main`'s launcher resumes a session and writes
   no record at all, and a record written before this round carries none. Every process such a launch then read as younger than its own
   clock would be a stranger, and a stranger holds neither the worktree nor the scratch folder, so a clean worktree with the ignored
   files the run copied into it would be removed under a process that keeps running. So that launch classifies against
   {@link NO_CLOCK}, which `lookAtTheRunsWork` reads as every process being the run's own: a launch that cannot know when its run
   began keeps what the run left.
   */
  const runStartedSecondsAfterBoot = theEarlierRunClock({
    own: (isAResumedLaunch && recordCarriesNoClock)
      ? NO_CLOCK
      : (finishing.runStartedSecondsAfterBoot ?? NO_CLOCK),
    recorded: wokenAbout.runStartedSecondsAfterBoot,
  });
  /**
   What this step is given, with that clock in place of the launcher's own.
   */
  const request: FinishRequest = {
    ...finishing,
    runStartedSecondsAfterBoot,
  };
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
        return await ownWorkStillRunning({
          request,
          runStartedSecondsAfterBoot,
        },);
      },
      report: request.report,
      wait: request.wait,
      now: request.now,
      // The processes an earlier wake of this launch's chain named, which have had their one wake and are never woken about again.
      wokenAbout: wokenAbout.processes,
      resume: async function resume({
        stillWorking,
        waitedSeconds,
      },): Promise<WakeResumeAnswer> {
        return await resumeTheSession({
          commandLine: request.commandLine,
          launcherEntry: request.launcherEntry,
          environment: request.environment,
          runFolder: request.runFolder,
          runsFolder: request.runsFolder,
          wakesSoFar: request.wakesSoFar,
          stillWorking,
          waitedSeconds,
          runStartedSecondsAfterBoot,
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
   What the run's own work still runs, read again for the two steps below.
   */
  const runStartedByTheRun = (await ownWorkStillRunning({
    request,
    runStartedSecondsAfterBoot,
  },)).startedByTheRun;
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
    ownWorkStillRuns: runStartedByTheRun.length > 0,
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

  // The Markdown the branch changed is fixed and committed before the worktree is weighed, so a clean worktree made clean by that
  // commit is still removed as it was before, and a failure leaves the worktree as it would have been. The step runs in the
  // launcher, outside the run's unit, and answers with at most one line the run's summary carries beside its own fields.
  await writeTheMarkdownLineBreaksOfAFinishedRun({
    runName: request.runName,
    runFolder: request.runFolder,
    base: request.base,
    worktree: request.worktree,
    checkoutFolder: request.checkoutFolder,
    readOnlyInMain: request.readOnlyInMain,
    unitStatus: request.unitStatus,
    ...((endReason === undefined) ? {} : { endReason, }),
    git: request.git,
    run: request.run,
    report: request.report,
  },);

  // The branch's manifests and lockfile are read after the Markdown step and before the worktree is weighed, so the line names a
  // disagreement in the branch's own commits whatever the run's ending.
  await writeThePnpmLockCheckOfAFinishedRun({
    runName: request.runName,
    runFolder: request.runFolder,
    base: request.base,
    worktree: request.worktree,
    readOnlyInMain: request.readOnlyInMain,
    git: request.git,
    report: request.report,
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
