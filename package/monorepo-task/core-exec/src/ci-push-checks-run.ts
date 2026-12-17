/**
 One run of the push-checks workflow, decided: the event's own names, the reads of Git and the Actions API, and the lines
 the step appends to `GITHUB_OUTPUT`.

 This module holds everything the step does that needs the runner it runs on; the entry beside it is the script that calls
 it, so the whole of a decision is reachable from a test that gives it a stand-in program.

 @module
 */

import {
  spawn,
  type ChildProcessWithoutNullStreams,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import { text as readText, } from 'node:stream/consumers';

import {
  CHECK_CATALOGUE,
  recordStepNameOf,
} from './ci-push-checks-catalogue.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import {
  changedPathsOf,
  commitBefore,
  commitOf,
  mergeBaseOf,
} from './ci-push-checks-git.ts';
import {
  ancestryOf,
  deepenHistoryTo,
  type HistoryDeepening,
} from './ci-push-checks-history.ts';
import { manifestsOf, } from './ci-push-checks-manifest-reads.ts';
import { manifestGraphOf, } from './ci-push-checks-manifests.ts';
import {
  outputLinesOf,
  planOf,
  runKindOf,
} from './ci-push-checks-plan.ts';
import {
  readRecordsOf,
  RUNS_READ_LIMIT,
} from './ci-push-checks-records.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type Ancestry,
  type ChangedPaths,
  type ProgramRun,
  type ProgramRunner,
  type PushCheck,
  type RecordState,
  type WorkflowEventName,
} from './ci-push-checks-types.ts';

//region The event's own names

/**
 The events the workflow starts on, which are the only ones the plan decides for.
 */
const KNOWN_EVENTS: readonly WorkflowEventName[] = [
  'push',
  'pull_request',
  'merge_group',
  'schedule',
  'workflow_dispatch',
];

/**
 The part of `GITHUB_WORKFLOW_REF` that holds the workflow's own file name.

 `GITHUB_WORKFLOW_REF` holds `<owner>/<repository>/.github/workflows/<file>@<ref>`, so the file is what stands between its
 last folder separator and its last `@`.
 */
const WORKFLOW_FILE_LEAD = '.github/workflows/';
/**
 The byte that separates a workflow file's name from the ref `GITHUB_WORKFLOW_REF` names.
 */
const REF_SEPARATOR = '@';

/**
 The window the daily run counts back over: one day.

 The owner's answer of 2026-12-06 reads as "a macOS or Windows job starts when anything it depends on changed during the
 day", and the daily schedule is the day.
 */
const DAY_MILLISECONDS = 86_400_000;

//endregion The event's own names

//region Running the two programs the plan reads through

/**
 The longest a single `git` or `gh` read may take before it is ended, in milliseconds.

 A read that never returns would hold the whole workflow, and the step's own timeout would fail the run without naming
 which read stalled.
 */
const PROGRAM_DEADLINE_MILLISECONDS = 120_000;

/**
 The most one read may answer, in bytes.

 The tree listing of this repository is a few megabytes; the cap is what keeps a runaway answer from filling the runner's
 memory while staying far above anything a real answer reaches.
 */
const MAX_OUTPUT_BYTES = 67_108_864;

/**
 The status a read reports when the program ended without a status of its own, through the deadline, which is a failure.
 */
const UNREADABLE_STATUS = 1;

