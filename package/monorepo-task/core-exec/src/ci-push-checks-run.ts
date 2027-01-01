/**
 One run of the push-checks workflow, decided: the event's own names, the reads of Git and the Actions API, and the lines
 the step appends to `GITHUB_OUTPUT`.

 This module holds everything the step does that needs the runner it runs on; the entry beside it is the script that calls
 it, so the whole of a decision is reachable from a test that gives it a stand-in program.

 @module
 */

import {
  appendFile,
  readFile,
} from 'node:fs/promises';

import {
  CHECK_CATALOGUE,
  recordStepNameOf,
} from './ci-push-checks-catalogue.ts';
import {
  decisionsOnARentedMachine,
  rentedLineOf,
} from './ci-push-checks-rents-the-rust-tests.ts';
import {
  CHANGED_PACKAGES_WORD,
  mergeBaseWithMainOf,
  packagesInputOf,
} from './ci-push-checks-changed-branch.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import {
  changedPathsOf,
  commitOf,
  mergeBaseOf,
} from './ci-push-checks-git.ts';
import {
  cargoFoldersOf,
  manifestsOf,
} from './ci-push-checks-manifest-reads.ts';
import { boundedRunOf, } from './ci-push-checks-nightly-machines.ts';
import { listedFoldersOf, } from './ci-push-checks-per-package-shards.ts';
import { packageInputsOf, } from './ci-push-checks-chooser-package-inputs.ts';
import { recordsOfRun, } from './ci-push-checks-run-records.ts';
import { manifestGraphOf, } from './ci-push-checks-manifests.ts';
import {
  planDetailsOf,
  runKindOf,
} from './ci-push-checks-chooser.ts';
import { outputLinesOf, } from './ci-push-checks-chooser-lines.ts';
import { comparisonOf, } from './ci-push-checks-comparison.ts';
import {
  RUNS_READ_LIMIT,
} from './ci-push-checks-records.ts';
import type {
  ChangedPaths,
  ProgramRun,
  ProgramRunner,
  PushCheck,
  RecordState,
  WorkflowEventName,
} from './ci-push-checks-types.ts';
import { runProgram as runProgramOf, } from './ci-push-checks-program-run.ts';
import { machinesInputOf, } from './ci-push-checks-where-the-typescript-jobs-run.ts';

/**
 Runs one program without a shell, within its output and time bounds; defined in `ci-push-checks-program-run.ts`.

 @param request - the program, its arguments and input

 @returns its status, standard output and standard error

 @example
 ```ts
 await runProgram({ program: 'git', args: ['rev-parse', 'HEAD'] });
 ```
 */
export const runProgram: typeof runProgramOf = runProgramOf;

//region The event's own names

