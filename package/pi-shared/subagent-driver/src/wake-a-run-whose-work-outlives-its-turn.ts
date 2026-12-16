/**
 The step a launcher takes after its unit ended: an agent that ended its turn while work it started still runs is waited for, then
 resumed with a short note, so the work it left running is read instead of being lost.

 The owner, 2026-11-11: "Ending its turn is good. We don't want unnecessary waste of tokens." An agent may end its turn while a
 build or a reproduction it started keeps running. Before 2026-11-11 the launcher called such a run finished and removed its
 worktree, so a review whose reproduction was still running was never written.

 A process counts as the run's own work only when its working folder is the run's worktree or run folder, or when one whole path
 component of it is the run's own name. A substring match tied five round 211 re-merge launchers to the Kimi review of the same
 branch, whose worktree `pi-kimi-review-<the run's name>-round-<n>` contains that name: they waited on another agent's work and
 would have resumed finished sessions.

 @module
 */

import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { entriesOrNothingIn, } from './newest-finished-run-of-a-name.ts';
import { writtenWordsIn, } from './parse-worktree-launcher-options.ts';
import { PROCESS_ENDED_CODES, } from './process-ended-codes.ts';
import {
  READS_OF_A_PROCESS_FOLDER,
  type ReadsOfAProcessFolder,
} from './reads-of-a-process-folder.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import type {
  LookAtTheRunsWork,
  OwnWorkProcess,
} from './own-work-of-a-run.ts';
import {
  OWN_WORK_NAMED_IN_A_NOTE,
  WOKEN_ABOUT_FILE_NAME,
  namedProcessesIn,
  namedStrangersIn,
  wakePromptOf,
  wokenAboutRecordOf,
} from './the-words-of-a-wake.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 How many times one run's name may be resumed this way. Each resume is a whole session, and a run that ends its turn five times
 while its own work still runs has something to read rather than something to wait out.
 */
export const WAKE_LIMIT = 5;

export {
  OWN_WORK_NAMED_IN_A_NOTE,
  WOKEN_ABOUT_FILE_NAME,
  wakePromptOf,
  wokenAboutRecordOf,
} from './the-words-of-a-wake.ts';

/**
 Milliseconds between two looks at whether the run's own work is still running. A build or a reproduction takes minutes, and
 every look walks the process table once.
 */
export const WORK_POLL_MILLISECONDS = 30_000;

/**
 Seconds this step waits, once the run's unit has ended, for the work the run left running: five minutes, which is the "minutes"
 `WORK_POLL_MILLISECONDS` sizes a build or a reproduction at, counted in ten looks.

 The wait is not the run's own wall clock. On 2026-12-08 a round's launcher held its run's name for an hour after the run's
 summary was written and its unit was gone, because that is what the run's wall clock then allowed: the resumed run of that round
 was started with `--wall-seconds=112800`, so this step could have waited thirty-one hours and twenty minutes for a lock-holding
 process a test of the run had left in its worktree, and nothing would have read what it waited for. Only a stopgap of the
 coordinating session ended it, and a resume of the round was refused `ALREADY RUNNING` meanwhile.

 What the step exists for still fits: work the agent left running is read, and the session is resumed with the note that says
 whether it ended. Past this grace the step says the work still runs and resumes anyway, which is what it did after waiting out the
 wall clock before.

 A wake after that long is cheap and right because the agent, not the launcher, knows whether the process is work: the note hands it
 the process's number, how long it has run, the unit or scope it is in and the head of its command line, and says this is the only wake
 that process gets. So the launcher spends one session on a process nobody can outwait and then leaves the round's name alone, where a
 second and a third wake would spend a session each on the same answer.
 */
export const OWN_WORK_GRACE_SECONDS = 300;

