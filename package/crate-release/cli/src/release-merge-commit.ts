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
  ghProgram,
  gitProgram,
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
 Modes Git gives a plain file and an executable one, which are all a version bump writes.
 */
const fileModes: readonly string[] = [
  '100644',
  '100755',
];

/**
 One file of the request for the merged tree, as GitHub's tree call takes it.
 */
export type TreeEntry = {
  readonly path: string;
  readonly mode: string;
  readonly type: 'blob';
  /**
   The file's whole text, for a file the merge writes.
   */
  readonly content?: string;
  /**
   Null, for a file the merge removes.
   */
  readonly sha?: null;
};

/**
 Run Git in the checkout and hand back what it printed.

 @param access - repository, directory and runner

 @param args - arguments after `git`

 @returns the standard output

 @throws CrateReleaseError naming the call and what Git said when it fails
 */
async function gitOutput({
  access,
  args,
}: {
  readonly access: RepositoryAccess;
  readonly args: readonly string[];
}): Promise<string> {
  /**
   How the call ended.
   */
  const result = await access.run({
    program: gitProgram,
    args,
    cwd: access.root,
  });
  if (result.status !== 0)
    throw new CrateReleaseError(`git ${args.join(' ')} failed in ${access.root}: ${result.stderr
      .trim()}`);
  return result.stdout;
}

/**
 Merge two commits in the object store, leaving the working tree alone.

 @param access - repository, directory and runner

 @param ours - commit merged into

 @param theirs - commit merged, whose parent is the merge base

 @returns the merged tree, and the files that conflict

 @throws CrateReleaseError when Git cannot merge them
 */
async function mergeTrees({
  access,
  ours,
  theirs,
}: {
  readonly access: RepositoryAccess;
  readonly ours: string;
  readonly theirs: string;
}): Promise<{
  readonly tree: string;
  readonly conflicted: readonly string[];
}> {
  /**
   How the merge ended: status 1 is a merge with conflicts.
   */
  const result = await access.run({
    program: gitProgram,
    args: [
      'merge-tree',
      '--write-tree',
      '--name-only',
      '--no-messages',
      `--merge-base=${theirs}^`,
      ours,
      theirs,
    ],
    cwd: access.root,
  });
  /**
   The tree, then the conflicted files.
   */
  const [tree, ...conflicted] = result.stdout
    .split('\n')
    .filter(function isWritten(line) {
      return line !== '';
    });
  if (((result.status !== 0) && (result.status !== 1)) || (tree === undefined))
    throw new CrateReleaseError(`git could not merge ${theirs} into ${ours}: ${result.stderr
      .trim()}`);
  return {
    tree,
    conflicted,
  };
}

/**
 Read the files a merge changes on the branch merged into, as the entries of a tree request.

 @param access - repository, directory and runner

 @param from - commit merged into

 @param to - merged tree

 @returns one entry per changed file, with its whole text

 @throws CrateReleaseError for a change that is no plain file
 */
async function changedEntries({
  access,
  from,
  to,
}: {
  readonly access: RepositoryAccess;
  readonly from: string;
  readonly to: string;
}): Promise<readonly TreeEntry[]> {
  /**
   Changes as NUL-separated pairs: `:oldmode newmode oldname newname status`, then the path.
   */
  const fields = (await gitOutput({
    access,
    args: [
      'diff-tree',
      '-r',
      '-z',
      '--no-renames',
      from,
      to,
    ],
  })).split('\0')
    .filter(function isWritten(field) {
      return field !== '';
    });
  return await Promise.all(fields.flatMap(function changeAt(
    meta,
    index,
  ) {
    return (index % 2) === 0
      ? [{
        meta,
        path: fields[index + 1] ?? '',
      }]
      : [];
  })
    .map(async function entryOf({
      meta,
      path,
    }): Promise<TreeEntry> {
      /**
       The parts of the change.
       */
      const [oldMode = '', mode = '', , name = '', status = ''] = meta.split(' ');
      if (status === 'D')
        return {
          path,
          mode: oldMode.slice(1),
          type: 'blob',
          sha: null,
        };
      if (!fileModes.includes(mode))
        throw new CrateReleaseError(`The merge changes ${path} to mode ${mode}, which is no plain file; a version bump writes none.`);
      return {
        path,
        mode,
        type: 'blob',
        content: await gitOutput({
          access,
          args: [
            'cat-file',
            'blob',
            name,
          ],
        }),
      };
    }));
}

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
  if ((result.status === 0) && parsed.found && isRecord(parsed.value) && ((typeof parsed.value.sha) === 'string'))
    return {
      sha: parsed.value.sha as string,
      answer: parsed.value,
    };
  throw new CrateReleaseError(`GitHub made no ${endpoint === 'trees' ? 'tree' : 'commit'} in ${access.repo}: ${result.stderr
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
 Merge a commit into a branch of the repository, with a merge commit GitHub signs.

 The branch moves every few minutes, so a merge made on a head it has left is made again on the new one, a bounded
 number of times.

 @param access - repository, directory and runner

 @param base - branch merged into

 @param head - commit to merge, whose parent the checkout holds

 @param message - message of the merge commit

 @param scratchDirectory - directory the requests are written to

 @param print - prints one line

 @returns true when the branch holds the commit afterwards, false when the merge conflicts, is not signed, or the
 branch moved during every attempt

 @throws CrateReleaseError when a Git call or a GitHub call fails

 @example
 ```ts
 await mergeBranchInto({ access, base: 'main', head, message: 'Merge a release', scratchDirectory: '/tmp', print: console.log });
 ```
 */
export async function mergeBranchInto({
  access,
  base,
  head,
  message,
  scratchDirectory,
  print,
}: {
  readonly access: RepositoryAccess;
  readonly base: string;
  readonly head: string;
  readonly message: string;
  readonly scratchDirectory: string;
  readonly print: (line: string) => void;
}): Promise<boolean> {
  for (let attempt = 1; attempt <= releaseMergeAttempts; attempt += 1) {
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
    if (merged.conflicted
      .length
      > 0) {
      print(`${head} conflicts with ${base} at ${baseHead} in ${merged.conflicted
        .join(', ')}`);
      return false;
    }
    /**
     The tree GitHub makes from the branch's tree and the changed files.
     */
    const tree = await makeGitObject({
      access,
      endpoint: 'trees',
      body: {
        base_tree: (await gitOutput({
          access,
          args: [
            'rev-parse',
            `${baseHead}^{tree}`,
          ],
        })).trim(),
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
      return false;
    }
    if (await moveForward({
      access,
      branch: base,
      commit: commit.sha,
    })) {
      print(`merged ${head} into ${base} as ${commit.sha}, signed by GitHub: true`);
      return true;
    }
    print(`${base} moved while the merge was made, attempt ${String(attempt)} of ${String(releaseMergeAttempts)}`);
  }
  print(`${base} moved during each of ${String(releaseMergeAttempts)} attempts`);
  return false;
}
