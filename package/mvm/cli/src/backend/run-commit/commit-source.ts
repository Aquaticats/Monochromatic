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
 What `git status --porcelain` writes before the name of something nobody tracks.
 */
const UNTRACKED_MARK = '?? ';

/**
 Reads the folder a status line lists as untracked.

 @param line - one line of `git status --porcelain`

 @returns the folder without its closing slash, or empty text when the line names no folder
 */
function untrackedFolderIn(line: string,): string {
  if ((!line.startsWith(UNTRACKED_MARK,)) || (!line.endsWith('/',)))
    return '';
  return line.slice(
    UNTRACKED_MARK.length,
    -1,
  );
}

/**
 Leaves out of a status answer the folders that hold no new file any more.

 Git's untracked cache can keep listing `?? pkg/b/` after the last untracked file
 in it was deleted while ignored files remain. Only a folder entry can be stale,
 so one `git ls-files --others` question over those folders, which reads no such
 cache, tells which still hold a new file. A failed question keeps every line.

 @param lines - lines of the status answer

 @param root - worktree the answer is about

 @returns the lines that still stand
 */
async function changesWithoutStaleFolders({
  lines,
  root,
}: {
  readonly lines: readonly string[];
  readonly root: string;
},): Promise<readonly string[]> {
  /**
   Folders the answer lists.
   */
  const folders = lines
    .map(untrackedFolderIn,)
    .filter(function isFolder(folder: string,): boolean {
      return folder !== '';
    },);
  if (folders.length === 0)
    return lines;
  /**
   What Git answered about the new files below those folders.
   */
  const live = await gitQueryOf({
    args: [
      '--no-literal-pathspecs',
      'ls-files',
      '--others',
      '--exclude-standard',
      '-z',
      '--',
      ...folders.map(function literally(folder: string,): string {
        return `:(top,literal)${folder}`;
      },),
    ],
    longestMs: GIT_STATUS_TIMEOUT_MS,
    root,
  },);
  if (live.status !== 0)
    return lines;
  /**
   New files that are there, by their paths from the top.
   */
  const files = live.stdout
    .split('\0',);
  return lines.filter(function stillStands(line: string,): boolean {
    /**
     Folder this line lists, empty when it lists none.
     */
    const folder = untrackedFolderIn(line,);
    return (folder === '') || files.some(function isBelow(path: string,): boolean {
      return path.startsWith(`${folder}/`,);
    },);
  },);
}

/**
 Reads the worktree's or a named revision's commit and the anonymous remote URL
 the machine fetches it from.

 Without a named commit it refuses a worktree with uncommitted changes; in both
 cases it refuses a commit the remote does not hold and a remote that did not
 answer or cannot be fetched anonymously.

 @param commit - revision the machine checks out, or omitted for the worktree's HEAD

 @param root - worktree to read

 @returns the commit hash and anonymous remote URL

 @throws Error when the worktree has uncommitted changes without a named commit, names no full commit, names no remote, the remote does not answer, the commit is not pushed, or the URL cannot be fetched anonymously

 @example
 ```ts
 const source = await commitSourceOf({ root: '/work' });
 ```
 */
export async function commitSourceOf({
  commit: revision,
  root,
}: {
  readonly commit?: string;
  readonly root: string;
},): Promise<CommitSource> {
  if (revision === undefined) {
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
    /**
     Changes that stand after the folders only Git's stale cache still lists are left out.
     */
    const changes = await changesWithoutStaleFolders({
      lines: status.stdout
        .split('\n',)
        .filter(function notEmpty(line: string,): boolean {
          return line !== '';
        },),
      root,
    },);
    if (changes.length > 0)
      throw new Error(
        `the worktree at '${root}' has changes that are not committed, and only a pushed commit is checked out on the machine: commit and push the changes, or clean the worktree, then run this again`,
      );
  }
  /**
   Answer of the commit query.
   */
  const head = await gitQueryOf({
    args: (revision === undefined)
      ? [
        'rev-parse',
        '--verify',
        'HEAD^{commit}',
      ]
      : [
        'rev-parse',
        '--verify',
        '--end-of-options',
        `${revision}^{commit}`,
      ],
    root,
  },);
  /**
   Full hash Git printed.
   */
  const commit = head.stdout
    .trim();
  if ((head.status !== 0) || (!isFullCommitHashOf(commit,))) {
    if (revision === undefined)
      throw new Error(`the worktree at '${root}' names no full commit at HEAD, so no machine is made`,);
    throw new Error(`the revision '${revision}' names no full commit in the worktree at '${root}', so no machine is made: ${gitFailureWordsOf(head,)}`,);
  }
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
   Whether the remote holds the commit, or the sentinel saying it did not answer the fetch.
   */
  const published = await isPublishedAtRemoteOf({
    commit,
    remoteUrl: anonymous.url,
    root,
    shas,
  },);
  if (published === REMOTE_UNANSWERED)
    throw new Error(`the remote '${remote}' did not answer, so no machine is made: check the remote and run this again`,);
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
