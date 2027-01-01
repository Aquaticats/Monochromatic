/**
 The two lock files the Oxlint package check reads by their content rather than treating a change to either as a shared
 input of every package.

 A change of `pnpm-lock.yaml` selects the packages whose resolved dependencies changed, and every package that depends
 on one of them. A change of `chromapm.lock.json` selects every package only when one of its rows that runs the lint
 changed: the Node, pnpm and Pants the job installs, and the file-enforcer whose write step prepares the checkout.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  lockImpactOfRange,
} from './ci-push-checks-package-tests-lock-changes.ts';
import {
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
} from './ci-push-checks-package-tests-shared-inputs.ts';
import {
  toolLockChangeMovesRows,
  toolLockChangesOf,
} from './ci-push-checks-tool-lock-rows.ts';
import type { LockImpact, } from './ci-push-checks-per-package-lock-impact.ts';
import {
  WHOLE_TREE_START,
  type ChangedPaths,
} from './ci-push-checks-types.ts';

/**
 The rows of the tool lock that run the Oxlint check: Node runs the check and the linter, pnpm installs the workspace,
 Pants starts the config build and package tasks, and file-enforcer writes the checkout the linter reads.
 */
export const OXLINT_TOOL_LOCK_ROWS: readonly string[] = [
  'node',
  'pnpm',
  'pants',
  'cargo:monochromatic-file-enforcer-cli',
];

export {
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
} from './ci-push-checks-package-tests-shared-inputs.ts';

/**
 Reads one lock file's text at one commit.

 @param commit - the commit to read at

 @param path - the repository-relative path of the lock file

 @param textAt - reads one file at one commit

 @returns the text, empty when the commit holds no such file
 */
async function lockTextAt({
  commit,
  path,
  textAt,
}: {
  readonly commit: string;
  readonly path: string;
  readonly textAt: CommitTextReader;
},): Promise<string> {
  return await textAt({
    commit,
    path,
  },);
}

/**
 What a change of `pnpm-lock.yaml` in one range reaches.

 @param changed - the check's range

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns every package, or the folders whose resolved dependencies changed

 @example
 ```ts
 await oxlintLockImpactOfRange({ changed, headCommit, textAt });
 ```
 */
export async function oxlintLockImpactOfRange({
  changed,
  headCommit,
  textAt,
}: {
  readonly changed: ChangedPaths;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<LockImpact> {
  if ((changed.start === WHOLE_TREE_START) || (!changed.paths
    .has(PNPM_LOCK_PATH,))) {
    return {
      all: false,
      folders: [],
    };
  }
  return await lockImpactOfRange({
    start: changed.start,
    headCommit,
    textAt,
  },);
}

/**
 Whether the tool lock changed a tool row that runs the Oxlint check, or left a lock that cannot be read.

 @param changed - the check's range

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns whether every package is linted for it

 @example
 ```ts
 await oxlintToolLockChanged({ changed, headCommit, textAt });
 ```
 */
export async function oxlintToolLockChangeOfRange({
  changed,
  headCommit,
  textAt,
}: {
  readonly changed: ChangedPaths;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<{
  readonly readable: boolean;
  readonly rows: readonly string[];
}> {
  if ((changed.start === WHOLE_TREE_START) || (!changed.paths
    .has(TOOL_LOCK_PATH,))) {
    return {
      readable: true,
      rows: [],
    };
  }
  /**
   The tool lock at the range's two ends.
   */
  const [before = '', after = '',] = await Promise.all([
    changed.start,
    headCommit,
  ].map(async function textAtCommit(commit: string,): Promise<string> {
    return await lockTextAt({
      commit,
      path: TOOL_LOCK_PATH,
      textAt,
    },);
  },),);
  return toolLockChangesOf({
    before,
    after,
    names: OXLINT_TOOL_LOCK_ROWS,
  },);
}

/**
 Whether the tool lock changed a tool row that runs the Oxlint check, or left a lock that cannot be read.

 @param changed - the check's range

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns whether every package is linted for it

 @example
 ```ts
 await oxlintToolLockChanged({ changed, headCommit, textAt });
 ```
 */
export async function oxlintToolLockChanged({
  changed,
  headCommit,
  textAt,
}: {
  readonly changed: ChangedPaths;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<boolean> {
  return toolLockChangeMovesRows(await oxlintToolLockChangeOfRange({
    changed,
    headCommit,
    textAt,
  },),);
}