/**
 Runs one program without a shell, so no value it is given can become shell syntax.

 @param program - the program's own name, which stands once in front of its arguments

 @param args - the arguments after the program's name

 @param input - what is written to the program's standard input, or an empty string for a program that reads none

 @returns its status, its standard output and its standard error

 @throws {@link SelectionError} when the program cannot be started at all, which is not a failed read

 @example
 ```ts
 await runProgram({ program: 'git', args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function runProgram({
  program,
  args,
  input = '',
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly input?: string;
},): Promise<ProgramRun> {
  /**
   The child, whose deadline ends a read that never returns.
   */
  const child = spawn(
    program,
    [...args,],
    {
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
      timeout: PROGRAM_DEADLINE_MILLISECONDS,
      windowsHide: true,
    },
  );
  /**
   What writing the child's input raised, if anything. A child that ends before it reads its input closes the pipe, and
   the write then fails with EPIPE; that child's own status and standard error say why it ended. Run 47671491057 lost
   Git's message because the EPIPE had no listener and ended this program before the child's answer was read.
   */
  let inputError: NodeJS.ErrnoException | undefined;
  child.stdin
    .on(
    'error',
    function keepInputError(error: NodeJS.ErrnoException,): void {
      inputError = error;
    },
    );
  child.stdin
    .end(
    input,
    'utf8',
    );
  try {
    /**
     Both of the child's streams, collected as they arrive.
     */
    const [stdout, stderr, closed] = await Promise.all([
      readText(child.stdout,),
      readText(child.stderr,),
      once(
        child,
        'close',
      ),
    ],);
    /**
     The close event's own arguments, which no reader of them narrows for us.
     */
    const outcome: readonly unknown[] = closed;
    /**
     The status the child ended with, which a deadline replaces with no status at all.
     */
    const code = (typeof outcome[0]) === 'number' ? outcome[0] : UNREADABLE_STATUS;
    if ((stdout.length > MAX_OUTPUT_BYTES) || (stderr.length > MAX_OUTPUT_BYTES)) {
      throw new SelectionError(`${program} answered more than ${String(MAX_OUTPUT_BYTES,)} bytes`,);
    }
    if ((inputError !== undefined) && (inputError.code !== 'EPIPE')) {
      throw new SelectionError(`${program} could not be given its input: ${String(inputError,)}`,);
    }
    return {
      code,
      stdout,
      stderr,
    };
  }
  catch (error) {
    if (error instanceof SelectionError) throw error;
    throw new SelectionError(`${program} could not be started: ${String(error,)}`,);
  }
}

//endregion Running the two programs the plan reads through

//region Reading what the runner says

/**
 One environment value, named once.

 @param name - the variable's name

 @returns the value, or an empty string when the variable is unset

 @example
 ```ts
 environmentOf('GITHUB_OUTPUT');
 ```
 */
function environmentOf(name: string,): string {
  return process.env[name] ?? '';
}

/**
 The first environment value that is set, in the order the caller prefers them.

 @param names - the variable names, most preferred first

 @returns the first value that is not empty, or an empty string when none is set

 @example
 ```ts
 firstOf(['CI_PUSH_CHECKS_EVENT', 'GITHUB_EVENT_NAME']);
 ```
 */
function firstOf(names: readonly string[],): string {
  for (const name of names) {
    /**
     The value this name holds, if it holds one.
     */
    const value = environmentOf(name,);
    if (value !== '') return value;
  }
  return '';
}

/**
 The event the run was started by.

 @returns the event's name

 @throws {@link SelectionError} when the name is missing or is not one the workflow starts on

 @example
 ```ts
 eventOf(); // 'push'
 ```
 */
export function eventOf(): WorkflowEventName {
  /**
   The name GitHub's own variable holds, which a caller may override for a replay.
   */
  const name = firstOf([
    'CI_PUSH_CHECKS_EVENT',
    'GITHUB_EVENT_NAME',
  ],);
  if (name === '') throw new SelectionError('GITHUB_EVENT_NAME is required to decide for a run',);
  for (const known of KNOWN_EVENTS) {
    if (known === name) return known;
  }
  throw new SelectionError(`this workflow has no rule for the ${name} event`,);
}

/**
 The workflow file the run belongs to, whose past runs the store is read from.

 @returns the file's name, as `push-checks.yml`

 @throws {@link SelectionError} when neither the override nor GitHub's own reference names a file

 @example
 ```ts
 workflowFileOf(); // 'push-checks.yml'
 ```
 */