/**
 The variable that gives this step a grace of the caller's own, in seconds, which is the seam a test of a launcher's own exit uses:
 a control that named the shipped five minutes could not be run beside the other cases of its file. It sits beside the package's
 other seams (`PI_RUNS_PROCESS_FOLDER`, `PI_RUNS_FREE_SPACE_BYTES`, `PI_RUNS_FLEX_FLOOR_MILLISECONDS`) and no launcher sets it
 for a run of this machine.
 */
export const OWN_WORK_GRACE_VARIABLE = 'PI_RUNS_OWN_WORK_GRACE_SECONDS';

/**
 The starts a review's run name carries: this package's own `review-`, and the `kimi-review-` of the scratch runs it replaced.
 Each names the review and not the code the review reads, and a review keeps its scratch folder under that name.
 */
const REVIEW_STARTS: readonly string[] = [
  'review-',
  'kimi-review-',
];

/**
 The starts an audit's run name carries, which name the audit and not the code it reads.
 */
const AUDIT_STARTS: readonly string[] = [
  'kimi-audit-',
];

/**
 The options a wake replaces: the prompt its agent reads, the session it continues, and the number of the folder it writes. A
 resumed run that kept a folder number would write into the folder of the run before it, over the summary that run left there.
 */
const REPLACED_BY_A_WAKE: readonly string[] = [
  'prompt',
  'session',
  'run',
];

/**
 Reads the words a launcher is run again with to resume a run's session.

 The prompt and the session are replaced, and the run's folder number is dropped so the resumed run writes a folder of its own and
 never writes over the summary the first run wrote. Every other option is carried with the value the launcher read from it: the
 words are built from what the launcher's own command line parser understood, so an option written attached, detached, twice, or
 after the others reaches the resumed run the same way, and only the three options named above are left out.

 @param commandLine - the launcher's own words

 @param wakePrompt - the note's file, which replaces the run's first prompt

 @param sessionFile - the session file the resumed run continues

 @returns the words for the resumed launch

 @throws WorktreeLauncherOptionsError when a word is no option this launcher reads, or an option it reads has no value

 @example
 ```ts
 const words = wakeResumeWordsOf({ commandLine: ['--name=a', '--prompt=/runs/a-prompt.md'], wakePrompt: '/runs/a-1/wake-prompt.md', sessionFile: '/sessions/a.jsonl', },);
 ```
 */
export function wakeResumeWordsOf({
  commandLine,
  wakePrompt,
  sessionFile,
}: {
  readonly commandLine: readonly string[];
  readonly wakePrompt: string;
  readonly sessionFile: string;
},): readonly string[] {
  return [
    ...writtenWordsIn({
      commandLine,
      leavingOut: REPLACED_BY_A_WAKE,
    },),
    `--prompt=${wakePrompt}`,
    `--session=${sessionFile}`,
  ];
}

/**
 Reads the grace this step gets: the shipped one, or the one the environment names for a test.

 @param environment - the launcher's own environment

 @returns the grace, in seconds

 @example
 ```ts
 const grace = ownWorkGraceSecondsOf({ environment: process.env, },);
 ```
 */
export function ownWorkGraceSecondsOf({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>
},): number {
  /**
   What the environment names, when it names anything.
   */
  const named = environment[OWN_WORK_GRACE_VARIABLE]
    ?.trim();
  if ((named === undefined) || (named === '')) {
    return OWN_WORK_GRACE_SECONDS;
  }
  /**
   The grace as a number, which a word that is no number does not make.
   */
  const asked = Number(named,);
  // A grace that is not a positive, finite number of seconds is no bound, so the shipped one stands rather than a wait that could
  // outlast the work it waits for or not wait at all.
  return ((Number.isFinite(asked,)) && (asked > 0)) ? asked : OWN_WORK_GRACE_SECONDS;
}

/**
 Says how long a wait for a run's own work may last: this step's grace, and never longer than the run's own wall clock, so no wait
 outlives the run whose work it waits for.

 The run's wall clock is no bound of its own: it is the clock of a run that has ended, and it can be a day, which is what a
 launcher waited for the work a finished run had left on 2026-12-08.

 @param environment - the launcher's own environment, which a test names a grace in

 @param wallSeconds - how long the run was allowed to last, in seconds

 @returns how long the wait may last, in milliseconds

 @example
 ```ts
 const wait = workWaitMillisecondsOf({ environment: {}, wallSeconds: 600, },);
 ```
 */
