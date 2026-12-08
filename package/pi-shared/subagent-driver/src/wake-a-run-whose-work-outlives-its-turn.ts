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
import {
  type LookAtTheRunsWork,
  type OwnWorkProcess,
  describeOwnWorkProcess,
} from './own-work-of-a-run.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 How many times one run's name may be resumed this way. Each resume is a whole session, and a run that ends its turn five times
 while its own work still runs has something to read rather than something to wait out.
 */
export const WAKE_LIMIT = 5;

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
 How many of the run's own processes a note names. The head says what is working, and a note of thirty entries stops being read.
 */
export const OWN_WORK_NAMED_IN_A_NOTE = 5;

/**
 The record a wake leaves beside its note, holding the number and boot-clock start of every process the note was about: the launch
 that continues the note reads it, so one process never gets a second wake.

 It stands beside the note rather than inside it because the note is prose an agent reads and this is read by a program, and because a
 line of prose that a program parses breaks the day its wording changes.
 */
export const WOKEN_ABOUT_FILE_NAME = 'own-work-woken.txt';

/**
 Says the processes one wake was about, as the record its note's folder keeps.

 @param processes - the processes the note names

 @returns the record's text, one process per line, as its number and the boot clock it started on

 @example
 ```ts
 const record = wokenAboutRecordOf({ processes }); // '3475704 189800\n'
 ```
 */
export function wokenAboutRecordOf({
  processes,
}: {
  readonly processes: readonly OwnWorkProcess[];
},): string {
  return processes.map(function asLine(process,) {
    return `${String(process.pid,)} ${String(process.startedSecondsAfterBoot,)}\n`;
  },)
    .join('',);
}

/**
 One process that works somewhere, read from the folder of process entries.
 */
export type ProcessAtAFolder = {
  /**
   The process number.
   */
  readonly pid: number;

  /**
   The folder it works in.
   */
  readonly folder: string;

  /**
   The program it runs, as the kernel's own name for it.
   */
  readonly command: string;
};

/**
 Reads the name the run's own folders carry, which is the run's name without the review or audit part it starts with.

 @param runName - the run's name

 @returns the component a folder of the run's own work carries

 @example
 ```ts
 const component = ownComponentOf({ runName: 'kimi-review-a-round-1', },);
 ```
 */
export function ownComponentOf({ runName, }: { readonly runName: string },): string {
  /**
   The start this run name carries, if it carries one.
   */
  const start = [
    ...REVIEW_STARTS,
    ...AUDIT_STARTS,
  ].find(function isTheStart(candidate,) {
    return runName.startsWith(candidate,);
  },);
  return (start === undefined)
    ? runName
    : runName.slice(start.length,);
}

/**
 Says whether a working folder is one of the run's own.

 @param folder - the folder a process works in

 @param ownFolders - the run's worktree and run folder, which are its own however they are named

 @param ownComponent - the component a folder of the run's own work carries

 @returns whether the folder is the run's own work

 @example
 ```ts
 const own = isOwnFolder({ folder: '/repo/.claude/worktrees/pi-a', ownFolders: ['/repo/.claude/worktrees/pi-a'], ownComponent: 'a', },);
 ```
 */
export function isOwnFolder({
  folder,
  ownFolders,
  ownComponent,
}: {
  readonly folder: string;
  readonly ownFolders: readonly string[];
  readonly ownComponent: string;
},): boolean {
  /**
   The folder's own components, so a folder whose name merely holds the run's name is no match.
   */
  const components = folder.split('/',);
  return ownFolders.some(function isTheWholeFolder(own,) {
    return (own !== '') && ((folder === own) || folder.startsWith(`${own}/`,));
  },)
    || ((ownComponent !== '') && components.includes(ownComponent,));
}

/**
 Reads the folder every process of this user works in, and the program each runs.

 The process folder is the seam: a test writes its own entries and never reads this machine's process table.

 The reads are the other seam: a test hands over a read that answers what a process that ended gives, which is the one failure a
 folder of files cannot produce.

 @param processFolder - the folder holding one entry per process, `/proc` here

 @param reads - how one record of a process is read, which a test replaces

 @returns one entry per process whose working folder could be read

 @example
 ```ts
 const processes = await processesAtTheirFolders({ processFolder: '/proc', },);
 ```
 */
