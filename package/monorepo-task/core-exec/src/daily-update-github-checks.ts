/**
 Reading what GitHub's push checks say of the packages, so the daily update builds and tests none of them here.

 The red packages come from the same record steps the push checks plan from (`ci-push-checks-records.ts`), and the lines
 that say why come from the log of the job that wrote the record.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { readApi, } from './ci-push-checks-api-answer.ts';
import {
  decodeFoldersRecordState,
  decodePackageRecordState,
  type PackageRecordStateRead,
} from './ci-push-checks-per-package-record-state.ts';
import { isRustLintCrateFolder, } from './ci-push-checks-rust-lint-check.ts';
import { READ_ATTEMPTS, } from './ci-push-checks-records.ts';
import {
  finishedRunsOf,
  type ReadNote,
} from './ci-push-checks-records-run-list.ts';
import { recordsInRun, } from './ci-push-checks-records-run-read.ts';
import {
  JOB_QUERY,
  type WorkflowRun,
} from './ci-push-checks-records-runs.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type ProgramRunner,
} from './ci-push-checks-types.ts';
import { stripAnsi, } from './oxlint-augment.ts';
import type {
  CheckEffects,
  GithubCheckId,
} from './daily-update-package-check-types.ts';

/**
 The workflow that checks every push to `main`.
 */
export const PUSH_CHECKS_WORKFLOW = 'push-checks.yml';

/**
 The checks of that workflow the update reads: the type check and tests of every TypeScript package, Clippy of every
 crate, and Oxlint of every package, which a linter move reaches.
 */
export const GITHUB_CHECK_IDS: readonly GithubCheckId[] = [
  'package-tests',
  'rust-lint',
  'oxlint-packages',
];

/**
 The repository as `gh api` fills it in, from the repository `gh` runs in or the one `GH_REPO` names.
 */
const REPOSITORY = '{owner}/{repo}';

/**
 Most lines of a job's log kept for one package.
 */
export const KEPT_LOG_LINES = 20;

/**
 Most characters kept of one of those lines.

 The lines go into an issue body, which GitHub refuses past 65,536 characters. Measured on 2026-12-25 on the package
 tests job of run 51733266028, a line naming a red package was up to 7,156 characters; twenty lines cut here hold
 20,000 at most and leave the rest of the body room.
 */
export const KEPT_LINE_CHARACTERS = 1_000;

/**
 `gh` as the program the record reads go through.

 @param gh - the update's own `gh`

 @returns a runner that runs `gh` for any request

 @example
 ```ts
 const runner = ghRunner({ gh: checkEffects.gh, },);
 ```
 */
export function ghRunner({ gh, }: { readonly gh: CheckEffects['gh']; },): ProgramRunner {
  return async function runGhRead({ args, },) {
    /**
     What `gh` answered.
     */
    const answer = await gh({
      args,
      stdin: '',
    },);
    return {
      code: answer.exitCode,
      stdout: answer.stdout,
      stderr: answer.stderr,
    };
  };
}

/**
 The red folders one record state names, read by that check's own grammar.

 @param check - the check

 @param state - the state token of the record, absent when the record carries none

 @returns the folders, or why the token is unreadable

 @example
 ```ts
 redFoldersOf({ check: 'rust-lint', state: 'state=0', },);
 ```
 */
function redFoldersOf({
  check,
  state: token,
}: {
  readonly check: GithubCheckId;
  readonly state: Absence<string>;
},): PackageRecordStateRead {
  return check === 'rust-lint'
    ? decodeFoldersRecordState({
      state: token,
      isFolder: isRustLintCrateFolder,
    },)
    : decodePackageRecordState(token,);
}

/**
 One push run of `main`.
 */
export type PushCheckRun = WorkflowRun;

/**
 What one run's record step says of one check.
 */
export type CheckRecord = {
  /**
   The packages it names red, or had no time left to look at.
   */
  readonly red: readonly string[];
  /**
   Whether the record is of the run's own commit, not one an earlier run's result is carried by.
   */
  readonly own: boolean;
};

/**
 An empty note of what a read of runs or records came to.

 @returns the note

 @example
 ```ts
 const note = emptyNote();
 ```
 */
function emptyNote(): ReadNote {
  return {
    failure: '',
    runsRead: 0,
    missing: 0,
    elsewhere: 0,
    withoutRecordSteps: 0,
    deepening: '',
    leftOut: 0,
    leftOutSince: '',
    countFailure: '',
  };
}

