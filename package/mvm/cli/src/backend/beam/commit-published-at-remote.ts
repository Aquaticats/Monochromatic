/**
 Deciding whether one commit is published at a remote: a branch or tag tip
 names it, or the commit is an ancestor of one of those tips.

 A commit that is none of the tips makes Git fetch the remote's tips into this
 checkout's object store, with no branch, remote-tracking or tag name written,
 so reachability is read from the remote's own refs and never from a stale
 remote-tracking name.

 @module
 */

import { gitQueryOf, } from './commit-git-query.ts';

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
 Checks whether one individual tip reaches the commit.

 @param root - checkout to run Git in

 @param commit - full commit hash to test

 @param tip - one commit-ish object

 @returns whether the commit is an ancestor of the tip

 @example
 ```ts
 await oneTipReachesCommitOf({ root: '/work', commit, tip });
 ```
 */
async function oneTipReachesCommitOf({
  root,
  commit,
  tip,
}: {
  readonly root: string;
  readonly commit: string;
  readonly tip: string;
},): Promise<boolean> {
  /**
   Answer of `git merge-base --is-ancestor`.
   */
  const answer = await gitQueryOf({
    args: [
      'merge-base',
      '--is-ancestor',
      commit,
      tip,
    ],
    root,
  },);
  return answer.status === 0;
}

/**
 Whether any remote tip reaches the commit, from objects this checkout holds.

 @param root - checkout holding the objects

 @param commit - full commit hash to test

 @param tips - commit-ish objects the remote lists now

 @param perTipFallback - whether to test each tip alone when the combined
 query fails, as a tag pointing at a non-commit object makes it do

 @returns whether any tip reaches the commit

 @example
 ```ts
 await anyTipReachesCommitOf({ root: '/work', commit, tips, perTipFallback: false });
 ```
 */
async function anyTipReachesCommitOf({
  root,
  commit,
  tips,
  perTipFallback,
}: {
  readonly root: string;
  readonly commit: string;
  readonly tips: readonly string[];
  readonly perTipFallback: boolean;
},): Promise<boolean> {
  if (tips.length === 0)
    return false;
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
  if (answer.status === 0)
    return answer.stdout
      .trim()
      .length
      > 0;
  if (!perTipFallback)
    return false;
  for (const tip of tips) {
    // oxlint-disable-next-line no-await-in-loop -- one tip at a time only on the rare failed query
    if (await oneTipReachesCommitOf({
      commit,
      root,
      tip,
    },))
      return true;
  }
  return false;
}

//endregion Refs

//region Publication

/**
 Whether the remote's answered refs prove the commit is published.

 A remote ref at the commit proves it, and so does a branch or tag tip that
 reaches the commit. A commit that is none of the answered tips makes one
 fetch of those tips into this checkout's object store with
 `--no-write-fetch-head` and no destination ref, so no branch, remote-tracking
 or tag name changes, and the reachability test then reads the tips the remote
 listed, never a local remote-tracking name that may be stale.

 @param root - checkout whose configured remote is asked

 @param remote - remote name

 @param commit - full commit hash

 @param shas - every sha the remote listed

 @returns whether the commit is pushed

 @throws Error when the checkout cannot run Git

 @example
 ```ts
 await isPublishedAtRemoteOf({ root: '/work', remote: 'origin', commit, shas });
 ```
 */
export async function isPublishedAtRemoteOf({
  root,
  remote,
  commit,
  shas,
}: {
  readonly root: string;
  readonly remote: string;
  readonly commit: string;
  readonly shas: ReadonlySet<string>;
},): Promise<boolean> {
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
    perTipFallback: false,
    root,
    tips,
  },))
    return true;
  /**
   Answer of the fetch that brings the remote's tips into this object store.
   */
  const fetched = await gitQueryOf({
    args: [
      'fetch',
      '--quiet',
      '--no-tags',
      '--no-write-fetch-head',
      '--refmap=',
      '--stdin',
      remote,
    ],
    input: `${tips.join('\n',)}\n`,
    root,
  },);
  if (fetched.status !== 0)
    return false;
  return anyTipReachesCommitOf({
    commit,
    perTipFallback: true,
    root,
    tips,
  },);
}

//endregion Publication