export function workWaitMillisecondsOf({
  environment,
  wallSeconds,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly wallSeconds: number;
},): number {
  return Math.min(
    wallSeconds,
    ownWorkGraceSecondsOf({ environment, },),
  ) * MILLISECONDS_PER_SECOND;
}

/**
 What the step after a unit ended found, and what it did.
 */
export type WakeOutcome =
  | {
    /**
     The run left nothing of its own running, so there is nothing to wake.
     */
    readonly step: 'nothing-to-wake';
  }
    | {
    /**
     The run's own work still runs, and the run was not resumed: its worktree must stay as it is.
     */
      readonly step: 'work-still-runs';

    /**
     What still runs, as the processes this run started.
     */
      readonly ownWork: readonly OwnWorkProcess[];
    }
    | {
    /**
     The run's own work ended, but its session could not be resumed, so its worktree must stay as it is.
     */
      readonly step: 'could-not-resume';

    /**
     What still runs, as the processes this run started.
     */
      readonly ownWork: readonly OwnWorkProcess[];

    /**
     Why the session could not be resumed.
     */
      readonly problem: string;
    }
    | {
    /**
     The run was resumed, and the launcher that resumed it has ended.
     */
      readonly step: 'resumed';

    /**
     The status the resumed launcher ended with, or nothing when a signal ended it.
     */
      readonly status?: number;
    };

/**
 Waits for the run's own work and resumes its session, one wake at a time.

 @param runName - the run's name

 @param wallSeconds - how long the run may last, which the wait never outlasts

 @param wakesSoFar - how many times this run's name has been resumed already

 @param readOwnWork - reads the processes still working for this run

 @param report - where a line about what was done goes

 @param wait - how the wait passes time

 @param now - where the step reads the time

 @param resume - starts the launch that resumes the session

 @param pollMilliseconds - how long between two looks at the run's own work

 @param waitMilliseconds - how long the wait may last, which the launcher sizes from its grace and the run's wall clock

 @returns what the step found and did

 @example
 ```ts
 const outcome = await wakeIfItsOwnWorkOutlivesItsTurn({ runName: 'a', wallSeconds: 600, wakesSoFar: 0, readOwnWork, report, wait, now: Date.now, resume, },);
 ```
 */
