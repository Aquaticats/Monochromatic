/**
 Brings the copies Git ignores up to date at a Pi session start by running `file-enforcer write --outputs local` once
 for the checkout the session opened in, so `.claude/skills` and `.factory/skills` are the skills of today.

 The checkout comes from the folder the session opened in, not from the checkout this plugin was loaded from: a
 session opened in another repository gets nothing, and a session confined to a linked worktree writes only in that
 worktree. A configuration that cannot be read, a missing `file-enforcer` program and a write that fails never hold the
 start up and never end the session; each gives one line for the session to show the person, and a healthy run gives
 silence.

 `--outputs local` keeps committed outputs out of what this writes.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  checkoutOf,
} from './the-checkout-holding-file-enforcer-config.ts';
import {
  FILE_ENFORCER_PROGRAM,
  LOCAL_OUTPUT_WORDS,
  type LocalGeneratedFilesRun,
  type RunFileEnforcer,
  runFileEnforcer,
} from './running-file-enforcer-write-of-local-outputs.ts';
import {
  warningLineOf,
} from './the-line-a-pi-session-sees-when-a-local-write-failed.ts';
import {
  isTheErrorPiThrowsForAStaleContext,
} from './the-error-pi-throws-for-a-stale-context.ts';

//region Types

/**
 Sentinel a context lookup answers when Pi has torn the session down and no live context remains.
 */
export const NO_LIVE_SESSION_CONTEXT: unique symbol = Symbol('no live Pi session context',);

/**
 The part of a session context this module reads: the folder the session opened in and where a line is shown.
 */
export type LocalGeneratedFilesSessionContext = {
  /**
   The folder the session opened in.
   */
  readonly cwd?: string;

  /**
   The session's UI, which a session asked for no UI does not have.
   */
  readonly ui?: {
    /**
     Shows one line to the person.
     */
    readonly notify?: (
      message: string,
      kind: 'info' | 'warning',
    ) => void;
  };
};

//endregion Types

/**
 Runs the write for one checkout and turns an unexpected refusal from the runner into an answer a session can show.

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
      problem: caughtValueText(error,),
    };
  }
}

/**
 Shows one warning line through the live session context, dropping it when Pi already tore the session down.

 @param currentContext - context lookup Pi's latest event supplied

 @param message - the one warning line to show

 @example
 ```ts
 warnLiveSession({ currentContext, message: 'Local generated files could not be refreshed.', },);
 ```
 */
function warnLiveSession({
  currentContext,
  message,
}: {
  readonly currentContext: () => LocalGeneratedFilesSessionContext | typeof NO_LIVE_SESSION_CONTEXT;
  readonly message: string;
},): void {
  /**
   The live context that shows the warning, or the sentinel when the session is gone.
   */
  const now = currentContext();
  if (now === NO_LIVE_SESSION_CONTEXT)
    return;
  try {
    now.ui
      ?.notify?.(
      message,
      'warning',
      );
  }
  catch (error) {
    // Pi invalidated this runtime before its shutdown reached the pending write; no session is left to show it to.
    if (!isTheErrorPiThrowsForAStaleContext({ error, },)) {
      throw error;
    }
  }
}

/**
 Brings the local generated files of the checkout the session opened in up to date, and shows the one warning line
 when the program, the config or the write failed.

 Never thrown and never awaited by the session start: the write runs after the session exists, and its answer arrives
 when it arrives. A start with nothing to say shows nothing. An answer that arrives after Pi tore the session down is
 dropped, and one that arrives after a session replacement uses the fresh context Pi handed over.

 @param context - the session's context at the start, which names the folder the session opened in and shows the line

 @param currentContext - the context Pi last handed over, which a session torn down while the write ran no longer has

 @param run - how the write is started, which a test replaces

 @example
 ```ts
 await refreshLocalGeneratedFilesAndTell({ context });
 ```
 */
export async function refreshLocalGeneratedFilesAndTell({
  context,
  currentContext = function theContextAtHand(): LocalGeneratedFilesSessionContext {
    return context;
  },
  run = runFileEnforcer,
}: {
  readonly context: LocalGeneratedFilesSessionContext;
  readonly currentContext?: () => LocalGeneratedFilesSessionContext | typeof NO_LIVE_SESSION_CONTEXT;
  readonly run?: RunFileEnforcer;
},): Promise<void> {
  /**
   The live session context when the write starts, which a session torn down before it started no longer has.
   */
  const opening = currentContext();
  if (opening === NO_LIVE_SESSION_CONTEXT)
    return;
  /**
   The folder the session opened in, which a session context Pi gave no folder for skips.
   */
  const start = opening.cwd;
  if (start === undefined)
    return;
  try {
    /**
     The one line a failed write gives, or nothing.
     */
    const warning = await refreshTheLocalGeneratedFiles({
      start,
      run,
    },);
    if (warning === '')
      return;
    warnLiveSession({
      currentContext,
      message: warning,
    },);
  }
  catch (error) {
    // The helpers catch their own failures; this keeps an unexpected one from becoming an unhandled rejection that ends the
    // session.
    warnLiveSession({
      currentContext,
      message: `Local generated files in ${start} could not be refreshed: ${caughtValueText(error,)}.`
        + ' Run `file-enforcer write --outputs local` in that folder to see its state.',
    },);
  }
}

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
  return warningLineOf({
    root: checkout.root,
    run: await answerOf({
      root: checkout.root,
      run,
    },),
  },);
}

export {
  errorEventIn,
  type ErrorEventLookup,
} from './the-line-a-pi-session-sees-when-a-local-write-failed.ts';
export {
  checkoutOf,
  FILE_ENFORCER_CONFIG_FILE_NAME,
  type CheckoutLookup,
} from './the-checkout-holding-file-enforcer-config.ts';
export {
  LOCAL_GENERATED_FILES_TIMEOUT_MS,
  runFileEnforcer,
  type LocalGeneratedFilesRun,
  type RunFileEnforcer,
} from './running-file-enforcer-write-of-local-outputs.ts';
export {
  warningLineOf,
} from './the-line-a-pi-session-sees-when-a-local-write-failed.ts';
