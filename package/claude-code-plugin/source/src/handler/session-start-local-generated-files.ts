/**
 Brings the copies Git ignores up to date at a session start by running `file-enforcer write --outputs local` once
 for the checkout the session opened in, so `.claude/skills` and `.factory/skills` are the skills of today.

 A folder that is no checkout of a repository holding `file-enforcer.config.jsonc` gets nothing and no message. A
 configuration that cannot be read, a missing `file-enforcer` program and a write that fails never hold a session up
 and never end it: each gives one line for the session to show the person, and a healthy run gives silence.

 The write runs in the checkout holding the session's folder, which for a linked worktree is that worktree and never
 the main checkout above it. `--outputs local` keeps committed outputs out of what this writes.

 @module
 */

import {
  checkoutOf,
} from './checkout-holding-file-enforcer-config.ts';
import {
  FILE_ENFORCER_PROGRAM,
  LOCAL_OUTPUT_WORDS,
  type LocalGeneratedFilesRun,
  type RunFileEnforcer,
  runFileEnforcer,
} from './running-file-enforcer-write-of-local-outputs.ts';
import {
  warningLineOf,
} from './the-line-a-session-sees-when-a-local-write-failed.ts';

/**
 Runs the write for one checkout and turns any unexpected refusal into an answer a session can show.

 @param root - the checkout to write in

 @param run - how the write is started

 @returns what the write answered, never thrown

 @example
 ```ts
 await answerOf({ root: '/repo', run: runFileEnforcer });
 ```
 */
async function answerOf({
  root,
  run,
}: {
  readonly root: string;
  readonly run: RunFileEnforcer;
},): Promise<LocalGeneratedFilesRun> {
  try {
    return await run({
      command: FILE_ENFORCER_PROGRAM,
      words: [...LOCAL_OUTPUT_WORDS,],
      folder: root,
    },);
  }
  catch (error) {
    return {
      ran: false,
      problem: String(error,),
    };
  }
}

/**
 Makes `file-enforcer`'s answer into the one warning line a session shows, or silence for a clean run.

 @param root - the checkout the write ran in

 @param answer - what the write answered

 @returns one line for the person when something failed, or the empty string when the run was clean

 @example
 ```ts
 const line = warningOfAnswer({ root: '/repo', answer: { ran: true, status: 0, stdout: '', stderr: '' } }); // ''
 ```
 */
function warningOfAnswer({
  root,
  answer,
}: {
  readonly root: string;
  readonly answer: LocalGeneratedFilesRun;
},): string {
  return warningLineOf({
    root,
    run: answer,
  },);
}

export {
  errorEventIn,
  type ErrorEventLookup,
} from './the-line-a-session-sees-when-a-local-write-failed.ts';
export {
  checkoutOf,
  FILE_ENFORCER_CONFIG_FILE_NAME,
  type CheckoutLookup,
} from './checkout-holding-file-enforcer-config.ts';
export {
  LOCAL_GENERATED_FILES_TIMEOUT_MS,
  runFileEnforcer,
  type LocalGeneratedFilesRun,
  type RunFileEnforcer,
} from './running-file-enforcer-write-of-local-outputs.ts';
export {
  warningLineOf,
} from './the-line-a-session-sees-when-a-local-write-failed.ts';

/**
 How a session start asks for the local generated files: the folder it opened in, and nothing else.
 */
export type LocalGeneratedFilesReader = (input: {
  /**
   The folder the session opened in.
   */
  readonly start: string;
},) => Promise<string>;

/**
 Brings the local generated files of the checkout a session opened in up to date, and answers what to tell the
 session.

 Never thrown: a folder that is no checkout answers silence, and a configuration that cannot be read, a missing
 program and a failing write each answer one line.

 @param start - the folder the session opened in

 @param run - how the write is started, which a test replaces with an answer of its own

 @returns one line for the person when something failed, or the empty string when there is nothing to say

 @example
 ```ts
 const warning = await refreshTheLocalGeneratedFiles({ start: '/repo/package' });
 ```
 */
export async function refreshTheLocalGeneratedFiles({
  start,
  run = runFileEnforcer,
}: {
  readonly start: string;
  readonly run?: RunFileEnforcer;
},): Promise<string> {
  /**
   Where the walk found the checkout, or that it found none or could not look.
   */
  const checkout = await checkoutOf({ start, },);
  if (checkout.kind === 'none')
    return '';
  if (checkout.kind === 'unreadable') {
    return [
      `Local generated files in ${start} could not be checked: ${checkout.problem}.`,
      ' The folder may be no checkout of a repository with file-enforcer.config.jsonc.',
      ' Run `file-enforcer write --outputs local` there to see its state.',
    ]
      .join('',);
  }
  /**
   What the write answered.
   */
  const answer = await answerOf({
    root: checkout.root,
    run,
  },);
  return warningOfAnswer({
    root: checkout.root,
    answer,
  },);
}