export function workflowFileOf(): string {
  /**
   The file a caller named, which a test uses instead of GitHub's own reference.
   */
  const named = environmentOf('CI_PUSH_CHECKS_WORKFLOW_FILE',);
  if (named !== '') return named;
  /**
   The reference GitHub gives a run, which ends with the file and the ref it ran from.
   */
  const reference = environmentOf('GITHUB_WORKFLOW_REF',);
  /**
   Where the workflows folder ends and the file's own name begins.
   */
  const leadAt = reference.indexOf(WORKFLOW_FILE_LEAD,);
  if (leadAt === (-1)) {
    throw new SelectionError('GITHUB_WORKFLOW_REF names no workflow file, so past runs cannot be listed',);
  }
  /**
   Where the file's name ends and the ref begins.
   */
  const refAt = reference.lastIndexOf(REF_SEPARATOR,);
  if (refAt < leadAt) {
    throw new SelectionError('GITHUB_WORKFLOW_REF names no workflow file, so past runs cannot be listed',);
  }
  return reference.slice(
    leadAt + WORKFLOW_FILE_LEAD.length,
    refAt,
  );
}

/**
 The moment the daily window is counted back from.

 @returns the moment, which a caller may name instead of the clock

 @throws {@link SelectionError} when an override is not a moment

 @example
 ```ts
 momentOf(); // new Date()
 ```
 */
export function momentOf(): Date {
  /**
   The moment a caller named, which a test uses instead of the clock.
   */
  const named = environmentOf('CI_PUSH_CHECKS_NOW',);
  if (named === '') return new Date();
  /**
   The named moment as a number of milliseconds.
   */
  const parsed = Date.parse(named,);
  if (Number.isNaN(parsed,)) throw new SelectionError(`CI_PUSH_CHECKS_NOW is not a moment: ${named}`,);
  return new Date(parsed,);
}

/**
 How many runs of the workflow the store may read.

 @returns the cap, as the environment names it or as the module's own default

 @throws {@link SelectionError} when an override is not a positive whole number

 @example
 ```ts
 runsLimitOf(); // RUNS_READ_LIMIT
 ```
 */
export function runsLimitOf(): number {
  /**
   The cap a caller named, which a test uses to exercise the cap itself.
   */
  const named = environmentOf('CI_PUSH_CHECKS_RUNS',);
  if (named === '') return RUNS_READ_LIMIT;
  /**
   The cap as a number.
   */
  const parsed = Math.trunc(Number(named,),);
  if ((!Number.isSafeInteger(parsed,)) || (parsed < 1)) {
    throw new SelectionError(`CI_PUSH_CHECKS_RUNS is not a count of runs: ${named}`,);
  }
  return parsed;
}

//endregion Reading what the runner says

//region The plan

/**
 What a run that reads no records answers for every check, after whatever it read the checkout's history for.

 @param history - the line the deepening left, or an empty string when this run deepened nothing

 @returns no record for any check, and one line saying so

 @example
 ```ts
 recordsReadNowhere({ history: '' });
 ```
 */
function recordsReadNowhere({
  history,
}: {
  readonly history: string;
},): {
  readonly stateOf: ReadonlyMap<string, RecordState>;
  readonly detail: string
} {
  return {
    stateOf: new Map<string, RecordState>(),
    detail: history === ''
      ? 'this run reads no record'
      : `this run reads no record; ${history}`,
  };
}

/**
 The record steps the workflow must spell, one line each, printed by `--print-record-steps`.

 @returns one `id<TAB>step name` line per check

 @example
 ```ts
 recordStepLines(); // ['build-logger-core\trecord build-logger-core ci-push-checks-task-v1']
 ```
 */
export function recordStepLines(): readonly string[] {
  return CHECK_CATALOGUE.map(function lineOf(check: PushCheck,): string {
    return `${check.id}\t${recordStepNameOf({ check, },)}`;
  },);
}

