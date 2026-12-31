/**
 Builds the synthetic Git state that makes a worktree of `origin/main` see the branch's changed files as its input to the
 quick checks.

 @module
 */

import { join, } from 'node:path';

import { run, } from './land-a-branch-running-a-program.ts';

//region The shapes and signs

/**
 The sign that the branch deleted a path `origin/main` holds.
 */
const DELETED: unique symbol = Symbol('the branch deleted this path',);

/**
 One branch-side tree entry that replaces the same path of `origin/main` in the comparison base.
 */
type Replacement = {
  readonly mode: string;
  readonly object: string;
};

/**
 The two synthetic commits the comparison worktree runs from.
 */
export type ComparisonCommits = {
  readonly baseCommit: string;
  readonly headCommit: string;
};

//endregion The shapes and signs

//region Reading Git

/**
 The field holding the destination mode in a raw diff header.
 */
const RAW_DST_MODE_FIELD = 1;

/**
 The field holding the destination object in a raw diff header.
 */
const RAW_DST_OBJECT_FIELD = 3;

/**
 The count of NUL-separated fields in one raw diff record: header and path.
 */
const RAW_RECORD_FIELDS = 2;

/**
 Runs one Git command that must succeed and answers its standard output unchanged.

 @param args - the arguments after `git`

 @param cwd - the folder Git runs in

 @param environment - the environment Git gets

 @returns Git's standard output

 @throws Error naming Git's arguments and output when the command fails

 @example
 ```ts
 await gitOutput({ args: ['rev-parse', 'HEAD'], cwd: '/r', environment: process.env });
 ```
 */
