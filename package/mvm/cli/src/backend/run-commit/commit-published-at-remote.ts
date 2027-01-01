/**
 Deciding whether one commit is published at a remote: a branch or tag tip
 names it, or this checkout's objects show one of those tips reaches it, or the
 remote answers a fetch of the commit itself.

 The fetch of the commit itself runs in an empty bare repository of its own, at
 the anonymous URL the machine will use, so an object this checkout already
 holds cannot answer for the remote.

 @module
 */

import {
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchParent, } from '@monochromatic-dev/scratch-parent/ts';

import {
  gitFailureWordsOf,
  gitQueryOf,
} from './commit-git-query.ts';
import {
  remoteRefsOf,
  REMOTE_UNANSWERED,
} from './commit-remote.ts';

//region Refs

/**
 Arguments of one `git rev-list` call that prints a commit when any tip reaches
 the commit.

 @param commit - full commit hash to test

 @param tips - commit-ish objects the remote lists now

 @returns Git arguments naming one ancestry-path range per tip

 @example
 ```ts
 ancestryRangesArgs({ commit: 'a'.repeat(40), tips: ['b'.repeat(40)] });
 ```
 */
function ancestryRangesArgs({
  commit,
  tips,
}: {
  readonly commit: string;
  readonly tips: readonly string[];
},): readonly string[] {
  return [
    'rev-list',
    '--max-count=1',
    '--ancestry-path',
    ...tips.map(function rangeOf(tip: string,): string {
      return `${commit}..${tip}`;
    },),
  ];
}

/**
 Whether any remote tip reaches the commit, from objects this checkout holds.

 @param root - checkout holding the objects

 @param commit - full commit hash to test

 @param tips - commit-ish objects the remote lists now, at least one

 @returns whether any tip reaches the commit

 @example
 ```ts
 await anyTipReachesCommitOf({ root: '/work', commit, tips });
 ```
 */
async function anyTipReachesCommitOf({
  root,
  commit,
  tips,
}: {
  readonly root: string;
  readonly commit: string;
  readonly tips: readonly string[];
},): Promise<boolean> {
  /**
   Answer of the one ancestry-path query over every tip.
   */
  const answer = await gitQueryOf({
    args: ancestryRangesArgs({
      commit,
      tips,
    },),
    root,
  },);
  if (answer.status !== 0)
    return false;
  return answer.stdout
    .trim()
    .length
    > 0;
}

//endregion Refs

//region Publication

/**
 Whether the remote answers a fetch of exactly this commit, from an empty bare
 repository of its own so an object this checkout holds cannot answer for it.

 @param commit - full commit hash

 @param remoteUrl - anonymous URL the machine fetches from

 @returns whether the remote served the commit, or {@link REMOTE_UNANSWERED} when it did not answer at all afterwards

 @example
 ```ts
 await remoteFetchesCommitOf({ commit, remoteUrl: 'https://example.invalid/owner/repo.git' });
 ```
 */
async function remoteFetchesCommitOf({
  commit,
  remoteUrl,
}: {
  readonly commit: string;
  readonly remoteUrl: string;
},): Promise<boolean | typeof REMOTE_UNANSWERED> {
  /**
   Empty bare repository receiving the fetched commit.
   */
  const folder = await mkdtemp(join(
    await scratchParent({ name: 'mvm', },),
    'commit-at-remote-',
  ),);
  /**
   Removal of the temporary repository when this function ends.
   */
  await using _removed = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        folder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   Answer of the empty bare repository's creation.
   */
  const made = await gitQueryOf({
    args: [
      'init',
      '--bare',
      '--quiet',
    ],
    root: folder,
  },);
  if (made.status !== 0)
    throw new Error(`an empty repository to ask the remote for commit ${commit} could not be made: ${gitFailureWordsOf(made,)}`,);
  /**
   Answer of the fetch of that one commit alone: depth one, no tags, no folder
   listings and no file contents.
   */
  const fetched = await gitQueryOf({
    args: [
      'fetch',
      '--quiet',
      '--depth=1',
      '--filter=tree:0',
      '--no-tags',
      remoteUrl,
      commit,
    ],
    root: folder,
  },);
  if (fetched.status === 0)
    return true;
  if (fetched.endedAfterMs !== undefined)
    return REMOTE_UNANSWERED;
  return (await remoteRefsOf({
    remote: remoteUrl,
    root: folder,
  },)) === REMOTE_UNANSWERED
    ? REMOTE_UNANSWERED
    : false;
}

/**
 Whether the remote's answered refs or its answer to a fetch of the commit
 prove the commit is published.

 A remote ref at the commit proves it, and so does a branch or tag tip this
 checkout's objects show reaching the commit. A commit that is none of the
 answered tips makes Git ask the remote for exactly that commit at the anonymous
 URL the machine will use.

 @param root - checkout whose objects are read

 @param commit - full commit hash

 @param remoteUrl - anonymous URL the machine fetches from

 @param shas - every sha the remote listed

 @returns whether the commit is pushed, or {@link REMOTE_UNANSWERED} when the remote did not answer the fetch

 @throws Error when the checkout cannot run Git

 @example
 ```ts
 await isPublishedAtRemoteOf({ root: '/work', remoteUrl: 'https://example.invalid/owner/repo.git', commit, shas });
 ```
 */
export async function isPublishedAtRemoteOf({
  root,
  commit,
  remoteUrl,
  shas,
}: {
  readonly root: string;
  readonly commit: string;
  readonly remoteUrl: string;
  readonly shas: ReadonlySet<string>;
},): Promise<boolean | typeof REMOTE_UNANSWERED> {
  if (shas.has(commit,))
    return true;
  /**
   Every tip the remote's branches and tags name now.
   */
  const tips = [...shas,];
  if (tips.length === 0)
    return false;
  if (await anyTipReachesCommitOf({
    commit,
    root,
    tips,
  },))
    return true;
  return remoteFetchesCommitOf({
    commit,
    remoteUrl,
  },);
}

//endregion Publication