export async function wakeIfItsOwnWorkOutlivesItsTurn({
  runName,
  wallSeconds,
  wakesSoFar,
  readOwnWork,
  report,
  wait,
  now,
  resume,
  pollMilliseconds = WORK_POLL_MILLISECONDS,
  waitMilliseconds,
  wokenAbout = [],
}: {
  readonly runName: string;
  readonly wallSeconds: number;
  readonly wakesSoFar: number;
  readonly readOwnWork: () => Promise<LookAtTheRunsWork>;
  readonly report: (line: string) => void;
  readonly wait: (milliseconds: number) => Promise<void>;
  readonly now: () => number;
  readonly resume: (request: {
    readonly stillWorking: readonly OwnWorkProcess[];
    readonly waitedSeconds: number;
  }) => Promise<WakeResumeAnswer>;
  readonly pollMilliseconds?: number;
  readonly waitMilliseconds?: number;
  readonly wokenAbout?: readonly OwnWorkProcess[];
},): Promise<WakeOutcome> {
  /**
   What the run's work answered at the first look.
   */
  const atFirstLook = await readOwnWork();
  // A process that started before this run did is no work of its: one line says so and the step goes on as if it were not there. What
  // it is, and why it may not hold a run, is stated where the look is read (`own-work-of-a-run.ts`).
  /**
   The lines that name the processes that stood there before this run did, one each.
   */
  const strangerLines = namedStrangersIn({
    runName,
    processes: atFirstLook.olderThanTheRun,
  },);
  for (const line of strangerLines) {
    report(line,);
  }
  /**
   The processes this run started that still run.
   */
  const { startedByTheRun, } = atFirstLook;
  if (startedByTheRun.length === 0) {
    return { step: 'nothing-to-wake', };
  }
  /**
   What to tell a reader about those processes.
   */
  const named = namedProcessesIn({ processes: atFirstLook.startedByTheRun, },);
  if (wakesSoFar >= WAKE_LIMIT) {
    report(`${runName}: ended its turn while its own work runs (${named}), and it has been woken ${String(wakesSoFar,)} times, so its worktree is kept and this launch ends`,);
    return {
      step: 'work-still-runs',
      ownWork: atFirstLook.startedByTheRun,
    };
  }
  /**
   The processes still running that no earlier wake of this launch's chain was about.
   */
  const notWokenBeforeTheWait = notWokenAmong({
    processes: atFirstLook.startedByTheRun,
    wokenAbout,
  },);
  // The same processes, after the one wake each was given, still run: the launch ends now, the worktree is kept, and one line names
  // them. Waiting again for a process an agent has already been told about spends the round's name for nothing.
  if (notWokenBeforeTheWait.length === 0) {
    report(`${runName}: the work this run left running has had its one wake and still runs (${named}), so this launch ends and the worktree is kept`,);
    return {
      step: 'work-still-runs',
      ownWork: atFirstLook.startedByTheRun,
    };
  }
  /**
   How long this launch waits for the work before it hands the run back to its agent, in milliseconds.
   */
  const bound = waitMilliseconds ?? workWaitMillisecondsOf({
    environment: {},
    wallSeconds,
  },);
  report(`${runName}: ended its turn while its own work runs (${named}); waiting for it, then resuming the session`,);
  /**
   When the wait began, read once so the note states the seconds this launch really waited and not the bound it was given.
   */
  const waitBeganAt = now();
  /**
   What still runs once the wait is over.
   */
  const leftRunning = await workLeftAfterWaiting({
    readOwnWork,
    wait,
    now,
    deadline: waitBeganAt + bound,
    pollMilliseconds,
  },);
  /**
   How long this launch really waited, in seconds: from the end of the turn to the look that found the work ended, or to the look
   that found it still running at the grace.
   */
  const waitedSeconds = Math.round(
    (now() - waitBeganAt) / MILLISECONDS_PER_SECOND,
  );
  if (leftRunning.length === 0) {
    /**
     What resuming the session answered, for a run whose work has ended: one wake to read its result, as this step always did.
     */
    const ended = await resume({
      stillWorking: [],
      waitedSeconds,
    },);
    return answerOf({
      answer: ended,
      ownWork: [],
    },);
  }
  /**
   The processes still running that no earlier wake of this launch's chain was about, asked again of what is left: one may have
   started since the first look.
   */
  const notWokenYet = notWokenAmong({
    processes: leftRunning,
    wokenAbout,
  },);
  // The same process, after the one wake it was given, still runs: the launch ends, the worktree is kept, and one line names it. No
  // second wake for one process is ever made, because a wake is the agent's own turn spent and the agent has already been told.
  if (notWokenYet.length === 0) {
    report(`${runName}: the work this run left running has had its one wake and still runs (${namedProcessesIn({ processes: leftRunning, },)}), so this launch ends and the worktree is kept`,);
    return {
      step: 'work-still-runs',
      ownWork: leftRunning,
    };
  }
  report(`${runName}: its work still runs after ${String(waitedSeconds,)} s (${namedProcessesIn({ processes: leftRunning, },)}); resuming the session once, which is the only wake that process gets`,);
  /**
   What resuming the session answered, for a run whose work has not ended: one wake, which names each process and the seconds waited.
   */
  const stillRunning = await resume({
    stillWorking: notWokenYet,
    waitedSeconds,
  },);
  return answerOf({
    answer: stillRunning,
    ownWork: leftRunning,
  },);
}