/**
 The newest finished push runs of `main`, newest first.

 @param checkEffects - the outside world of the report

 @returns the runs

 @throws Error when a list of runs cannot be read, because a part of the list would hide the run asked for

 @example
 ```ts
 const runs = await listPushRuns({ checkEffects, },);
 ```
 */
export async function listPushRuns({
  checkEffects,
}: {
  readonly checkEffects: CheckEffects;
},): Promise<readonly PushCheckRun[]> {
  /**
   What the read came to.
   */
  const note = emptyNote();
  /**
   The runs of both conclusions that hold records.
   */
  const runs = await finishedRunsOf({
    runner: ghRunner({ gh: checkEffects.gh, },),
    repository: REPOSITORY,
    workflowFile: PUSH_CHECKS_WORKFLOW,
    attempts: READ_ATTEMPTS,
    note,
  },);
  if (note.failure !== '')
    throw new Error(note.failure,);
  return runs;
}

/**
 What one run's record steps say of the checks the update reads.

 @param checkEffects - the outside world of the report

 @param run - the run

 @returns each check the run holds a readable record of

 @throws Error when the run's jobs cannot be read

 @example
 ```ts
 const records = await readRunRecords({ checkEffects, run, },);
 ```
 */
export async function readRunRecords({
  checkEffects,
  run,
}: {
  readonly checkEffects: CheckEffects;
  readonly run: PushCheckRun;
},): Promise<ReadonlyMap<GithubCheckId, CheckRecord>> {
  /**
   What the read came to.
   */
  const note = emptyNote();
  /**
   The record marks of the run's jobs.
   */
  const { recorded, } = await recordsInRun({
    runner: ghRunner({ gh: checkEffects.gh, },),
    repository: REPOSITORY,
    run,
    checks: CHECK_CATALOGUE.filter(function isRead({ id, },): boolean {
      return (GITHUB_CHECK_IDS as readonly string[]).includes(id,);
    },),
    attempts: READ_ATTEMPTS,
    note,
  },);
  if (note.failure !== '')
    throw new Error(note.failure,);
  return new Map(GITHUB_CHECK_IDS.flatMap(function recordOf(check: GithubCheckId,): readonly (readonly [
    GithubCheckId,
    CheckRecord,
  ])[] {
    /**
     The check's mark, absent when the run holds no record of it.
     */
    const mark = recorded.get(check,);
    if (mark === undefined)
      return [];
    /**
     The red folders the mark names.
     */
    const red = redFoldersOf({
      check,
      state: mark.state === undefined ? NOTHING_FOUND : present(mark.state,),
    },);
    return red.present
      ? [[
        check,
        {
          red: red.value,
          own: (mark.passed === undefined) || (mark.passed === run.headSha),
        },
      ] as const,]
      : [];
  },),);
}

/**
 One field of an API answer.

 @param value - the answer or a part of it

 @param key - the field's name

 @returns the field, or nothing for a value without it

 @example
 ```ts
 fieldOf({ value: { id: 1, }, key: 'id', },); // 1
 ```
 */
