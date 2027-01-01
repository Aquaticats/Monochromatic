/**
 The merge of a release's version bump into a branch, made on GitHub through its git data API from a merge computed in
 the checkout.

 GitHub has a call that merges a branch, and it refuses the token of a workflow job when the merged branch starts at a
 commit whose workflow files differ much from the default branch's, so a published version would stay unmerged.
 Making the tree, the commit and the update of the branch one by one is not refused, and GitHub signs that commit too
 (`doc/troubleshooting/github-refuses-a-job-token-a-branch-at-an-older-commit-with-other-workflow-files.md`).

 @module
 */

import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  gotNoAnswer,
} from './ask-github-within-its-rate-limit.ts';
import {
  ghProgram,
  notFastForwardAnswer,
  originRemote,
  releaseMergeAttempts,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import {
  changedEntries,
  gitOutput,
  mergeTrees,
} from './release-merge-tree.ts';
import {
  holdsCommit,
  readBranchCommit,
  type RepositoryAccess,
} from './release-refs.ts';

/**
 File of the scratch directory that the request for the merged tree is written to.
 */
export const treeRequestFileName = 'crate-release-merge-tree.json';

/**
 File of the scratch directory that the request for the merge commit is written to.
 */
export const commitRequestFileName = 'crate-release-merge-commit.json';

/**
 Send one request of GitHub's git data API.

 @param access - repository, directory and runner

 @param endpoint - what is made: `trees` or `commits`

 @param body - request body

 @param path - file the body is written to, because a lockfile is too long for an argument

 @returns GitHub's answer, with the object name of what it made

 @throws CrateReleaseError with what GitHub said when it made nothing
 */
async function makeGitObject({
  access,
  endpoint,
  body,
  path,
}: {
  readonly access: RepositoryAccess;
  readonly endpoint: 'trees' | 'commits';
  readonly body: unknown;
  readonly path: string;
}): Promise<{
  readonly sha: string;
  readonly answer: Readonly<Record<string, unknown>>;
}> {
  await writeFile(
    path,
    JSON.stringify(body),
  );
  /**
   How the call ended.
   */
  const result = await access.run({
    program: ghProgram,
    args: [
      'api',
      `repos/${access.repo}/git/${endpoint}`,
      `--input=${path}`,
    ],
    cwd: access.root,
  });
  /**
   The answer's body.
   */
  const parsed = parseJson(result.stdout);
  if ((result.status === 0)
    && parsed.found
    && isRecord(parsed.value)) {
    /**
     The object name of what was made.
     */
    const { sha } = parsed.value;
    if ((typeof sha) === 'string')
      return {
        sha: sha as string,
        answer: parsed.value,
      };
  }
  throw new CrateReleaseError(gotNoAnswer(result)
    ? `GitHub gave no answer to the request that makes a ${endpoint === 'trees' ? 'tree' : 'commit'} in ${access.repo} (${result.stderr
      .trim()}), so whether one was made is unknown.`
    : `GitHub made no ${endpoint === 'trees' ? 'tree' : 'commit'} in ${access.repo}: ${result.stderr
      .trim()}`);
}

/**
 Move a branch forward to a commit.

 @param access - repository, directory and runner

 @param branch - branch to move

 @param commit - commit it moves to

 @returns true when it moved, false when the branch had moved on so that the commit does not descend from it

 @throws CrateReleaseError when GitHub refuses the update for another reason
 */
async function moveForward({
  access,
  branch,
  commit,
}: {
  readonly access: RepositoryAccess;
  readonly branch: string;
  readonly commit: string;
}): Promise<boolean> {
  /**
   How the update ended.
   */
  const result = await access.run({
    program: ghProgram,
    args: [
      'api',
      `repos/${access.repo}/git/refs/heads/${branch}`,
      '--method=PATCH',
      `--raw-field=sha=${commit}`,
      '--field=force=false',
    ],
    cwd: access.root,
  });
  if (result.status === 0)
    return true;
  if (`${result.stdout}${result.stderr}`.includes(notFastForwardAnswer))
    return false;
  if (gotNoAnswer(result))
    throw new CrateReleaseError(`GitHub gave no answer to the request that moves ${branch} of ${access.repo} to ${commit} (${result.stderr
      .trim()}), so whether the branch moved is unknown: check with: gh api repos/${access.repo}/git/ref/heads/${branch}`);
  throw new CrateReleaseError(`GitHub did not move ${branch} of ${access.repo} to ${commit}: ${result.stderr
    .trim()}`);
}

/**
 Whether GitHub's answer for a commit says it verified a signature on it.

 @param answer - the answer of the commit call

 @returns true for a verified commit
 */
function isSigned(answer: Readonly<Record<string, unknown>>): boolean {
  /**
   What GitHub says about the signature.
   */
  const { verification } = answer;
  return isRecord(verification) && (verification.verified === true);
}

/**
 What one merge is told.
 */
type BranchMerge = {
  readonly access: RepositoryAccess;
  readonly base: string;
  readonly head: string;
  readonly message: string;
  readonly scratchDirectory: string;
  /**
   Looks at the merged tree before anything is made of it, and throws when it must not be merged.
   */
  readonly checkMergedTree: (tree: string) => Promise<void>;
  readonly print: (line: string) => void;
};

/**
 Make the merge commit of the branch's head and the merged commit on GitHub.

 @param merge - what the merge is told

 @param baseHead - where the branch is now

 @returns the commit, or a miss when the two conflict or GitHub did not sign it, both of which are printed

 @throws CrateReleaseError when a Git call or a GitHub call fails
 */
async function makeMergeCommit({
  merge,
  baseHead,
}: {
  readonly merge: BranchMerge;
  readonly baseHead: string;
}): Promise<Lookup<string>> {
  /**
   What this merge is told.
   */
  const {
    access,
    base,
    head,
    message,
    scratchDirectory,
    print,
  } = merge;
  await gitOutput({
    access,
    args: [
      'fetch',
      '--no-tags',
      '--depth=1',
      originRemote,
      baseHead,
    ],
  });
  /**
   The merge of the two, computed here.
   */
  const merged = await mergeTrees({
    access,
    ours: baseHead,
    theirs: head,
  });
  /**
   The files that conflict.
   */
  const { conflicted } = merged;
  if (conflicted.length > 0) {
    print(`${head} conflicts with ${base} at ${baseHead} in ${conflicted.join(', ')}`);
    return missingValue('The two conflict.');
  }
  await merge.checkMergedTree(merged.tree);
  /**
   The tree of the branch's head.
   */
  const baseTree = await gitOutput({
    access,
    args: [
      'rev-parse',
      `${baseHead}^{tree}`,
    ],
  });
  /**
   The tree GitHub makes from the branch's tree and the changed files.
   */
  const tree = await makeGitObject({
    access,
    endpoint: 'trees',
    body: {
      base_tree: baseTree.trim(),
      tree: await changedEntries({
        access,
        from: baseHead,
        to: merged.tree,
      }),
    },
    path: join(
      scratchDirectory,
      treeRequestFileName,
    ),
  });
  if (tree.sha !== merged.tree)
    throw new CrateReleaseError(`GitHub's tree ${tree.sha} is not the merged tree ${merged.tree}, so a file did not arrive as it is; nothing is merged.`);
  /**
   The merge commit.
   */
  const commit = await makeGitObject({
    access,
    endpoint: 'commits',
    body: {
      message,
      tree: tree.sha,
      parents: [
        baseHead,
        head,
      ],
    },
    path: join(
      scratchDirectory,
      commitRequestFileName,
    ),
  });
  if (!isSigned(commit.answer)) {
    print(`GitHub did not sign the merge commit ${commit.sha}, and ${base} takes signed commits only`);
    return missingValue('The commit is not signed.');
  }
  return foundValue(commit.sha);
}

/**
 Make the merge on the branch's head of the moment, and again on a newer head while attempts are left.

 The attempts are a bounded chain (the attempt limit), each made after the one before found the branch moved, so the
 recursion is as deep as the attempts.

 @param merge - what the merge is told

 @param attempt - number of this attempt, from one

 @returns true when the branch holds the commit afterwards

 @throws CrateReleaseError when a Git call or a GitHub call fails
 */
async function attemptMerge({
  merge,
  attempt,
}: {
  readonly merge: BranchMerge;
  readonly attempt: number;
}): Promise<boolean> {
  /**
   The parts of the merge this step reads.
   */
  const {
    access,
    base,
    head,
    print,
  } = merge;
  /**
   Where the branch is now.
   */
  const found = await readBranchCommit({
    access,
    branch: base,
  });
  if (!found.found)
    throw new CrateReleaseError(found.reason);
  /**
   The commit this attempt merges into.
   */
  const baseHead = found.value;
  if (await holdsCommit({
    access,
    commit: head,
    head: baseHead,
  })) {
    print(`${base} holds ${head} already, so there was nothing to merge`);
    return true;
  }
  /**
   The merge commit of this attempt.
   */
  const made = await makeMergeCommit({
    merge,
    baseHead,
  });
  if (!made.found)
    return false;
  if (await moveForward({
    access,
    branch: base,
    commit: made.value,
  })) {
    print(`merged ${head} into ${base} as ${made.value}, signed by GitHub: true`);
    return true;
  }
  print(`${base} moved while the merge was made, attempt ${String(attempt)} of ${String(releaseMergeAttempts)}`);
  if (attempt < releaseMergeAttempts)
    return await attemptMerge({
      merge,
      attempt: attempt + 1,
    });
  print(`${base} moved during each of ${String(releaseMergeAttempts)} attempts`);
  return false;
}

/**
 Merge a commit into a branch of the repository, with a merge commit GitHub signs.

 The branch moves every few minutes, so a merge made on a head it has left is made again on the new one, a bounded
 number of times.

 @param merge - repository access, the branch merged into, the commit to merge (whose parent the checkout holds), the
 message of the merge commit, the directory the requests are written to, the check of the merged tree, and a printer of
 one line

 @returns true when the branch holds the commit afterwards, false when the merge conflicts, is not signed, or the
 branch moved during every attempt

 @throws CrateReleaseError when a Git call or a GitHub call fails

 @example
 ```ts
 await mergeBranchInto({ access, base: 'main', head, message: 'Merge a release', scratchDirectory, checkMergedTree, print: console.log });
 ```
 */
export async function mergeBranchInto(merge: BranchMerge): Promise<boolean> {
  return await attemptMerge({
    merge,
    attempt: 1,
  });
}
