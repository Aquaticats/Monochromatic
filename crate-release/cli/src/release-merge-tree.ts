/**
 The side of a release's merge that runs in the checkout: the merge of the two commits in the object store, and the
 files it changes on the branch merged into, as the entries of a tree request.

 @module
 */

import { gitProgram } from './constants.ts';
import { CrateReleaseError } from './error.ts';
import type { RepositoryAccess } from './release-refs.ts';

/**
 Modes Git gives a plain file and an executable one, which are all a version bump writes.
 */
const fileModes: ReadonlySet<string> = new Set([
  '100644',
  '100755',
]);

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
 One change of `git diff-tree`.
 */
type Change = {
  /**
   `:oldmode newmode oldname newname status`.
   */
  readonly meta: string;
  readonly path: string;
};

/**
 Run Git in the checkout and hand back what it printed.

 @param access - repository, directory and runner

 @param args - arguments after `git`

 @returns the standard output

 @throws CrateReleaseError naming the call and what Git said when it fails

 @example
 ```ts
 await gitOutput({ access, args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function gitOutput({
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

 @example
 ```ts
 await mergeTrees({ access, ours, theirs });
 ```
 */
export async function mergeTrees({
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
 Make the tree request's entry for one change.

 @param access - repository, directory and runner

 @param change - the change

 @returns the entry, with the file's whole text when the merge writes it

 @throws CrateReleaseError for a change that is no plain file
 */
async function entryOfChange({
  access,
  change,
}: {
  readonly access: RepositoryAccess;
  readonly change: Change;
}): Promise<TreeEntry> {
  /**
   What changed, and where.
   */
  const {
    meta,
    path,
  } = change;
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
  if (!fileModes.has(mode))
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
}

/**
 Read the files a merge changes on the branch merged into, as the entries of a tree request.

 @param access - repository, directory and runner

 @param from - commit merged into

 @param to - merged tree

 @returns one entry per changed file, with its whole text

 @throws CrateReleaseError for a change that is no plain file

 @example
 ```ts
 await changedEntries({ access, from: head, to: tree });
 ```
 */
export async function changedEntries({
  access,
  from,
  to,
}: {
  readonly access: RepositoryAccess;
  readonly from: string;
  readonly to: string;
}): Promise<readonly TreeEntry[]> {
  /**
   What `git diff-tree -z` printed.
   */
  const listing = await gitOutput({
    access,
    args: [
      'diff-tree',
      '-r',
      '-z',
      '--no-renames',
      from,
      to,
    ],
  });
  /**
   Its NUL-separated fields: each change's description, then its path.
   */
  const fields = listing
    .split('\0')
    .filter(function isWritten(field) {
      return field !== '';
    });
  /**
   The changes, one for each pair of fields.
   */
  const changes: readonly Change[] = fields.flatMap(function changeAt(
    meta,
    index,
  ) {
    return (index % 2) === 0
      ? [{
        meta,
        path: fields[index + 1] ?? '',
      }]
      : [];
  });
  return await Promise.all(changes.map(async function entryOf(change) {
    return await entryOfChange({
      access,
      change,
    });
  }));
}