function fieldOf({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): unknown {
  return ((typeof value) === 'object') && (value !== null) ? Reflect.get(
    value,
    key,
  ) : undefined;
}

/**
 A list field of an API answer.

 @param value - the answer

 @param key - the field's name

 @returns the list, empty when the field is none

 @example
 ```ts
 listOf({ value: { jobs: [], }, key: 'jobs', },);
 ```
 */
function listOf({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): readonly unknown[] {
  /**
   The field.
   */
  const field = fieldOf({
    value,
    key,
  },);
  return Array.isArray(field,) ? field : [];
}

/**
 What a job's log says of one package.
 */
export type LogAnswer = {
  /**
   Whether the job had no time left to start the package, which leaves it red without having been looked at. A later run
   starts it.
   */
  readonly outOfTime: boolean;
  /**
   Whether the job says the package's build cannot run on GitHub's runner, which leaves it red however it fares.
   */
  readonly cannotBuild: boolean;
  /**
   The lines that name what failed, empty when no line does.
   */
  readonly lines: readonly string[];
};

/**
 The lines of one job's log that say what became of one package.

 The words it looks for are the ones the jobs print (`ci-push-checks-package-tests-run.ts`,
 `ci-push-checks-rust-lint-job-run.ts` and `ci-push-checks-oxlint-packages.ts`).

 @param log - the log text

 @param folder - the package folder

 @returns why it was not looked at, if it was not, and the failing lines

 @example
 ```ts
 packageLinesOf({ log: '##[error]package/a/b is red: its tests failed', folder: 'package/a/b', },);
 ```
 */
export function packageLinesOf({
  log,
  folder,
}: {
  readonly log: string;
  readonly folder: string;
},): LogAnswer {
  /**
   The failing lines found.
   */
  const lines: string[] = [];
  /**
   What has been read so far: whether the lines read now are the indented ones of the package's summary entry, and why the
   job did not look at the package.
   */
  const reading = {
    summary: false,
    outOfTime: false,
    cannotBuild: false,
  };
  for (const whole of log.split('\n',)) {
    /**
     Where the log's own time stamp ends, when the line begins with one.
     */
    const stampEnd = whole.indexOf('Z ',);
    /**
     The line without its time stamp.
     */
    const line = (stampEnd > 0) && (whole.indexOf(' ',) === (stampEnd + 1)) ? whole.slice(stampEnd + 2,) : whole;
    if (line.includes(`${folder} was not looked at: the shard's time ran out`,)) reading.outOfTime = true;
    if (line.includes(`${folder} was not looked at: its build cannot run`,)) reading.cannotBuild = true;
    /**
     Whether this line begins the package's entry in the run's last lines.
     */
    const startsSummary = line.startsWith(`red ${folder}:`,);
    /**
     Whether this line is part of that entry.
     */
    const ofSummary = startsSummary || (reading.summary && line.startsWith('    ',));
    reading.summary = ofSummary;
    /**
     Whether the line says something of the package.
     */
    const names = ofSummary
      || line.includes(`${folder} is red`,)
      || line.includes(`${folder} failed`,);
    if (names && (lines.length < KEPT_LOG_LINES))
      lines.push(line.slice(
        0,
        KEPT_LINE_CHARACTERS,
      ),);
  }
  return {
    outOfTime: reading.outOfTime,
    cannotBuild: reading.cannotBuild,
    lines,
  };
}

/**
 Reads the logs of the jobs that wrote one check's record in one run.

 @param checkEffects - the outside world of the report

 @param check - the check

 @param run - the run

 @returns the logs of those jobs, joined, without terminal colors

 @throws Error when a read fails or no job of the run holds a record step of the check

 @example
 ```ts
 const log = await readCheckLog({ checkEffects, check: 'rust-lint', run, },);
 ```
 */
export async function readCheckLog({
  checkEffects,
  check,
  run,
}: {
  readonly checkEffects: CheckEffects;
  readonly check: GithubCheckId;
  readonly run: PushCheckRun;
},): Promise<string> {
  /**
   The run's jobs.
   */
  const jobs = listOf({
    value: await readApi({
      runner: ghRunner({ gh: checkEffects.gh, },),
      path: `repos/${REPOSITORY}/actions/runs/${String(run.id,)}/jobs${JOB_QUERY}`,
      attempts: READ_ATTEMPTS,
    },),
    key: 'jobs',
  },);
  /**
   The jobs that wrote the check's record.
   */
  const wrote = jobs
    .filter(function writesTheRecord(job: unknown,): boolean {
      return listOf({
        value: job,
        key: 'steps',
      },)
        .some(function isRecordStep(step: unknown,): boolean {
          return (fieldOf({
            value: step,
            key: 'conclusion',
          },) === 'success')
            && String(fieldOf({
              value: step,
              key: 'name',
            },),)
              .startsWith(`record ${check} `,);
        },);
    },);
  if (wrote.length === 0)
    throw new Error(`no job of run ${String(run.id,)} holds the record of ${check}`,);
  /**
   Each job's log, which the API answers as plain text.
   */
  const logs = await Promise.all(wrote.map(async function logOf(job: unknown,): Promise<string> {
    /**
     The job's identifier.
     */
    const id = String(fieldOf({
      value: job,
      key: 'id',
    },),);
    /**
     What `gh` answered.
     */
    const answer = await checkEffects.gh({
      args: [
        'api',
        '--method',
        'GET',
        // A job's log carries terminal colors, and `gh` refuses to print them without this flag (2.108.0).
        '--allow-escape-sequences',
        `repos/${REPOSITORY}/actions/jobs/${id}/logs`,
      ],
      stdin: '',
    },);
    if (answer.exitCode !== 0)
      throw new Error(`the log of job ${id} could not be read: ${answer.stderr
        .trim()}`,);
    return answer.stdout;
  },),);
  return stripAnsi(logs.join('\n',),);
}
