/**
 What a change of one of the two lock files between two commits reaches for the package tests check, which reads both by
 their content.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  PNPM_LOCK_PATH,
  TOOL_LOCK_PATH,
  toolLockChangesOf,
  TOOLS_THAT_RUN_TESTS,
} from './ci-push-checks-package-tests-shared-inputs.ts';
import {
  lockImpactOf,
  type LockImpact,
} from './ci-push-checks-per-package-lock-impact.ts';

/**
 One file at each end of a range.

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param path - the file

 @param textAt - reads one file at one commit

 @returns the file's text before and after

 @example
 ```ts
 await endsOfRange({ start, headCommit, path: 'pnpm-lock.yaml', textAt });
 ```
 */
async function endsOfRange({
  start,
  headCommit,
  path,
  textAt,
}: {
  readonly start: string;
  readonly headCommit: string;
  readonly path: string;
  readonly textAt: CommitTextReader;
},): Promise<readonly string[]> {
  return await Promise.all([
    textAt({
      commit: start,
      path,
    },),
    textAt({
      commit: headCommit,
      path,
    },),
  ],);
}

/**
 What the change of the workspace's lock between two commits reaches.

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns every package, or the folders whose resolved dependencies changed

 @example
 ```ts
 await lockImpactOfRange({ start, headCommit, textAt });
 ```
 */
export async function lockImpactOfRange({
  start,
  headCommit,
  textAt,
}: {
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<LockImpact> {
  /**
   The lock at each end of the range.
   */
  const [before = '', after = '',] = await endsOfRange({
    start,
    headCommit,
    path: PNPM_LOCK_PATH,
    textAt,
  },);
  return lockImpactOf({
    before,
    after,
  },);
}

/**
 What the change of the tool lock between two commits did to the tools that run the tests: whether both locks could be
 read, and which of those rows differ.

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns whether the locks could be read, and each changed row's key

 @example
 ```ts
 await testToolLockChangesOfRange({ start, headCommit, textAt });
 ```
 */
export async function testToolLockChangesOfRange({
  start,
  headCommit,
  textAt,
}: {
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<{
  readonly readable: boolean;
  readonly rows: readonly string[];
}> {
  /**
   The tool lock at each end of the range.
   */
  const [before = '', after = '',] = await endsOfRange({
    start,
    headCommit,
    path: TOOL_LOCK_PATH,
    textAt,
  },);
  return toolLockChangesOf({
    before,
    after,
    names: TOOLS_THAT_RUN_TESTS,
  },);
}
