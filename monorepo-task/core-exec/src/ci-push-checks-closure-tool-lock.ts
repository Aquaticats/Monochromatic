/**
 What a change of the tool lock reaches for the closure rule check, which reads the lock by its content.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  TOOL_LOCK_PATH,
  toolLockChangesOf,
  toolRowsOf,
} from './ci-push-checks-package-tests-shared-inputs.ts';
import { CLOSURE_RUST_TOOL_LOCK_ROWS, } from './ci-push-checks-closure-rust-inputs.data.ts';
import type { ToolLockChange, } from './ci-push-checks-tool-lock-rows.ts';
import {
  NOTHING_FOUND,
  present,
  WHOLE_TREE_START,
  type Absence,
  type ChangedPaths,
} from './ci-push-checks-types.ts';

//region Reading the rows of the tool lock

/**
 The rows of the tool lock the closure rule job reads, as one text.

 @param text - the tool lock's text

 @returns those rows as JSON text, or an empty string for a text that is no tool lock

 @example
 ```ts
 closureToolLockRowsOf('{"tools":{"rust":{"version":"nightly-2026-12-25"}}}');
 ```
 */
export function closureToolLockRowsOf(text: string,): string {
  return toolRowsOf({
    text,
    names: CLOSURE_RUST_TOOL_LOCK_ROWS,
  },);
}

/**
 Whether the change of the tool lock between two commits moved a row the closure rule job reads, or left a lock the
 rows cannot be read from.

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns whether every Rust package is selected for it

 @example
 ```ts
 await closureToolLockChangedOfRange({ start, headCommit, textAt });
 ```
 */
export async function closureToolLockChangedOfRange({
  start,
  headCommit,
  textAt,
}: {
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<boolean> {
  /**
   The rows the closure job reads, at the start of the range and at the commit under test.
   */
  const [before = '', after = '',] = (await Promise.all([
    textAt({
      commit: start,
      path: TOOL_LOCK_PATH,
    },),
    textAt({
      commit: headCommit,
      path: TOOL_LOCK_PATH,
    },),
  ],)).map(function rowsOfLock(text: string,): string {
    return closureToolLockRowsOf(text,);
  },);
  return (before === '') || (before !== after);
}

/**
 What the change of the tool lock between two commits did to the rows the closure rule job reads: whether both locks
 could be read, and which of those rows differ.

 @param start - the commit the range starts at

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns whether the locks could be read, and each changed row's key

 @example
 ```ts
 await closureToolLockChangeOf({ start, headCommit, textAt });
 ```
 */
async function closureToolLockChangeOf({
  start,
  headCommit,
  textAt,
}: {
  readonly start: string;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<ToolLockChange> {
  /**
   The tool lock at each end of the range.
   */
  const [before = '', after = '',] = await Promise.all([
    start,
    headCommit,
  ].map(async function textOfLock(commit: string,): Promise<string> {
    return await textAt({
      commit,
      path: TOOL_LOCK_PATH,
    },);
  },),);
  return toolLockChangesOf({
    before,
    after,
    names: CLOSURE_RUST_TOOL_LOCK_ROWS,
  },);
}

/**
 Whether a range's change of the paths includes the tool lock's rows changing, for the closure rule check.

 @param changed - the check's range

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns whether every Rust package is selected for it

 @example
 ```ts
 await closureToolLockChangeOfRange({ changed, headCommit, textAt });
 ```
 */
export async function closureToolLockChangeOfRange({
  changed,
  headCommit,
  textAt,
}: {
  readonly changed: ChangedPaths;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<boolean> {
  if ((changed.start === WHOLE_TREE_START) || (!changed.paths
    .has(TOOL_LOCK_PATH,))) return false;
  return await closureToolLockChangedOfRange({
    start: changed.start,
    headCommit,
    textAt,
  },);
}

/**
 What a range's change of the tool lock did to the rows the closure rule job reads, or nothing when the range changed no
 tool lock.

 @param changed - the check's range

 @param headCommit - the commit under test

 @param textAt - reads one file at one commit

 @returns what the lock change did, or nothing when it did not include the lock

 @example
 ```ts
 await closureToolLockRowsChangeOfRange({ changed, headCommit, textAt });
 ```
 */
export async function closureToolLockRowsChangeOfRange({
  changed,
  headCommit,
  textAt,
}: {
  readonly changed: ChangedPaths;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
},): Promise<Absence<ToolLockChange>> {
  if ((changed.start === WHOLE_TREE_START) || (!changed.paths
    .has(TOOL_LOCK_PATH,))) return NOTHING_FOUND;
  return present(await closureToolLockChangeOf({
    start: changed.start,
    headCommit,
    textAt,
  },),);
}

//endregion Reading the rows of the tool lock