/**
 One check's range, read at most once per anchor commit.

 @param options - the runner and this head

 @returns a reader that answers for one anchor commit

 @example
 ```ts
 const changedPathsFrom = changedPathsReader({ runner, headCommit });
 await changedPathsFrom(record);
 ```
 */
/**
 One check's range, read at most once per anchor commit.

 @param runner - the program every read goes through

 @param headCommit - the commit this run validates

 @returns a reader that answers for one anchor commit

 @example
 ```ts
 const changedPathsFrom = changedPathsReader({ runner, headCommit });
 await changedPathsFrom(record);
 ```
 */
export function changedPathsReader({
  runner,
  headCommit,
}: {
  readonly runner: ProgramRunner;
  readonly headCommit: string;
},): (start: string,) => Promise<ChangedPaths> {
  /**
   Each anchor's range, kept because several checks usually anchor at the same commit.
   */
  const kept = new Map<string, Promise<ChangedPaths>>();
  return function changedPathsAt(start: string,): Promise<ChangedPaths> {
    /**
     The range this anchor's own read answers, or the one an earlier check already read.
     */
    const held = kept.get(start,);
    if (held !== undefined) return held;
    /**
     The range, which a pull request compares against its merge base and a push against the commit itself.
     */
    const read = (async function readRange(): Promise<ChangedPaths> {
      /**
       The commit the comparison starts at: the merge base of a cumulative comparison, or the anchor itself.
       */
      const base = await mergeBaseOf({
        runner,
        left: start,
        right: headCommit,
      },);
      /**
       The commit the comparison reads from, which is the anchor when the two share no history.
       */
      const from = base.present ? base.value : start;
      return {
        start: from,
        paths: new Set(await changedPathsOf({
          runner,
          from,
          to: headCommit,
        },),),
      };
    })();
    kept.set(
      start,
      read,
    );
    return read;
  };
}

/**
 The whole plan for this run, written into `GITHUB_OUTPUT`.

 @param runner - every read goes through this program

 @returns the line the run's log ends with, saying what was planned

 @throws {@link SelectionError} when an input the plan needs is missing, or a read it needs fails

 @example
 ```ts
 await decideRun({ runner });
 ```
 */
