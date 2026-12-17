/**
 The leftover, staged and published checks of a run observation.
 */

import { readdir, } from 'node:fs/promises';
import {
  type HistoryCommit,
  isAncestor,
} from './git-read-fixture.ts';
import type { StagedDifference, } from './invariant-model-fixture.ts';
import { sameContent, } from './invariant-fixture.ts';
import { classifyLeftovers, } from './leftover-fixture.ts';
import {
  type AttemptRecord,
  contentOf,
} from './ledger-fixture.ts';
import { runBytes, } from './process-fixture.ts';
import {
  realGit,
  type ScenarioRepository,
} from './repository-fixture.ts';

//region Repository state

/**
 Prefix of the reference a commit that was built and did not land is kept on.
 The line the person is told names it,
 so it is the shelf for that commit rather than leftover state:
 the wrapper never removes it, and a scenario that checks it reads it.
 */
const KEPT_REFERENCE_PREFIX = 'refs/cli-git/kept/';

/**
 Lists leftover transaction state:
 `refs/cli-git/` refs other than the kept ones,
 plus the entries {@link classifyLeftovers} reports.

 @param repository - scenario repository

 @returns leftover descriptions

 @example
 ```ts
 await findLeftovers(repository);
 ```
 */
export async function findLeftovers(repository: ScenarioRepository,): Promise<readonly string[]> {
  /**
   Private refs, loose or packed, each named for the commit it holds or for the one it keeps.
   */
  const refs = (await realGit({
    repository,
    args: [
      'for-each-ref',
      '--format=%(refname)',
      'refs/cli-git/',
    ],
  },))
    .split('\n',)
    .filter(function nonEmpty(line,) {
      return (line !== '') && (!line.startsWith(KEPT_REFERENCE_PREFIX,));
    },);
  /**
   Every entry under the common directory, relative to it.
   */
  const entries = await readdir(
    repository.commonDir,
    { recursive: true, },
  );
  return [
    ...refs,
    ...classifyLeftovers(entries,)
      .map(function relative(entry,) {
        return `.git/${entry}`;
      },),
  ];
}

/**
 Lists real-index paths that differ from `HEAD` and classifies each.

 @param repository - scenario repository

 @param stagedByHarness - paths the harness deliberately left staged

 @param replaced - contents per path that landed commits replaced

 @returns staged differences

 @example
 ```ts
 await findStagedDifferences({ repository, stagedByHarness, replaced });
 ```
 */
export async function findStagedDifferences({
  repository,
  stagedByHarness,
  replaced,
}: Readonly<{
  repository: ScenarioRepository;
  stagedByHarness: ReadonlySet<string>;
  replaced: ReadonlyMap<string, readonly ReturnType<typeof contentOf>[]>;
}>,): Promise<readonly StagedDifference[]> {
  /**
   Paths whose index entry differs from `HEAD`.
   */
  const paths = (await realGit({
    repository,
    args: [
      'diff',
      '--cached',
      '--no-renames',
      '--name-only',
      '-z',
      'HEAD',
    ],
  },))
    .split('\0',)
    .filter(function nonEmpty(path,) {
      return path !== '';
    },);
  return await Promise.all(paths.map(async function classify(path,): Promise<StagedDifference> {
    /**
     Stage-0 entry line.
     */
    const listed = await realGit({
      repository,
      args: [
        'ls-files',
        '--stage',
        '-z',
        '--',
        path,
      ],
    },);
    /**
     Staged blob ID, absent for a staged deletion.
     */
    const oid = listed === '' ? undefined : listed.split(' ',)[1];
    /**
     Staged content.
     */
    const staged = oid === undefined
      ? contentOf()
      : contentOf(await runBytes({
        command: repository.realGit,
        args: [
          'cat-file',
          'blob',
          oid,
        ],
        cwd: repository.worktree,
        env: repository.realEnv,
      },),);
    return {
      path,
      expectedByHarness: stagedByHarness.has(path,),
      revertsLandedContent: (replaced.get(path,) ?? []).some(function equalsReplaced(content,) {
        return sameContent({
          left: content,
          right: staged,
        },);
      },),
    };
  },),);
}

/**
 Lists the landed amends that replaced an already-published commit:
 commits after them cannot fast-forward the remote.

 @param repository - scenario repository

 @param attempts - recorded attempts

 @param history - local-branch history

 @returns landed amend commits

 @example
 ```ts
 await findAmendedPublished({ repository, attempts, history });
 ```
 */
export async function findAmendedPublished({
  repository,
  attempts,
  history,
}: Readonly<{
  repository: ScenarioRepository;
  attempts: readonly AttemptRecord[];
  history: readonly HistoryCommit[];
}>,): Promise<readonly string[]> {
  /**
   Landed amend commits with the commit each replaced.
   */
  const amends = attempts
    .filter(function landedAmend(attempt,) {
      return (attempt.mode === 'amend') && (attempt.outcome
        .exitCode
        === 0);
    },)
    .flatMap(function landedCommits(attempt,) {
      return history
        .filter(function carries(commit,) {
          return commit.message
            .includes(`[${attempt.token}]`,);
        },)
        .map(function replaced(commit,): Readonly<{
          oid: string;
          replaced: string;
        }> {
          return {
            oid: commit.oid,
            replaced: attempt.headBefore,
          };
        },);
    },);
  /**
   Whether the remote had each replaced commit.
   */
  const published = await Promise.all(amends.map(async function wasPublished(amend,) {
    return await isAncestor({
      repository,
      gitDir: repository.remote,
      oid: amend.replaced,
      ref: `refs/heads/${repository.branch}`,
    },);
  },),);
  return amends
    .filter(function isPublished(
      _amend,
      index,
    ) {
      return published[index] === true;
    },)
    .map(function oidOf(amend,) {
      return amend.oid;
    },);
}
