/**
 Which commit a Beam run works on, and the host checks before any machine is made.

 Only what is pushed to the public repository can be fetched by a machine: the
 command refuses a worktree with uncommitted changes, asks the configured remote
 whether it holds the commit, and refuses with the push command when it does not.
 The remote URL is stripped of credentials before it is handed to the machine.

 @module
 */

import {
  GIT_STATUS_TIMEOUT_MS,
  gitFailureWordsOf,
  gitQueryOf,
} from './commit-git-query.ts';
import {
  anonymousRemoteUrlOf,
  branchHoldingOf,
  isFullCommitHashOf,
  NO_BRANCH,
  pushCommandOf,
  remoteNameOf,
  remoteRefsOf,
  remoteUrlOf,
  REMOTE_UNANSWERED,
} from './commit-remote.ts';
import { isPublishedAtRemoteOf, } from './commit-published-at-remote.ts';
import { VM_PREFIX, } from '../../config.ts';

//region Shape

/**
 One commit a machine can fetch from its anonymous remote.
 */
export type CommitSource = {
  /**
   Full hash the machine checks before running anything.
   */
  readonly commit: string;
  /**
   Remote URL without credentials, query or fragment.
   */
  readonly remoteUrl: string;
};

//endregion Shape

//region Preflight

/**
 Reads the worktree's commit and the anonymous remote URL the machine fetches it from.

 Refuses a worktree with uncommitted changes, a commit the remote does not hold,
 and a remote that did not answer or cannot be fetched anonymously.

 @param root - worktree to read

 @returns the commit hash and anonymous remote URL

 @throws Error when the worktree has uncommitted changes, has no full commit, names no remote, the remote does not answer, the commit is not pushed, or the URL cannot be fetched anonymously

 @example
 ```ts
 const source = await commitSourceOf({ root: '/work' });
 ```
 */
