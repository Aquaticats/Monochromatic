/**
 Which commit a rented machine works on, and how the host decides before any machine is made.

 A rented call used to pack the worktree into an archive and push it: on 2026-12-16 the whole gate's archive was
 448,236,712 bytes and a Beam push moved 16 MiB in 24.2 s. This module asks the commit's remote with a promptless
 query: a remote that holds the commit answers its full hash and an anonymous URL the machine fetches; a remote that
 does not answer answers the old archive push with one reason; a remote that answers without the commit refuses here
 with the command that pushes it, before a machine is made.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { anonymousRemoteUrlOf, } from './native-rented-commit-address.ts';
import {
  branchHoldingOf,
  pushCommandOf,
  remoteNameOf,
} from './native-rented-commit-remote.ts';
import {
  headCommitOf,
  isPublishedAtRemoteOf,
  remoteRefsOf,
} from './native-rented-commit-published.ts';
import { gitSettingOf, } from './native-rented-git-query.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';

/**
 One commit a machine can fetch from its anonymous remote: its full hash and the URL without credentials.
 */
export type RentedFetchedCommit = {
  /**
   The full hash the machine checks before building.
   */
  readonly commit: string;
  /**
   The remote URL with every credential and query removed.
   */
  readonly remoteUrl: string;
};

/**
 How a rented call gets the commit's tree once the host has asked its remote.

 `fetch` names the full commit hash and the anonymous URL the machine fetches; `push` is the old archive path, and
 `reason` is one clause saying why it was taken.
 */
export type RentedCommitSource =
  | (RentedFetchedCommit & {
    /**
     The machine checks out the commit from its remote.
     */
    readonly kind: 'fetch';
  })
    | {
    /**
     The machine gets this workstation's archive as before.
     */
      readonly kind: 'push';
    /**
     One clause saying why the archive is pushed, printed by the call on one line.
     */
      readonly reason: string;
    };

/**
 Decide whether a rented call fetches the commit from its remote or pushes the archive as before.

 The remote is asked before any machine is made. A remote that answers and does not hold the commit refuses the call with
 the command that pushes it. A remote that does not answer, or whose URL cannot be fetched anonymously, answers the old
 archive path with one reason clause. A remote that holds the commit answers the full hash and the anonymous URL.

 @param root - the worktree whose commit and remote are read

 @returns the fetch plan or the old archive plan with its reason

 @throws RentedMachineError when the worktree has no full commit, or when the remote answered and does not hold it

 @example
 ```ts
 await commitSourceOf({ root: '/work' });
 ```
 */
export async function commitSourceOf({ root, }: { readonly root: string; },): Promise<RentedCommitSource> {
  /**
   The full commit the worktree is at.
   */
  const commit = await headCommitOf({ root, },);
  /**
   The remote a plain push of the worktree's branch would use.
   */
  const remote = await remoteNameOf({ root, },);
  if ((typeof remote) === 'symbol') {
    return {
      kind: 'push',
      reason: 'the repository names no remote, so this call pushes the worktree snapshot as before',
    };
  }
  /**
   What the remote answered about its refs.
   */
  const remoteRefs = await remoteRefsOf({
    root,
    remote,
  },);
  if (remoteRefs.kind === 'unanswered') {
    return {
      kind: 'push',
      reason: `the remote '${remote}' did not answer, so this call pushes the worktree snapshot as before`,
    };
  }
  /**
   Whether the remote answered with the commit in reach.
   */
  const pushed = await isPublishedAtRemoteOf({
    root,
    remote,
    commit,
    shas: remoteRefs.shas,
  },);
  if (!pushed) {
    /**
     A local branch that holds the commit, when one does.
     */
    const branch = await branchHoldingOf({
      root,
      commit,
    },);
    throw new RentedMachineError(`the commit ${commit} is not pushed to '${remote}', so no machine is made: push it with '${pushCommandOf({
      remote,
      commit,
      ...((typeof branch) === 'symbol' ? {} : { branch, }),
    },)}' and run this call again`,);
  }
  /**
   The remote URL as the repository configures it, without asking Git to rewrite it.
   */
  const configuredUrl = await gitSettingOf({
    root,
    key: `remote.${remote}.url`,
  },);
  if ((typeof configuredUrl) === 'symbol') {
    return {
      kind: 'push',
      reason: `the remote '${remote}' has no URL, so this call pushes the worktree snapshot as before`,
    };
  }
  /**
   The anonymous URL the machine can fetch, or its refusal when the URL is local or unsupported.
   */
  const anonymous = anonymousRemoteUrlOf({ url: configuredUrl, },);
  if (anonymous.kind === 'refused') {
    return {
      kind: 'push',
      reason: `the remote '${remote}' cannot be fetched anonymously from the machine, so this call pushes the worktree snapshot as before`,
    };
  }
  return {
    kind: 'fetch',
    commit,
    remoteUrl: anonymous.url,
  };
}