export async function processesAtTheirFolders({
  processFolder,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly processFolder: string;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<readonly ProcessAtAFolder[]> {
  /**
   The entries of the process folder, of which a folder that is not there holds none: no process can be read, which is no work
   this run can claim rather than a failure that ends a run.
   */
  const entries = await entriesOrNothingIn(processFolder,);
  /**
   What each process works in, read all at once: one process's answer waits on nothing another's does.
   */
  const read = await Promise.all(entries.map(async function ofEntry(entry: string,): Promise<readonly ProcessAtAFolder[]> {
    if (!isDigitsOnly(entry,)) {
      return [];
    }
    try {
      /**
       The folder the process works in.
       */
      const folder = await reads.link(join(
        processFolder,
        entry,
        'cwd',
      ),);
      /**
       The kernel's name for the program it runs, which a process that ended before this read leaves unknown.
       */
      const command = await commandNameIn({
        processFolder,
        entry,
        reads,
      },);
      return [{
        pid: Number(entry,),
        folder,
        command,
      },];
    }
    catch (error) {
      // Another user's process, one that ended between the listing and the read, or one whose folder this account may not read,
      // works in no folder this run owns. A process list always holds such entries, and the first of them is process 1: on
      // 2026-11-11 remove-finished-worktrees ended at once because reading process 1's folder was refused.
      if (SKIPPED_PROCESS_CODES.has(errorCodeOf(error,),)) {
        return [];
      }
      throw error;
    }
  },));
  return read.flat();
}

/**
 The failures that mean a process is none of this run's business: its folder is gone, is not a folder, or may not be read by this
 account.

 A process that ended mid-scan arrives here as one of those. {@link commandNameIn} reads the `ESRCH` of a `comm` the kernel
 released as a program unknown, so it never reaches this set, while a `cwd` link that ever answered `ESRCH` is left out here
 exactly as the `ENOENT` Linux answers for a task it released, which the scan already counted as gone.
 */
const SKIPPED_PROCESS_CODES: ReadonlySet<string> = new Set<string>([
  MISSING_PATH_CODE,
  'ESRCH',
  'ENOTDIR',
  'EACCES',
  'EPERM',
]);

/**
 Reads the kernel's name for the program one process runs.

 @param processFolder - the folder holding one entry per process

 @param entry - the process's entry in that folder

 @param reads - how one record of a process is read, which a test replaces

 @returns the program's name, or `?` when the process ended before this read

 @example
 ```ts
 const command = await commandNameIn({ processFolder: '/proc', entry: '12', reads: READS_OF_A_PROCESS_FOLDER, },);
 ```
 */
async function commandNameIn({
  processFolder,
  entry,
  reads,
}: {
  readonly processFolder: string;
  readonly entry: string;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<string> {
  try {
    return (await reads.text(join(
      processFolder,
      entry,
      'comm',
    ),)).trim();
  }
  catch (error) {
    /**
     The code the operating system gave the read.
     */
    const code = errorCodeOf(error,);
    // A process that ended between the listing and this read is gone, exactly as one whose folder is already gone is: the kernel
    // answers `ESRCH` from a record whose task it released, which is no read that failed.
    if (PROCESS_ENDED_CODES.has(code,) || (code === 'ENOTDIR')) {
      return '?';
    }
    throw error;
  }
}

/**
 Reads what the run's own processes still run.

 @param runName - the run's name

 @param worktree - the worktree the run works in, which is its own however it is named

 @param runFolder - the run's folder

 @param processes - the processes read from the process folder

 @param excludingPid - the process number not to count, which is the launcher's own

 @returns one `pid command` entry per process still working for this run

 @example
 ```ts
 const working = processesStillWorkingFor({ runName: 'a', worktree: '/w/a', runFolder: '/runs/a-1', processes, excludingPid: 12, },);
 ```
 */
export function processesStillWorkingFor({
  runName,
  worktree,
  runFolder,
  processes,
  excludingPid,
}: {
  readonly runName: string;
  readonly worktree: string;
  readonly runFolder: string;
  readonly processes: readonly ProcessAtAFolder[];
  readonly excludingPid: number;
},): readonly string[] {
  /**
   The run's own folders, which are its own however they are named.
   */
  const ownFolders = [
    worktree,
    runFolder,
  ];
  /**
   The component a folder of the run's own work carries.
   */
  const ownComponent = ownComponentOf({ runName, },);
  return processes.filter(function isTheRunsWork(process,) {
    return (process.pid !== excludingPid) && isOwnFolder({
      folder: process.folder,
      ownFolders,
      ownComponent,
    },);
  },)
    .map(function described(process,) {
      return `${String(process.pid,)} ${process.command}`;
    },);
}

/**
 Reads the note a resumed agent gets: what it left running, how long the launcher really waited for it, and what happens to it next.

 Two notes, because the two states need different words. Work that ended inside the grace is a result to read, and the agent is told
 nothing else. Work that is still running at the grace is named process by process, with the seconds the launcher really waited, and
 the note says in plain words that this is the only wake that process gets: nothing waits for it again, the work of the run's own is
 waited for inside the turn, and a leftover is ended. The note never names a clock the launcher was given rather than the seconds it
 spent, and it never promises a wake that a second launch will not make.

 @param stillWorking - the processes this run started that still run at the grace, which is empty when they have ended

 @param waitedSeconds - how long the launcher really waited for them, in seconds

 @returns the note

 @example
 ```ts
 const note = wakePromptOf({ stillWorking: [], waitedSeconds: 300, },);
 ```
 */
export function wakePromptOf({
  stillWorking,
  waitedSeconds,
}: {
  readonly stillWorking: readonly OwnWorkProcess[];
  readonly waitedSeconds: number;
},): string {
  if (stillWorking.length === 0) {
    return `The work you left running when your turn ended has now ended, after ${String(waitedSeconds,)} s. Read its results and continue your task from where you stopped.\n`;
  }
  /**
   The processes the note names, one by one.
   */
  const named = stillWorking.slice(
    0,
    OWN_WORK_NAMED_IN_A_NOTE,
  )
    .map(function described(process,) {
      return describeOwnWorkProcess({ process, },);
    },)
    .join('; ',);
  return `Work you left running when your turn ended is still running after ${String(waitedSeconds,)} s: ${named}. This is the only wake that process gets: nothing waits for it again, and a later turn that finds it still running keeps the worktree and ends the launch. Read what it produced inside this turn, and end a leftover you no longer need.\n`;
}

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
  for (const stranger of atFirstLook.olderThanTheRun.slice(
    0,
    OWN_WORK_NAMED_IN_A_NOTE,
  )) {
    report(`${runName}: a process that started before this run did is not its work, so nothing waits for it: ${describeOwnWorkProcess({ process: stranger, },)}`,);
  }
  if (atFirstLook.startedByTheRun.length === 0) {
    return { step: 'nothing-to-wake', };
  }
  /**
   What to tell a reader about those processes.
   */
  const named = atFirstLook.startedByTheRun.slice(
    0,
    OWN_WORK_NAMED_IN_A_NOTE,
  )
    .map(function described(process,) {
      return describeOwnWorkProcess({ process, },);
    },)
    .join('; ',);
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
    report(`${runName}: the work this run left running has had its one wake and still runs (${atFirstLook.startedByTheRun.slice(
      0,
      OWN_WORK_NAMED_IN_A_NOTE,
    )
      .map(function described(process,) {
        return describeOwnWorkProcess({ process, },);
      },)
      .join('; ',)}), so this launch ends and the worktree is kept`,);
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
   What still runs once the wait is over.
   */
  const leftRunning = await workLeftAfterWaiting({
    readOwnWork,
    wait,
    now,
    deadline: now() + bound,
    pollMilliseconds,
  },);
  /**
   How long this launch really waited, in seconds, which the note states instead of any clock it was given.
   */
  const waitedSeconds = Math.round(bound / MILLISECONDS_PER_SECOND,);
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
    report(`${runName}: the work this run left running has had its one wake and still runs (${leftRunning.slice(
      0,
      OWN_WORK_NAMED_IN_A_NOTE,
    )
      .map(function described(process,) {
        return describeOwnWorkProcess({ process, },);
      },)
      .join('; ',)}), so this launch ends and the worktree is kept`,);
    return {
      step: 'work-still-runs',
      ownWork: leftRunning,
    };
  }
  report(`${runName}: its work still runs after ${String(waitedSeconds,)} s (${leftRunning.slice(
    0,
    OWN_WORK_NAMED_IN_A_NOTE,
  )
    .map(function described(process,) {
      return describeOwnWorkProcess({ process, },);
    },)
    .join('; ',)}); resuming the session once, which is the only wake that process gets`,);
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

 @param request - what resuming the session answered, and the run's work that still runs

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