export async function gitOutput({
  args,
  cwd,
  environment,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<string> {
  /**
   What Git answered.
   */
  const answer = await run({
    program: 'git',
    args,
    cwd,
    environment,
  },);
  if (answer.exitStatus !== 0) {
    throw new Error(`git ${args.join(' ',)} failed: ${`${answer.stdout}${answer.stderr}`.trim()}`,);
  }
  return answer.stdout;
}

/**
 Reads which paths the branch changed against `origin/main` and what the branch holds at each.

 @param mainCommit - the commit of `origin/main`

 @param branchHead - the commit of the branch head

 @param cwd - the branch worktree

 @param environment - the environment Git gets

 @returns each changed path with its branch entry, or {@link DELETED} where the branch deleted it
 */
async function branchChangesOf({
  mainCommit,
  branchHead,
  cwd,
  environment,
}: {
  readonly mainCommit: string;
  readonly branchHead: string;
  readonly cwd: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<Map<string, Replacement | typeof DELETED>> {
  /**
   Git's raw diff listing of the two commits.
   */
  const raw = await gitOutput({
    args: [
      '-c',
      'core.abbrev=40',
      'diff',
      '--raw',
      '--no-renames',
      '-z',
      mainCommit,
      branchHead,
    ],
    cwd,
    environment,
  },);
  /**
   The listing's NUL-separated header and path pairs.
   */
  const fields = raw.split('\0',);
  /**
   The branch's entry at each changed path, or {@link DELETED} where the branch deleted it.
   */
  const changes = new Map<string, Replacement | typeof DELETED>();
  for (let at = 0; at < fields.length; at += RAW_RECORD_FIELDS) {
    /**
     The raw diff header of this path.
     */
    const header = fields[at] ?? '';
    /**
     The path this record is about.
     */
    const path = fields[at + 1] ?? '';
    if ((!header.startsWith(':',)) || (path === '')) continue;
    /**
     The header's mode, object and status fields.
     */
    const parts = header.slice(1,)
      .split(' ',);
    /**
     The mode the branch head holds, or zero mode for a deletion.
     */
    const mode = parts[RAW_DST_MODE_FIELD] ?? '';
    /**
     The branch head's object identifier.
     */
    const object = parts[RAW_DST_OBJECT_FIELD] ?? '';
    changes.set(
      path,
      mode === '000000'
        ? DELETED
        : {
          mode,
          object,
        },
    );
  }
  return changes;
}

/**
 Builds the index input that is `origin/main` with each branch-changed path holding what the branch holds.

 @param mainCommit - the commit of `origin/main`

 @param changes - the branch's changed paths and their branch entries

 @param cwd - the comparison worktree

 @param environment - the environment Git gets

 @returns Git's index-info records, NUL-terminated
 */
async function comparisonIndexInputOf({
  mainCommit,
  changes,
  cwd,
  environment,
}: {
  readonly mainCommit: string;
  readonly changes: ReadonlyMap<string, Replacement | typeof DELETED>;
  readonly cwd: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<string> {
  /**
   Every tracked entry of `origin/main`.
   */
  const listing = await gitOutput({
    args: [
      '-c',
      'core.abbrev=40',
      'ls-tree',
      '-r',
      '-z',
      mainCommit,
    ],
    cwd,
    environment,
  },);
  /**
   The records the synthetic tree's index takes.
   */
  const records: string[] = [];
  /**
   The changed paths already met in the main listing.
   */
  const met = new Set<string>();
  for (const record of listing.split('\0',)) {
    if (record === '') continue;
    /**
     Where the entry's path starts after the tab.
     */
    const tab = record.indexOf('\t',);
    if (tab === (-1)) continue;
    /**
     The repository-relative path of this entry.
     */
    const path = record.slice(tab + 1,);
    /**
     The entry's mode and object identifier from the ls-tree record.
     */
    const entry = record.slice(
      0,
      tab,
    )
      .split(' ',);
    /**
     The mode the entry has in `origin/main`.
     */
    const mode = entry[0] ?? '';
    /**
     The object identifier the entry has in `origin/main`.
     */
    const object = entry[2] ?? '';
    if (!changes.has(path,)) {
      records.push(`${mode} ${object} 0\t${path}`,);
      continue;
    }
    met.add(path,);
    /**
     What the branch holds at this path, or {@link DELETED} when the branch deleted it.
     */
    const replacement = changes.get(path,);
    if ((replacement !== undefined) && (replacement !== DELETED)) {
      records.push(`${replacement.mode} ${replacement.object} 0\t${path}`,);
    }
  }
  for (const [path, replacement,] of changes) {
    if ((met.has(path,)) || (replacement === DELETED)) continue;
    records.push(`${replacement.mode} ${replacement.object} 0\t${path}`,);
  }
  return records
    .map(function terminated(record: string,): string {
      return `${record}\0`;
    },)
    .join('',);
}

//endregion Reading Git

//region Building the synthetic commits

/**
 Builds the synthetic base and head commits so the comparison worktree's diff names the branch's changed paths while
 its files stay `origin/main`'s.

 @param mainCommit - the commit of `origin/main`

 @param branchHead - the commit of the branch head

 @param branchWorktree - the branch worktree

 @param comparisonWorktree - the worktree checked out at `origin/main`

 @param temporaryParent - the disposable folder holding the synthetic index

 @param environment - the environment Git gets

 @returns the synthetic base and head commits

 @throws Error when Git cannot build the synthetic index

 @example
 ```ts
 await comparisonCommitsOf({ mainCommit, branchHead, branchWorktree, comparisonWorktree, temporaryParent, environment });
 ```
 */
export async function comparisonCommitsOf({
  mainCommit,
  branchHead,
  branchWorktree,
  comparisonWorktree,
  temporaryParent,
  environment,
}: {
  readonly mainCommit: string;
  readonly branchHead: string;
  readonly branchWorktree: string;
  readonly comparisonWorktree: string;
  readonly temporaryParent: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<ComparisonCommits> {
  /**
   The branch's changed paths and their branch entries.
   */
  const changes = await branchChangesOf({
    mainCommit,
    branchHead,
    cwd: branchWorktree,
    environment,
  },);
  /**
   The index input that becomes the synthetic base tree.
   */
  const indexInput = await comparisonIndexInputOf({
    mainCommit,
    changes,
    cwd: comparisonWorktree,
    environment,
  },);
  /**
   The environment that puts the synthetic index in the disposable folder.
   */
  const indexEnvironment = {
    ...environment,
    GIT_INDEX_FILE: join(
      temporaryParent,
      'index',
    ),
  };
  /**
   What building the synthetic index answered.
   */
  const updateIndex = await run({
    program: 'git',
    args: [
      'update-index',
      '-z',
      '--index-info',
    ],
    cwd: comparisonWorktree,
    environment: indexEnvironment,
    input: indexInput,
  },);
  if (updateIndex.exitStatus !== 0) {
    throw new Error(`building the comparison index failed: ${`${updateIndex.stdout}${updateIndex.stderr}`.trim()}`,);
  }
  /**
   The synthetic base tree: `origin/main` with the branch's changed paths holding the branch's files.
   */
  const baseTree = (await gitOutput({
    args: [
      'write-tree',
    ],
    cwd: comparisonWorktree,
    environment: indexEnvironment,
  },)).trim();
  /**
   The synthetic base commit whose diff against `origin/main` names the branch's changed paths.
   */
  const baseCommit = (await gitOutput({
    args: [
      'commit-tree',
      baseTree,
      '-m',
      'synthetic base for the quick checks on origin/main',
    ],
    cwd: comparisonWorktree,
    environment,
  },)).trim();
  /**
   The tree of `origin/main`.
   */
  const mainTree = (await gitOutput({
    args: [
      'rev-parse',
      `${mainCommit}^{tree}`,
    ],
    cwd: comparisonWorktree,
    environment,
  },)).trim();
  /**
   The synthetic head commit that holds `origin/main`'s tree with the synthetic base as parent.
   */
  const headCommit = (await gitOutput({
    args: [
      'commit-tree',
      mainTree,
      '-p',
      baseCommit,
      '-m',
      'synthetic head for the quick checks on origin/main',
    ],
    cwd: comparisonWorktree,
    environment,
  },)).trim();
  await gitOutput({
    args: [
      'checkout',
      '--detach',
      '--quiet',
      headCommit,
    ],
    cwd: comparisonWorktree,
    environment,
  },);
  return {
    baseCommit,
    headCommit,
  };
}

//endregion Building the synthetic commits