/**
 Reads the processes among those still running that no earlier wake of a launch's chain was about.

 @param processes - the processes still running

 @param wokenAbout - the processes an earlier wake in the chain named

 @returns the processes that have not had a wake

 @example
 ```ts
 const fresh = notWokenAmong({ processes, wokenAbout: [] });
 ```
 */
function notWokenAmong({
  processes,
  wokenAbout,
}: {
  readonly processes: readonly OwnWorkProcess[];
  readonly wokenAbout: readonly OwnWorkProcess[];
},): readonly OwnWorkProcess[] {
  return processes.filter(function isNew(process,) {
    return !wokenAbout.some(function wasNamed(before,) {
      return (before.pid === process.pid) && (before.startedSecondsAfterBoot === process.startedSecondsAfterBoot);
    },);
  },);
}

/**
 What one resume answered, as the step's own answer.

 @param answer - what resuming the session answered

 @param ownWork - the run's work that still runs

 @returns the step's answer

 @example
 ```ts
 const outcome = answerOf({ answer: { resumed: true, status: 0 }, ownWork: [], });
 ```
 */
function answerOf({
  answer,
  ownWork,
}: {
  readonly answer: WakeResumeAnswer;
  readonly ownWork: readonly OwnWorkProcess[];
},): WakeOutcome {
  if (!answer.resumed) {
    return {
      step: 'could-not-resume',
      ownWork,
      problem: answer.problem ?? 'the run names no session file',
    };
  }
  return {
    step: 'resumed',
    ...((answer.status === undefined) ? {} : { status: answer.status, }),
  };
}

/**
 What resuming a session answered.
 */
export type WakeResumeAnswer = {
  /**
   Whether the session was resumed.
   */
  readonly resumed: boolean;

  /**
   The status the resumed launcher ended with, or nothing when a signal ended it.
   */
  readonly status?: number;

  /**
   Why the session could not be resumed, when it could not.
   */
  readonly problem?: string;
};

/**
 Reads what the run's own work still runs when the wait is over.

 The wait never outlives the deadline it was given, and a look that finds nothing ends it at once.

 @param readOwnWork - reads the processes still working for this run

 @param wait - how the wait passes time

 @param now - where the wait reads the time

 @param deadline - when the wait must be over, as milliseconds since the epoch

 @param pollMilliseconds - how long between two looks

 @returns the processes this run started that still run

 @example
 ```ts
 const left = await workLeftAfterWaiting({ readOwnWork, wait, now: Date.now, deadline: 1_000, pollMilliseconds: 30_000, },);
 ```
 */
async function workLeftAfterWaiting({
  readOwnWork,
  wait,
  now,
  deadline,
  pollMilliseconds,
}: {
  readonly readOwnWork: () => Promise<LookAtTheRunsWork>;
  readonly wait: (milliseconds: number) => Promise<void>;
  readonly now: () => number;
  readonly deadline: number;
  readonly pollMilliseconds: number;
},): Promise<readonly OwnWorkProcess[]> {
  /* oxlint-disable eslint/no-await-in-loop -- a look, then a wait, then the next look: the look is what tells this wait whether
     the run's own work ended. See doc/lint/sequential-awaits.md. */
  for (;;) {
    /**
     How much of the wait is left.
     */
    const left = deadline - now();
    if (left <= 0) {
      return (await readOwnWork()).startedByTheRun;
    }
    /**
     How long this wait lasts: the interval, cut to what the deadline leaves.
     */
    const betweenLooks = Math.min(
      pollMilliseconds,
      left,
    );
    /**
     How long this wait lasts, which is never nothing: a wait of no milliseconds would look again at once.
     */
    const thisWait = Math.max(
      1,
      betweenLooks,
    );
    await wait(thisWait,);
    /**
     What the run's own work still runs.
     */
    const working = (await readOwnWork()).startedByTheRun;
    if (working.length === 0) {
      return working;
    }
    if (now() >= deadline) {
      return working;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
}