/**
 The events the workflow starts on, which are the only ones the check chooser decides for.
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

//endregion The event's own names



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

 @throws {@link SelectionError} when an input the check chooser needs is missing, or a read it needs fails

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
   The machine choice the hand-started run asked for, which an empty value reads as GitHub's machines.
   */
  const machines = machinesInputOf({ text: environmentOf('CI_PUSH_CHECKS_MACHINES',), },);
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
   What the manual run's packages input names: the word `changed` or package folders.
   */
  const packagesInput = packagesInputOf({ text: environmentOf('CI_PUSH_CHECKS_PACKAGES',), },);
  /**
   Whether this manual run selects what a push of its branch from `main` would select.
   */
  const branchChanged = packagesInput.changed && (kind === 'dispatch');
  /**
   The merge base of this branch with `main`, which the branch's changed paths start at.
   */
  const changedFrom = branchChanged
    ? await mergeBaseWithMainOf({
      runner,
      headCommit: head,
    },)
    : '';
  /**
   The paths the branch changed from its merge base, named in each check's line of the run's log.
   */
  const branchPaths = branchChanged
    ? await changedPathsOf({
      runner,
      from: changedFrom,
      to: head,
    },)
    : [];

  /**
   The repository the Actions API reads are addressed to.
   */
  const repository = firstOf([
    'CI_PUSH_CHECKS_REPOSITORY',
    'GITHUB_REPOSITORY',
  ],);
  /**
   This run's own identifier, which is never read as an earlier run.
   */
  const ownRunId = Math.trunc(Number(firstOf([
    'CI_PUSH_CHECKS_RUN_ID',
    'GITHUB_RUN_ID',
  ],) || 0,),);
  /**
   The commit the daily run or a request compares against, which no other run has.
   */
  const compared = await comparisonOf({
    runner,
    kind,
    head,
    repository,
    workflowFile: workflowFileOf,
    ownRunId,
    namedBase: firstOf(['CI_PUSH_CHECKS_BASE',],),
    eventPath: environmentOf('GITHUB_EVENT_PATH',),
  },);
  /**
   What the record store answered for each check, when this run reads it at all.
   */
  const records = await recordsOfRun({
    kind,
    runner,
    repository,
    workflowFile: workflowFileOf,
    headCommit: head,
    ownRunId,
    runsLimit: runsLimitOf,
    compared: compared.detail,
  },);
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
   Every manifest the commit's tree holds, with its text.
   */
  const manifests = await manifestsOf({
    commit: head,
    runner,
  },);
  /**
   The dependency graph of the commit under test.
   */
  const graph = manifestGraphOf(manifests,);
  /**
   The guard inspection cases this run names, none when it names none.
   */
  const namedCases = listedFoldersOf({ packages: environmentOf('CI_PUSH_CHECKS_CASES',), },);
  /**
   What the checks that decide package by package read of this run beside the manifests.
   */
  const packageInputs = await packageInputsOf({
    commit: head,
    runner,
    namedChecks: environmentOf('CI_PUSH_CHECKS_ONLY',),
    manifests,
    namedPackages: packagesInput.changed ? '' : environmentOf('CI_PUSH_CHECKS_PACKAGES',),
  },);
  /**
   Every check's answer for this run.
   */
  const planned = await planDetailsOf({
    kind,
    headCommit: head,
    baseCommit: kind === 'request' ? compared.commit : '',
    changedFrom,
    dayStart: kind === 'schedule' ? compared.commit : '',
    checks: CHECK_CATALOGUE,
    runnerName: environmentOf('RUNNER_NAME',),
    machines,
    graph,
    cargoFolders: cargoFoldersOf(manifests,),
    recordOf: recordOfCheck,
    changedPathsFrom: changedPathsReader({
      runner,
      headCommit: head,
    },),
    namedCases,
    ...packageInputs,
  },);
  /**
   Every check's answer for this run.
   */
  const { decisions: planDecisions, } = planned;
  /**
   Whether the workflow sends this run's Rust tests to a rented machine.
   */
  const rents = environmentOf('CI_PUSH_CHECKS_RENTED',) === 'true';
  /**
   The same answers, the Rust tests on their rented machine when the run rents one.
   */
  const decisions = decisionsOnARentedMachine({
    decisions: planDecisions,
    rents,
  },);
  /**
   Whether this run's jobs share the numbered nightly slots, which only a whole run does.
   */
  const bounded = boundedRunOf({
    kind,
    namedChecks: packageInputs.namedChecks,
    namedPackages: branchChanged ? [CHANGED_PACKAGES_WORD,] : packageInputs.namedPackages,
    namedCases,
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
    bounded,
  },)
      .join('\n',)}\n${rentedLineOf({
    decisions,
    rents,
  },)}\n`,
    'utf8',
  );
  /**
   What each check's line says about whether it starts: a check reported failed starts nothing, one the check chooser
   selected runs, and every other check stays skipped.
   */
  const checkLines = decisions.map(function lineOf(decision: {
    readonly id: string;
    readonly run: boolean;
    readonly fail: boolean;
    readonly reason: string;
    readonly packages?: string
  },): string {
    /**
     What this check is about to do, in words a reader of the run's log acts on.
     */
    const action = decision.fail ? 'fails without starting' : decision.run ? 'starts' : 'does not start';
    /**
     The packages the check chose, when its decision carries any.
     */
    const packages = (decision.packages ?? '') === ''
      ? ''
      : `; packages: ${decision.packages ?? ''}`;
    /**
     The branch's changed files, which chose the packages of a changed-paths manual run.
     */
    const changedFiles = branchChanged
      ? `; branch changed: ${branchPaths.length === 0 ? 'none' : branchPaths.join(' ',)}`
      : '';
    return `check ${decision.id}: ${action}: ${decision.reason}${packages}${changedFiles}`;
  },);
  /**
   What the run's first log line says about a changed-paths branch selection.
   */
  const changedDetail = branchChanged
    ? `; ${CHANGED_PACKAGES_WORD} selects what a push from merge base ${changedFrom} to ${head} selects`
    : '';
  return [
    `planned ${String(decisions.length,)} checks for a ${event} run at ${head}${changedDetail}; ${records.detail}`,
    planned.log,
    ...checkLines,
  ].join('\n',);
}

//endregion The plan
