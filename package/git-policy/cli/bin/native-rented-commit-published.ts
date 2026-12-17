/**
 Whether a worktree's full commit hash is already held by its remote.

 The remote is asked with a promptless `git ls-remote`: a failed query is an unanswered remote, which the old archive
 push answers; a successful query proves the commit with a ref at it or with a remote-tracking ref or tag the remote
 still lists that contains it. Local branches never prove publication.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { isFullCommitHashOf, } from './native-rented-commit-address.ts';
import { gitQueryOutcomeOf, } from './native-rented-git-query.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';

/**
 What one `git ls-remote` answer said about the remote's refs.
 */
export type RemoteRefsAnswer =
  | {
    /**
     The remote answered.
     */
    readonly kind: 'read';
    /**
     Every sha the remote's refs printed.
     */
    readonly shas: ReadonlySet<string>;
  }
    | {
    /**
     The remote did not answer, which is what the archive path answers.
     */
      readonly kind: 'unanswered';
    };

/**
 The worktree's full commit hash, checked to be a full hash.

 @param root - the worktree whose `HEAD` is read

 @returns the full commit hash

 @throws RentedMachineError when Git cannot name the commit or names something that is not a full hash

 @example
 ```ts
 await headCommitOf({ root: '/work' });
 ```
 */
export async function headCommitOf({ root, }: { readonly root: string; },): Promise<string> {
  /**
   What Git answered for the worktree's commit.
   */
  const outcome = await gitQueryOutcomeOf({
    root,
    args: [
      'rev-parse',
      '--verify',
      'HEAD^{commit}',
    ],
  },);
  if (outcome.status !== 0)
    throw new RentedMachineError(`the worktree at '${root}' names no commit that can be fetched: git rev-parse HEAD exited ${String(outcome.status,)}`,);
  /**
   The full hash Git printed.
   */
  const commit = outcome.stdout
    .trim();
  if (!isFullCommitHashOf({ text: commit, },))
    throw new RentedMachineError(`the worktree at '${root}' answered '${commit}' for its commit, which is not a full hash`,);
  return commit;
}

/**
 The first whitespace-separated word of one `git ls-remote` line.

 @param line - one line of the remote's answer

 @returns the sha word, or empty text when the line has none

 @example
 ```ts
 firstWordOf({ line: 'a refs/heads/main' }); // 'a'
 ```
 */
function firstWordOf({ line, }: { readonly line: string; },): string {
  /**
   The line without surrounding whitespace.
   */
  const trimmed = line.trim();
  /**
   Where the first whitespace character stands, or no place when none does.
   */
  const at = trimmed.split('')
    .findIndex(function isSpace(character: string,): boolean {
      return (character <= ' ') || (character === '\t');
    },);
  return (at === (-1)) ? trimmed : trimmed.slice(
    0,
    at,
  );
}

/**
 Ask the remote for its refs with a promptless `git ls-remote`.

 @param root - the checkout whose configured remote is asked

 @param remote - the remote name

 @returns the remote's refs, or that it did not answer

 @example
 ```ts
 await remoteRefsOf({ root: '/work', remote: 'origin' });
 ```
 */
export async function remoteRefsOf({
  root,
  remote,
}: {
  readonly root: string;
  readonly remote: string;
},): Promise<RemoteRefsAnswer> {
  /**
   What the remote answered.
   */
  const outcome = await gitQueryOutcomeOf({
    root,
    args: [
      'ls-remote',
      '--refs',
      remote,
    ],
  },);
  if (outcome.status !== 0)
    return { kind: 'unanswered', };
  /**
   Every sha the remote's refs printed.
   */
  const shas = new Set<string>();
  for (const line of outcome.stdout
    .split('\n',)) {
    /**
     The sha at the line's start.
     */
    const sha = firstWordOf({ line, },);
    if (isFullCommitHashOf({ text: sha, },))
      shas.add(sha,);
  }
  return {
    kind: 'read',
    shas,
  };
}

/**
 Whether the remote's answered refs prove the commit is published.

 A remote ref at the commit proves it, and so does a remote-tracking ref or tag whose tip the remote still lists and
 which contains the commit. Local branches are never consulted.

 @param root - the checkout whose remote-tracking refs are read

 @param remote - the remote name

 @param commit - the full commit hash

 @param shas - every sha the remote listed

 @returns whether the commit is pushed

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
   What Git printed for remote-tracking refs and tags that contain the commit.
   */
  const outcome = await gitQueryOutcomeOf({
    root,
    args: [
      'for-each-ref',
      '--contains',
      commit,
      '--format=%(objectname)',
      `refs/remotes/${remote}`,
      'refs/tags',
    ],
  },);
  if (outcome.status !== 0)
    return false;
  return outcome.stdout
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .some(function listed(sha: string,): boolean {
      return shas.has(sha,);
    },);
}
