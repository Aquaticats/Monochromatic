/**
 Reads what one push run of `main` says of every package: which run to ask, its record steps through the Actions API, and
 the files of the commit it ran at through Git.

 Imports only `node:` modules and sibling files that do, because the publish job runs it with the runner's own Node.

 @module
 */

import { readApi, } from './ci-push-checks-api-answer.ts';
import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import { fileTextOf, } from './ci-push-checks-git-file-texts.ts';
import {
  manifestsOf,
  packageFilesOf,
} from './ci-push-checks-manifest-reads.ts';
import {
  packagePushResultOf,
  type PackagePushResult,
} from './ci-push-checks-passed-packages-verdicts.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import { packageInputsOf, } from './ci-push-checks-plan-package-inputs.ts';
import { recordEntriesInJobsOf, } from './ci-push-checks-records-marks.ts';
import { finishedRunsOf, } from './ci-push-checks-records-run-list.ts';
import {
  JOB_QUERY,
  stepsOf,
} from './ci-push-checks-records-runs.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';
import { EXCUSE_LIST, } from './package-test-kinds-excuses.ts';

//region Which run to ask

/**
 The workflow whose push runs hold the records.
 */
const PUSH_CHECKS_WORKFLOW = 'push-checks.yml';

/**
 How many of a commit's runs one list read asks for.
 */
const RUNS_OF_A_COMMIT = 20;

/**
 One run of the push checks, as far as a publish needs it.
 */
export type PushRun = {
  /**
   Its identifier.
   */
  readonly id: number;
  /**
   The commit it ran at.
   */
  readonly headSha: string;
};

/**
 One field of an API answer.

 @param value - the answer or a part of it

 @param key - the field's name

 @returns the field, or nothing for a value without it

 @example
 ```ts
 answerField({ value: { id: 1 }, key: 'id' }); // 1
 ```
 */
