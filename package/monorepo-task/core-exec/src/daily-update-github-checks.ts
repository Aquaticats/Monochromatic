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
import {
  READ_ATTEMPTS,
  readRecordsOf,
} from './ci-push-checks-records.ts';
import {
  JOB_QUERY,
  runsOf,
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
 What one check says.
 */
export type GithubVerdict =
  | {
    /**
     Whether the check has a result.
     */
    readonly found: true;
    /**
     The check.
     */
    readonly check: GithubCheckId;
    /**
     The newest commit the result covers.
     */
    readonly commit: string;
    /**
     The packages it found red, or had no time left to look at.
     */
    readonly red: readonly string[];
  }
    | {
      /**
       Whether the check has a result.
       */
      readonly found: false;
      /**
       The check.
       */
      readonly check: GithubCheckId;
      /**
       Why there is none.
       */
      readonly reason: string;
    };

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
 What each of the update's checks says at the newest commit of `main` it has a result for.

 @param checkEffects - the outside world of the report

 @param headCommit - the commit the repository is at; only results of commits in its history count

 @returns one verdict per check, in the order of {@link GITHUB_CHECK_IDS}

 @example
 ```ts
 const verdicts = await readGithubVerdicts({ checkEffects, headCommit, },);
 ```
 */
export async function readGithubVerdicts({
  checkEffects,
  headCommit,
}: {
  readonly checkEffects: CheckEffects;
  readonly headCommit: string;
},): Promise<readonly GithubVerdict[]> {
  /**
   The catalogue's own entries of the checks read, whose markers the record steps carry.
   */
  const checks = CHECK_CATALOGUE.filter(function isRead({ id, },): boolean {
    return (GITHUB_CHECK_IDS as readonly string[]).includes(id,);
  },);
  /**
   The newest record of each.
   */
  const table = await readRecordsOf({
    runner: ghRunner({ gh: checkEffects.gh, },),
    repository: REPOSITORY,
    workflowFile: PUSH_CHECKS_WORKFLOW,
    headCommit,
    ownRunId: 0,
    checks,
    ancestryOf: async function ancestry(commit: string,) {
      return await checkEffects.isAncestor({
        ancestor: commit,
        descendant: headCommit,
      },)
        ? 'ancestor'
        : 'elsewhere';
    },
  },);
  return GITHUB_CHECK_IDS.map(function verdictOf(check,): GithubVerdict {
    /**
     The store's answer for this check.
     */
    const record = table.stateOf
      .get(check,);
    if ((record === undefined) || (record.kind !== 'found')) {
      return {
        found: false,
        check,
        reason: record?.kind === 'unreadable' ? record.message : `no run holds a result of it; ${table.detail}`,
      };
    }
    /**
     The red folders of the record.
     */
    const red = redFoldersOf({
      check,
      state: record.state === undefined ? NOTHING_FOUND : present(record.state,),
    },);
    return red.present
      ? {
        found: true,
        check,
        commit: record.commit,
        red: red.value,
      }
      : {
        found: false,
        check,
        reason: red.reason,
      };
  },);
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
 Reads the logs of the jobs that wrote one check's record at one commit.

 @param checkEffects - the outside world of the report

 @param check - the check

 @param commit - the commit the record covers

 @returns the logs of those jobs, joined

 @throws Error when a read fails or no job of that commit's push run holds a record step of the check

 @example
 ```ts
 const log = await readCheckLog({ checkEffects, check: 'rust-lint', commit, },);
 ```
 */
export async function readCheckLog({
  checkEffects,
  check,
  commit,
}: {
  readonly checkEffects: CheckEffects;
  readonly check: GithubCheckId;
  readonly commit: string;
},): Promise<string> {
  /**
   The program the reads go through.
   */
  const runner = ghRunner({ gh: checkEffects.gh, },);
  /**
   The push runs of that commit.
   */
  const runs = runsOf(await readApi({
    runner,
    path: `repos/${REPOSITORY}/actions/workflows/${PUSH_CHECKS_WORKFLOW}/runs?branch=main&event=push&head_sha=${commit}`,
    attempts: READ_ATTEMPTS,
  },),);
  /**
   The jobs of every such run.
   */
  const jobLists = await Promise.all(runs.map(async function jobsOfRun({ id, },) {
    return listOf({
      value: await readApi({
        runner,
        path: `repos/${REPOSITORY}/actions/runs/${String(id,)}/jobs${JOB_QUERY}`,
        attempts: READ_ATTEMPTS,
      },),
      key: 'jobs',
    },);
  },),);
  /**
   The jobs that wrote the check's record.
   */
  const wrote = jobLists.flat()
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
    throw new Error(`no job of a push run of ${commit} holds the record of ${check}`,);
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