export async function commitSourceOf({ root, }: { readonly root: string; },): Promise<CommitSource> {
  /**
   Answer of the worktree status query.
   */
  const status = await gitQueryOf({
    args: [
      'status',
      '--porcelain',
      '--untracked-files=normal',
    ],
    longestMs: GIT_STATUS_TIMEOUT_MS,
    root,
  },);
  if (status.status !== 0)
    throw new Error(`the worktree at '${root}' could not be read by git status, so no machine is made: ${gitFailureWordsOf(status,)}`,);
  if (status.stdout
    .trim()
    .length
    > 0) {
    /**
     Lines of the status answer that stand after stale untracked folders are dropped.

     Git's untracked cache can keep listing `?? pkg/b/` after the last
     untracked file in it was deleted while ignored files remain. Only folder
     entries ending in a slash can be stale, so one `ls-files --others` question
     over those folders tells which still hold a real new file; a failed
     question keeps the first answer.
     */
    const lines = status.stdout
      .split('\n',)
      .filter(function notEmpty(line: string,): boolean {
        return line.length > 0;
      },);
    /**
     Folder entries that could be stale.
     */
    const folders = lines
      .filter(function folderEntry(line: string,): boolean {
        return line.startsWith('?? ',)
          && line.endsWith('/',);
      },)
      .map(function folderName(line: string,): string {
        return line.slice(3, -1,);
      },);
    /**
     Lines that remain after dropping the stale folders.
     */
    let remaining = lines;
    if (folders.length > 0) {
      /**
       Answer of the one `ls-files` question over the folders.
       */
      const live = await gitQueryOf({
        args: [
          '--no-literal-pathspecs',
          'ls-files',
          '--others',
          '--exclude-standard',
          '-z',
          '--',
          ...folders.map(function literalFolder(folder: string,): string {
            return `:(top,literal)${folder}`;
          },),
        ],
        longestMs: GIT_STATUS_TIMEOUT_MS,
        root,
      },);
      if (live.status === 0) {
        /**
         Paths Git says still hold an untracked file.
         */
        const paths = live.stdout
          .split('\0',)
          .filter(function notEmptyPath(path: string,): boolean {
            return path.length > 0;
          },);
        /**
         Folders found to hold a real untracked file.
         */
        const liveFolders = new Set<string>();
        for (const folder of folders) {
          if (paths.some(function below(path: string,): boolean {
            return path === folder || path.startsWith(`${folder}/`,);
          },)) {
            liveFolders.add(folder,);
          }
        }
        remaining = lines.filter(function kept(line: string,): boolean {
          if (!line.startsWith('?? ',) || !line.endsWith('/',))
            return true;
          return liveFolders.has(line.slice(3, -1,),);
        },);
      }
    }
    if (remaining.length > 0)
      throw new Error(
        `the worktree at '${root}' has changes that are not committed, and only a pushed commit is checked out on the machine: commit and push the changes, or clean the worktree, then run this again`,
      );
  }
  /**
   Answer of the HEAD commit query.
   */
  const head = await gitQueryOf({
    args: [
      'rev-parse',
      '--verify',
      'HEAD^{commit}',
    ],
    root,
  },);
  /**
   Full hash Git printed.
   */
  const commit = head.stdout
    .trim();
  if ((head.status !== 0) || (!isFullCommitHashOf(commit,)))
    throw new Error(`the worktree at '${root}' names no full commit at HEAD, so no machine is made`,);
  /**
   Answer of the current branch query.
   */
  const branchAnswer = await gitQueryOf({
    args: [
      'symbolic-ref',
      '--quiet',
      '--short',
      'HEAD',
    ],
    root,
  },);
  /**
   Current branch name, or empty text on a detached HEAD.
   */
  const branch = (branchAnswer.status === 0) ? branchAnswer.stdout
    .trim() : '';
  /**
   Remote a plain push of this branch uses.
   */
  const remote = await remoteNameOf({
    branch,
    root,
  },);
  if (remote.length === 0)
    throw new Error(`the worktree at '${root}' names no remote, so no machine is made: add a remote that holds the pushed commit`,);
  /**
   Refs the remote answered, or the sentinel saying it did not answer.
   */
  const shas = await remoteRefsOf({
    remote,
    root,
  },);
  if (shas === REMOTE_UNANSWERED)
    throw new Error(`the remote '${remote}' did not answer, so no machine is made: check the remote and run this again`,);
  /**
   Whether the remote holds the commit.
   */
  const published = await isPublishedAtRemoteOf({
    commit,
    remote,
    root,
    shas,
  },);
  if (!published) {
    /**
     A local branch holding the commit, or {@link NO_BRANCH}.
     */
    const holding = await branchHoldingOf({
      commit,
      root,
    },);
    throw new Error(
      `the commit ${commit} is not pushed to '${remote}', so no machine is made: push it with '${
        pushCommandOf({
          branch: (holding === NO_BRANCH) ? branch : holding,
          commit,
          remote,
        },)
      }' and run this again`,
    );
  }
  /**
   Configured URL of the remote.
   */
  const configuredUrl = await remoteUrlOf({
    remote,
    root,
  },);
  /**
   The anonymous URL the machine can fetch, or the refusal.
   */
  const anonymous = anonymousRemoteUrlOf(configuredUrl,);
  if (anonymous.kind === 'refused')
    throw new Error(`the remote '${remote}' has no URL that a machine can fetch anonymously, so no machine is made`,);
  return {
    commit,
    remoteUrl: anonymous.url,
  };
}

/**
 The full machine name Beam knows one unprefixed name by.

 @param name - name without mvm's prefix

 @returns full machine name

 @example
 ```ts
 fullBeamNameOf('dev-01'); // 'mvm-dev-01'
 ```
 */
export function fullBeamNameOf(name: string,): string {
  return `${VM_PREFIX}${name}`;
}

//endregion Preflight