export async function decideRun({
  runner,
}: {
  readonly runner: ProgramRunner;
},): Promise<string> {
  /**
   Where the lines are appended, which must be named before anything is decided.
   */
  const outputPath = environmentOf('GITHUB_OUTPUT',);
  if (outputPath === '') throw new SelectionError('GITHUB_OUTPUT is required to publish the plan',);
  /**
   The event the run was started by.
   */
  const event = eventOf();
  /**
   The kind of run the event and the ref name.
   */
  const kind = runKindOf({
    event,
    ref: firstOf([
      'CI_PUSH_CHECKS_REF',
      'GITHUB_REF',
    ],),
  },);
  /**
   The commit this run validates, as GitHub names it.
   */
  const namedHead = firstOf([
    'CI_PUSH_CHECKS_HEAD',
    'GITHUB_SHA',
  ],);
  if (namedHead === '') throw new SelectionError('GITHUB_SHA is required to name the commit this run validates',);
  /**
   The commit every read is anchored at, which this checkout must actually hold.
   */
  const held = await commitOf({
    runner,
    revision: namedHead,
  },);
  if (!held.present) throw new SelectionError(`this checkout does not hold ${namedHead}, so no range can be read`,);
  /**
   The commit this run validates, as this checkout names it.
   */
  const head = held.value;

  /**
   The moment the daily window starts at, which only the daily run reads its history for.
   */
  const dayMoment = new Date(momentOf()
    .getTime()
    - DAY_MILLISECONDS,);
  /**
   What the daily run's deepening left, which the run's log carries: the day it covers is the history it has to hold.
   */
  const dayHistory = kind === 'schedule'
    ? (await deepenHistoryTo({
      runner,
      moment: dayMoment,
    },)).detail
    : '';
  /**
   What the deepening the store asks for left.

   One field on one object rather than a `let` of its own: the store takes both callbacks and settles the deepening before
   it asks what any run's head is to this head, and this field is the one place those answers read.
   */
  const history: { deepening: Absence<HistoryDeepening>; } = { deepening: NOTHING_FOUND, };
  /**
   What the record store answered for each check, when this run reads it at all.
   */
  const records = kind === 'push-main'
    ? await readRecordsOf({
      runner,
      repository: firstOf([
        'CI_PUSH_CHECKS_REPOSITORY',
        'GITHUB_REPOSITORY',
      ],),
      workflowFile: workflowFileOf(),
      headCommit: head,
      ownRunId: Math.trunc(Number(firstOf([
        'CI_PUSH_CHECKS_RUN_ID',
        'GITHUB_RUN_ID',
      ],) || 0,),),
      checks: CHECK_CATALOGUE,
      ancestryOf: async function descentOf(candidate: string,): Promise<Ancestry> {
        return await ancestryOf({
          runner,
          head,
          candidate,
          deepening: history.deepening,
        },);
      },
      deepenHistoryTo: async function deepen(moment: Date,): Promise<string> {
        /**
         What this deepening left, which every ancestry answer below reads.
         */
        const deepened = await deepenHistoryTo({
          runner,
          moment,
        },);
        history.deepening = present(deepened,);
        return deepened.detail;
      },
      runsLimit: runsLimitOf(),
    },)
    : recordsReadNowhere({ history: dayHistory, },);
  /**
   What one check's record is, which a run that reads no records answers as absent for every check.

   @param id - the check's own id

   @returns what the store answered for it, or absent when this run read no records

   @example
   ```ts
   recordOfCheck('lint');
   ```
   */
  function recordOfCheck(id: string,): RecordState {
    return records.stateOf
      .get(id,)
      ?? { kind: 'absent', };
  }
  /**
   The commit the daily window starts at, which only the daily run reads, out of the history its own deepening fetched.
   */
  const dayStart = kind === 'schedule'
    ? await commitBefore({
      runner,
      head,
      moment: dayMoment,
    },)
    : NOTHING_FOUND;

  /**
   Every check's answer for this run.
   */
  const decisions = await planOf({
    kind,
    headCommit: head,
    baseCommit: firstOf(['CI_PUSH_CHECKS_BASE',],),
    dayStart: dayStart.present ? dayStart.value : '',
    checks: CHECK_CATALOGUE,
    graph: manifestGraphOf(await manifestsOf({
      commit: head,
      runner,
    },),),
    recordOf: recordOfCheck,
    changedPathsFrom: changedPathsReader({
      runner,
      headCommit: head,
    },),
  },);
  /**
   The lines the workflow reads, which are appended in one write so a half-written plan can never be read.
   */
  await appendFile(
    outputPath,
    `${outputLinesOf({
    event,
    headCommit: head,
    decisions,
    recordsDetail: records.detail,
  },)
      .join('\n',)}\n`,
    'utf8',
  );
  /**
   What each check's line says about whether it starts: a check reported failed starts nothing, one the plan selected
   runs, and every other check stays skipped.
   */
  const checkLines = decisions.map(function lineOf(decision: { readonly id: string; readonly run: boolean; readonly fail: boolean; readonly reason: string },): string {
    /**
     What this check is about to do, in words a reader of the run's log acts on.
     */
    const action = decision.fail ? 'fails without starting' : decision.run ? 'starts' : 'does not start';
    return `check ${decision.id}: ${action}: ${decision.reason}`;
  },);
  return [
    `planned ${String(decisions.length,)} checks for a ${event} run at ${head}; ${records.detail}`,
    ...checkLines,
  ].join('\n',);
}

//endregion The plan
