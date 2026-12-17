/**
 The host's reads of a worktree's remote name, the branch that holds its commit, and the push command a refusal gives.

 The remote follows Git's own push order: the branch's `pushRemote`, then `remote.pushDefault`, then the branch's
 `remote`, and finally `origin` or the only remote the repository holds.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  NOT_FOUND,
  gitQueryOutcomeOf,
  gitSettingOf,
} from './native-rented-git-query.ts';

/**
 The remote a rented call asks about and later names in the push command.

 @param root - the checkout whose configuration is read

 @returns the remote's name, or {@link NOT_FOUND} when the repository names none

 @example
 ```ts
 await remoteNameOf({ root: '/work' });
 ```
 */
export async function remoteNameOf({ root, }: { readonly root: string; },): Promise<string | typeof NOT_FOUND> {
  /**
   The current branch's short name, absent on a detached HEAD.
   */
  const branchOutcome = await gitQueryOutcomeOf({
    root,
    args: [
      'symbolic-ref',
      '--quiet',
      '--short',
      'HEAD',
    ],
  },);
  /**
   The current branch's name, or empty text on a detached HEAD.
   */
  const branch = (branchOutcome.status === 0) ? branchOutcome.stdout
    .trim() : '';
  /**
   The settings that name a push remote, in Git's own order.
   */
  const keys = [
    ...((branch.length > 0) ? [`branch.${branch}.pushRemote`,] : []),
    'remote.pushDefault',
    ...((branch.length > 0) ? [`branch.${branch}.remote`,] : []),
  ];
  /**
   Every setting's value, read together and picked in that order.
   */
  const values = await Promise.all(keys.map(function read(key: string,): Promise<string | typeof NOT_FOUND> {
    return gitSettingOf({
      root,
      key,
    },);
  },),);
  /**
   The first named remote, when a setting names one that is not the local repository.
   */
  const named = values.find(function namesARemote(value: string | typeof NOT_FOUND,): boolean {
    return ((typeof value) === 'string') && (value !== '.');
  },);
  if ((typeof named) === 'string')
    return named;
  /**
   What `git remote` printed, one name per line.
   */
  const remotesOutcome = await gitQueryOutcomeOf({
    root,
    args: ['remote',],
  },);
  if (remotesOutcome.status !== 0)
    return NOT_FOUND;
  /**
   Every remote name the repository holds.
   */
  const remotes = remotesOutcome.stdout
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function namedLine(line: string,): boolean {
      return line.length > 0;
    },);
  if (remotes.includes('origin',))
    return 'origin';
  return remotes[0] ?? NOT_FOUND;
}

/**
 A branch that holds a commit, for the command a refusal gives.

 Local branches are read only to name the command a person types; whether the commit is published is asked of the
 remote separately.

 @param root - the checkout whose local branches are read

 @param commit - the full commit hash

 @returns the current branch when it holds the commit, otherwise a local branch that does, or {@link NOT_FOUND}

 @example
 ```ts
 await branchHoldingOf({ root: '/work', commit });
 ```
 */
export async function branchHoldingOf({
  root,
  commit,
}: {
  readonly root: string;
  readonly commit: string;
},): Promise<string | typeof NOT_FOUND> {
  /**
   The current branch's short name, absent on a detached HEAD.
   */
  const currentOutcome = await gitQueryOutcomeOf({
    root,
    args: [
      'symbolic-ref',
      '--quiet',
      '--short',
      'HEAD',
    ],
  },);
  /**
   The current branch's name, when the worktree is on one.
   */
  const current = (currentOutcome.status === 0) ? currentOutcome.stdout
    .trim() : '';
  if (current.length > 0) {
    /**
     Whether the current branch holds the commit.
     */
    const contains = await gitQueryOutcomeOf({
      root,
      args: [
        'merge-base',
        '--is-ancestor',
        commit,
        `refs/heads/${current}`,
      ],
    },);
    if (contains.status === 0)
      return current;
  }
  /**
   Every local branch Git reports as holding the commit.
   */
  const branchesOutcome = await gitQueryOutcomeOf({
    root,
    args: [
      'for-each-ref',
      '--contains',
      commit,
      '--format=%(refname:short)',
      'refs/heads',
    ],
  },);
  if (branchesOutcome.status !== 0)
    return NOT_FOUND;
  /**
   The first branch name Git printed.
   */
  const first = branchesOutcome.stdout
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .find(function named(line: string,): boolean {
      return line.length > 0;
    },);
  return first ?? NOT_FOUND;
}

/**
 The command a person runs to push the commit.

 @param remote - the remote name

 @param commit - the full commit hash

 @param branch - a local branch that holds the commit, when one does

 @returns a plain `git push` command that publishes the commit

 @example
 ```ts
 pushCommandOf({ remote: 'origin', commit, branch: 'main' }); // 'git push origin main'
 ```
 */
export function pushCommandOf({
  remote,
  commit,
  branch,
}: {
  readonly remote: string;
  readonly commit: string;
  readonly branch?: string;
},): string {
  if (branch !== undefined)
    return `git push ${remote} ${branch}`;
  return `git push ${remote} ${commit}:refs/heads/rented-${commit}`;
}