function answerField({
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
 The run an answer holds, checked to be a push run of the push checks on `main`: only those record what passed, and only
 their commits are known to be on `main`.

 @param answer - one run, as the API answers it

 @returns the run

 @throws {@link SelectionError} for an answer of another workflow, branch or event

 @example
 ```ts
 pushRunOfAnswer({ id: 1, head_sha: 'abc', head_branch: 'main', event: 'push', path: '.github/workflows/push-checks.yml' });
 ```
 */
export function pushRunOfAnswer(answer: unknown,): PushRun {
  /**
   The fields that tell the run apart.
   */
  const [
    id,
    headSha,
    headBranch,
    event,
    path,
  ] = [
    'id',
    'head_sha',
    'head_branch',
    'event',
    'path',
  ].map(function read(key: string,): unknown {
    return answerField({
      value: answer,
      key,
    },);
  },);
  if (((typeof id) !== 'number') || ((typeof headSha) !== 'string')
    || (headBranch !== 'main')
    || (event !== 'push')
    || (!String(path,)
      .startsWith(`.github/workflows/${PUSH_CHECKS_WORKFLOW}`,)))
    throw new SelectionError(`run ${String(id,)} is no push run of ${PUSH_CHECKS_WORKFLOW} on main, so it says nothing about what may publish: ${JSON.stringify({ headBranch, event, path, },)}`,);
  return {
    id,
    headSha,
  };
}

/**
 The run whose records decide a publish: the one named, otherwise the newest run of the commit named, otherwise the
 newest finished one.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param runId - the run named, or an empty string

 @param commit - the commit named, or an empty string

 @param attempts - how many times one read may be tried

 @returns the run

 @throws {@link SelectionError} when there is no such run, or a read fails

 @example
 ```ts
 await pushRunFor({ runner, repository: 'owner/name', runId: '', commit: '', attempts: 3 });
 ```
 */
export async function pushRunFor({
  runner,
  repository,
  runId,
  commit,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly runId: string;
  readonly commit: string;
  readonly attempts: number;
},): Promise<PushRun> {
  if (runId !== '')
    return pushRunOfAnswer(await readApi({
      runner,
      path: `repos/${repository}/actions/runs/${runId}`,
      attempts,
    },),);
  if (commit !== '') {
    /**
     The push runs of that commit, newest first.
     */
    const answer = await readApi({
      runner,
      path: `repos/${repository}/actions/workflows/${PUSH_CHECKS_WORKFLOW}/runs?branch=main&event=push&head_sha=${commit}&per_page=${String(RUNS_OF_A_COMMIT,)}`,
      attempts,
    },);
    /**
     The list the answer holds.
     */
    const runs = answerField({
      value: answer,
      key: 'workflow_runs',
    },);
    /**
     The newest that was not replaced before it started.
     */
    const run = (Array.isArray(runs,) ? runs : []).find(function isKept(candidate: unknown,): boolean {
      return answerField({
        value: candidate,
        key: 'conclusion',
      },)
        !== 'cancelled';
    },);
    if (run === undefined)
      throw new SelectionError(`no push run of ${PUSH_CHECKS_WORKFLOW} tested ${commit}; a newer push replaced it, so publish what a later run proved`,);
    return pushRunOfAnswer(run,);
  }
  /**
   What a failed list read left.
   */
  const note = {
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
  /**
   The finished push runs of `main`, newest first.
   */
  const [newest,] = await finishedRunsOf({
    runner,
    repository,
    workflowFile: PUSH_CHECKS_WORKFLOW,
    attempts,
    note,
  },);
  if (newest === undefined)
    throw new SelectionError(`no finished push run of ${PUSH_CHECKS_WORKFLOW} on main was found${note.failure === '' ? '' : `: ${note.failure}`}`,);
  return {
    id: newest.id,
    headSha: newest.headSha,
  };
}

//endregion Which run to ask

//region What the run says of every package

/**
 Whether a tracked path is a package folder's own `BUILD` file or manifest.

 @param path - repository-relative path

 @returns whether it is

 @example
 ```ts
 isBuildOrManifest('package/logger/core/BUILD'); // true
 ```
 */
function isBuildOrManifest(path: string,): boolean {
  /**
   Where the file's name begins.
   */
  const nameAt = path.lastIndexOf('/',);
  /**
   The file's name.
   */
  const name = path.slice(nameAt + 1,);
  return ((name === 'BUILD') || (name === 'package.json'))
    && isPackageFolder(path.slice(
      0,
      nameAt,
    ),);
}

/**
 What the push checks of one run say of every package of the commit it ran at.

 The commit is fetched first, since the checkout holds only the commit of the workflow that reads it.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param run - the run

 @param attempts - how many times one read may be tried

 @returns one result per folder that holds a manifest

 @throws {@link SelectionError} when the commit cannot be fetched or a read fails

 @example
 ```ts
 await packagePushResultsOf({ runner, repository: 'owner/name', run: { id: 1, headSha }, attempts: 3 });
 ```
 */
export async function packagePushResultsOf({
  runner,
  repository,
  run,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly run: PushRun;
  readonly attempts: number;
},): Promise<readonly PackagePushResult[]> {
  /**
   How fetching the commit went.
   */
  const fetched = await runner({
    program: 'git',
    args: [
      'fetch',
      '--no-tags',
      '--depth=1',
      'origin',
      run.headSha,
    ],
  },);
  if (fetched.code !== 0)
    throw new SelectionError(`commit ${run.headSha} of run ${String(run.id,)} could not be fetched: ${fetched.stderr.trim()}`,);
  /**
   The record steps of the run's jobs, and the files of its commit.
   */
  const [jobs, manifests, files, excuses,] = await Promise.all([
    readApi({
      runner,
      path: `repos/${repository}/actions/runs/${String(run.id,)}/jobs${JOB_QUERY}`,
      attempts,
    },),
    manifestsOf({
      commit: run.headSha,
      runner,
    },),
    packageFilesOf({
      commit: run.headSha,
      runner,
      isWanted: isBuildOrManifest,
    },),
    fileTextOf({
      runner,
      commit: run.headSha,
      path: EXCUSE_LIST,
    },),
  ],);
  /**
   What the package tests check can run at that commit, as the push decided it.
   */
  const { testablePackages, } = await packageInputsOf({
    commit: run.headSha,
    runner,
    namedChecks: '',
    manifests,
  },);
  /**
   What the run has on record, by check id.
   */
  const records = recordEntriesInJobsOf({
    jobs: stepsOf(jobs,),
    checks: CHECK_CATALOGUE,
  },);
  /**
   Every folder's text of its `BUILD` file, by folder.
   */
  const buildTexts = new Map(files.filter(function isBuild(read,): boolean {
    return read.path
      .endsWith('/BUILD',);
  },)
    .map(function byFolder(read,): readonly [
      string,
      string
    ] {
      return [
        read.path
          .slice(
            0,
            -'/BUILD'.length,
          ),
        read.text,
      ] as const;
    },),);
  return files.filter(function isManifest(read,): boolean {
    return read.path
      .endsWith('/package.json',);
  },)
    .map(function resultOf(read,): PackagePushResult {
      /**
       The manifest's folder.
       */
      const folder = read.path
        .slice(
          0,
          -'/package.json'.length,
        );
      return packagePushResultOf({
        folder,
        buildText: buildTexts.get(folder,) ?? '',
        testable: testablePackages,
        records,
        headCommit: run.headSha,
        excuseText: excuses.present ? excuses.value : '{}',
      },);
    },);
}

//endregion What the run says of every package
