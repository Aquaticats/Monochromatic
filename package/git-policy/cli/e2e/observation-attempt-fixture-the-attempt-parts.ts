/**
 The attempt contents, names and push records of an attempt observation.
 */

import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  firstParentChain,
  type HistoryCommit,
  mergeOnto,
  stateOf,
  treeBytes,
} from './git-read-fixture.ts';
import type { ContentState, } from './invariant-model-fixture.ts';
import { sameContent, } from './invariant-fixture.ts';
import {
  type AttemptRecord,
  type CapturedPath,
  contentOf,
} from './ledger-fixture.ts';
import type { ScenarioRepository, } from './repository-fixture.ts';

//region Types

/**
 Facts the scenario's setup makes checkable.
 */
export type HookChecks = Readonly<{
  /**
   The scenario's message editor appends a trailer.
   */
  editorTrailer: boolean;
  /**
   The service settles one push record per landed commit,
   the durable trace of the after-commit work the retired `post-commit` hook stood for.
   */
  afterCommitRecords: boolean;
  /**
   Commits are SSH-signed.
   */
  signature: boolean;
}>;

/**
 Trailer the scripted message editor appends (`hook-program-fixture.ts`).
 */
export const EDITOR_TRAILER = 'E2E-Editor-Checked: yes';

/**
 Name prefix of a push record in the service's work directory.
 */
const PUSH_RECORD_PREFIX = 'push-';

/**
 Work directories whose records the service has finished with.
 */
const SETTLED_STATES: readonly string[] = [
  'done',
  'failed',
];

//endregion Types

//region Acceptable contents

/**
 Lists every content the invariant accepts for one captured path:
 the captured bytes,
 plus each clean three-way merge of them onto the landed parent from a candidate preparation base
 (every first-parent commit from `HEAD` before invocation up to the landed parent).

 @param repository - scenario repository

 @param captured - bytes captured at invocation

 @param parent - landed commit's first parent

 @param headBefore - `HEAD` read before invocation

 @param onlyBase - single merge base required by the caller, such as a moved amend's requested base

 @returns acceptable contents

 @example
 ```ts
 await acceptableContents({ repository, captured, parent, headBefore });
 ```
 */
export async function acceptableContents({
  repository,
  captured,
  parent,
  headBefore,
  onlyBase,
}: Readonly<{
  repository: ScenarioRepository;
  captured: CapturedPath;
  parent?: string;
  headBefore: string;
  onlyBase?: string;
}>,): Promise<readonly ContentState[]> {
  /**
   Captured content, always acceptable.
   */
  const direct = contentOf(captured.bytes,);
  if ((parent === undefined) || (captured.bytes === undefined)
    || (parent === headBefore))
    return [direct,];
  /**
   Captured bytes narrowed for the merge closure.
   */
  const other = captured.bytes;
  /**
   Landed parent's bytes.
   */
  const current = await treeBytes({
    repository,
    commit: parent,
    path: captured.path,
  },);
  if (current === 'absent')
    return [direct,];
  /**
   Candidate bases: one the caller requires, or every first-parent base excluding the parent itself whose merge is the captured bytes.
   */
  const bases = onlyBase === undefined
    ? (await firstParentChain({
      repository,
      newest: parent,
      oldest: headBefore,
    },)).filter(function notParent(oid,) {
      return oid !== parent;
    },)
    : [onlyBase,];
  /**
   Merge results per base.
   */
  const merges = await Promise.all(bases.map(async function mergeFrom(base,) {
    /**
     Base bytes.
     */
    const baseBytes = await treeBytes({
      repository,
      commit: base,
      path: captured.path,
    },);
    return baseBytes === 'absent' ? 'conflict' : await mergeOnto({
      repository,
      current,
      base: baseBytes,
      other,
    },);
  },),);
  return [
    direct,
    ...merges.flatMap(function cleanMerge(merge,) {
      return merge === 'conflict' ? [] : [contentOf(merge,),];
    },),
  ];
}

/**
 Lists the landed parent's bytes of a path as acceptable when a later capture of that path landed them
 (capture order,
 `SPEC.md` "Capture order"):
 another attempt that started after this one captured the same path with exactly those bytes,
 and its commit lies on the first-parent line from `HEAD` before invocation to the landed parent.
 The replayed commit then kept the landed entry of the path,
 as native sequential commits of the two captures would leave it.

 @param repository - scenario repository

 @param attempt - attempt owning the landing

 @param captured - this attempt's capture of the path

 @param parent - landed commit's first parent

 @param attempts - every recorded attempt

 @param history - local-branch history

 @returns the parent's bytes when a later capture landed them, otherwise nothing

 @example
 ```ts
 await laterCaptureContents({ repository, attempt, captured, parent, attempts, history });
 ```
 */
export async function laterCaptureContents({
  repository,
  attempt,
  captured,
  parent,
  attempts,
  history,
}: Readonly<{
  repository: ScenarioRepository;
  attempt: AttemptRecord;
  captured: CapturedPath;
  parent?: string;
  attempts: readonly AttemptRecord[];
  history: readonly HistoryCommit[];
}>,): Promise<readonly ContentState[]> {
  if ((parent === undefined) || (parent === attempt.headBefore)
    || (attempt.mode !== 'explicit'))
    return [];
  /**
   Parent's content of the path.
   */
  const current = stateOf(await treeBytes({
    repository,
    commit: parent,
    path: captured.path,
  },),);
  /**
   Commits the replay moved over.
   */
  const moved = new Set((await firstParentChain({
    repository,
    newest: parent,
    oldest: attempt.headBefore,
  },)).filter(function afterHeadBefore(oid,) {
    return oid !== attempt.headBefore;
  },),);
  /**
   Whether a later explicit capture of the path with those bytes landed in between.
   */
  const landedLater = attempts.some(function laterCapture(other,) {
    return (other.startedAt > attempt.startedAt)
      && (other.mode === 'explicit')
      && other.captured
        .some(function samePathAndBytes(entry,) {
          return (entry.path === captured.path) && sameContent({
            left: contentOf(entry.bytes,),
            right: current,
          },);
        },)
      && history.some(function carriesToken(commit,) {
        return moved.has(commit.oid,)
          && commit.message
            .includes(`[${other.token}]`,);
      },);
  },);
  return landedLater ? [current,] : [];
}

//endregion Acceptable contents

//region Attempts

/**
 Lists the file names in a directory, none when it does not exist.

 @param directory - directory to list

 @returns entry names

 @example
 ```ts
 await readNames('/work/s1/repo/.git/monochromatic-git-policy-cli/work/done');
 ```
 */
async function readNames(directory: string,): Promise<readonly string[]> {
  try {
    return await readdir(directory,);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Counts the settled push records the service holds per landed commit.
 The wrapper writes one `push-<oid>` record under `monochromatic-git-policy-cli/work/pending` for every commit that landed,
 and the service moves it to `done`, or to `failed` after too many tries.

 @param repository - scenario repository

 @returns settled push records per commit ID

 @example
 ```ts
 await settledPushRecords(repository);
 ```
 */
export async function settledPushRecords(repository: ScenarioRepository,): Promise<ReadonlyMap<string, number>> {
  /**
   Names of every settled record.
   */
  const names = (await Promise.all(SETTLED_STATES.map(async function listState(state,) {
    return await readNames(join(
      repository.gitDir,
      'monochromatic-git-policy-cli',
      'work',
      state,
    ),);
  },),)).flat();
  /**
   Commit IDs the push records name.
   */
  const oids = names.flatMap(function pushOid(name,): readonly string[] {
    return name.startsWith(PUSH_RECORD_PREFIX,) ? [name.slice(PUSH_RECORD_PREFIX.length,),] : [];
  },);
  return new Map([...Map.groupBy(
    oids,
    function byOid(oid,) {
      return oid;
    },
  ),].map(function recordCount([oid, records,]: readonly [
    string,
    readonly string[]
  ],) {
    return [
      oid,
      records.length,
    ] as const;
  },),);
}
