/**
 The three commands one pass of the resume loop starts: the fetch of `origin`, the question to
 `resume-every-round-a-provider-error-ended`, and the launcher of the batch list it named.

 Each is named by the caller, so a test stands a program in for each, and no line of what one of them printed is dropped: the
 session's own script kept only three kinds of line from its launcher, so on 2026-12-02 a launcher the day-old cleaner had removed
 answered `No such file or directory`, that line was dropped, and eleven batches were reported started while nothing started
 (`gh issue view 6893`). A launcher that started nothing gets one line of this module's own beside every line it printed, and the
 launcher's own status is what says whether its batch started.

 @module
 */

import {
  reasonInAFailedLauncher,
  startOneHeldBatch,
} from './a-pass-of-held-batches.ts';
import {
  type ResumeAnswer,
  COMMAND_SECONDS,
  batchNotStartedLineOf,
  resumeCommandSaidNothingLineOf,
  resumeAnswerOf,
  whatAFailedCommandSaid,
} from './a-pass-of-the-resume-loop.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import type { RunCommand, } from './run-command.ts';
import {
  GIT_ENVIRONMENT,
  GIT_TIMEOUT_SECONDS,
} from './git-command.ts';
import { isoSecondsOf, } from './the-clock-a-reading-carries.ts';

//region What a pass is given

/**
 The three commands one pass starts, each named by the caller, and the folders, the numbers and the lines it reads and writes.
 */
export type PassSettings = {
  /**
   `resume-every-round-a-provider-error-ended`, as the built file the caller named.
   */
  readonly resume: string;

  /**
   `how-many-cut-rounds-to-resume-this-pass`, as the built file the caller named.
   */
  readonly pace: string;

  /**
   `start-batches-in-turn-and-say-which-rounds-did-not-start`, as the built file the caller named.
   */
  readonly launcher: string;

  /**
   The caller's own file for the silent rounds.
   */
  readonly silentRoundsFile: string;

  /**
   The folder the runs live in.
   */
  readonly runsFolder: string;

  /**
   The checkout every git call is made in, and the folder the launcher is started in.
   */
  readonly checkoutFolder: string;

  /**
   The count of rounds running at which no cut round starts, as the caller wrote it, or empty text when it named none.
   */
  readonly ceilingRounds: string;

  /**
   How long one pass lets its launcher run, in seconds.
   */
  readonly launcherSeconds: number;

  /**
   The environment every command the pass starts is given.
   */
  readonly environment: Readonly<Record<string, string>>;

  /**
   How a command is run, which a test replaces.
   */
  readonly run: RunCommand;

  /**
   Writes one line of the pass, which is the log the caller watches: every line a command printed and every line this pass makes of
   its own goes there, and no filter stands between either and a reader.
   */
  readonly write: (line: string) => void;
};

//endregion What a pass is given

//region Reading what a command printed

/**
 The lines of one text that hold something, trimmed and in the order it wrote them.

 @param printed - what a command printed on one of its streams

 @returns every line that holds something

 @example
 ```ts
 const lines = linesOf({ printed: 'a\n\n  b  \n' },);
 ```
 */
export function linesOf({ printed, }: { readonly printed: string },): readonly string[] {
  return printed.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function saysSomething(line,) {
      return line !== '';
    },);
}

//endregion Reading what a command printed

//region The fetch of origin

/**
 Fetches `origin` once, which is what a pass reads `origin/main` from when it asks which rounds have merged.

 A fetch that failed is one line and the pass goes on: the resume command reads `origin/main` as the last fetch left it, which is
 what the session's script did by discarding the fetch's own answer.

 @param settings - the commands, the folders and the lines of this pass

 @example
 ```ts
 await fetchOriginOfTheLoop({ settings },);
 ```
 */
export async function fetchOriginOfTheLoop({ settings, }: { readonly settings: PassSettings },): Promise<void> {
  /**
   What git answered.
   */
  const fetched = await settings.run({
    command: 'git',
    words: [
      'fetch',
      'origin',
    ],
    folder: settings.checkoutFolder,
    environment: GIT_ENVIRONMENT,
    timeoutMilliseconds: GIT_TIMEOUT_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  if (fetched.status === 0) {
    return;
  }
  /**
   What it answered, in one line.
   */
  const said = whatAFailedCommandSaid({ answered: fetched, },);
  settings.write(`${isoSecondsOf(new Date(),)} the fetch of origin ended ${said}; this pass reads origin/main as the last fetch left it`,);
}

/**
 Asks the resume command which rounds a provider error ended, prints every line it wrote, and reads the batch list's name out of
 them.

 A pass that names no round prints the command's own line about it, and this pass then starts nothing: silence is never read as a
 batch, and no filter stands between the command's words and the log.

 @param settings - the commands, the folders and the lines of this pass

 @returns what the command said about the rounds and the batch list, absent when it named no batch

 @example
 ```ts
 const { answer } = await askTheResumeCommand({ settings },);
 ```
 */
export async function askTheResumeCommand({ settings, }: { readonly settings: PassSettings },): Promise<{
  readonly answer?: ResumeAnswer;
}> {
  /**
   What the command answered.
   */
  const asked = await settings.run({
    command: process.execPath,
    words: [
      settings.resume,
      `--runs-folder=${settings.runsFolder}`,
      `--checkout-folder=${settings.checkoutFolder}`,
    ],
    environment: settings.environment,
    timeoutMilliseconds: COMMAND_SECONDS * MILLISECONDS_PER_SECOND,
  },);
  for (const line of linesOf({ printed: asked.stdout, },)) {
    settings.write(line,);
  }
  if (asked.status !== 0) {
    /**
     What it answered instead of the rounds.
     */
    const said = whatAFailedCommandSaid({ answered: asked, },);
    settings.write(`${isoSecondsOf(new Date(),)} the rounds a provider error ended could not be read (${said}); this pass starts none of them`,);
    return {};
  }
  /**
   What the command said about the rounds and the batch list.
   */
  const answer = resumeAnswerOf({ printed: asked.stdout, },);
  if (answer.batch === undefined) {
    // A command that answered nothing at all leaves a reader unable to tell a pass that found no round from a pass that never ran,
    // so this pass says which it was. The command's own `nothing to resume` is printed above like any other line of it.
    /**
     The lines the command printed, which is none for a command that answered nothing at all.
     */
    const printed = linesOf({ printed: asked.stdout, },);
    if (printed.length === 0) {
      settings.write(resumeCommandSaidNothingLineOf({ at: new Date(), },),);
    }
    return {};
  }
  return { answer, };
}

//endregion The commands a pass starts

//region The launcher

/**
 Starts one batch list through the launcher the caller named, printing every line the launcher wrote and one line of this
 command's own when it started nothing.

 The launcher's own status is what says whether it started the batch, which is the status its unit's state gives; no line of its
 output is read as that answer, and no line of it is dropped.

 @param settings - the commands, the folders and the lines of this pass

 @param batch - the batch list's name

 @example
 ```ts
 await startTheBatch({ settings, batch: 'rounds-resumed-at-175045' },);
 ```
 */
export async function startTheBatch({
  settings,
  batch,
}: {
  readonly settings: PassSettings;
  readonly batch: string;
},): Promise<void> {
  /**
   What the launcher answered.
   */
  const launched = await startOneHeldBatch({
    launcher: settings.launcher,
    words: [
      `--batch=${batch}`,
      `--runs-folder=${settings.runsFolder}`,
    ],
    folder: settings.checkoutFolder,
    environment: settings.environment,
    timeoutMilliseconds: settings.launcherSeconds * MILLISECONDS_PER_SECOND,
    run: settings.run,
  },);
  for (const line of linesOf({ printed: launched.stdout, },)) {
    settings.write(line,);
  }
  for (const line of linesOf({ printed: launched.stderr, },)) {
    settings.write(line,);
  }
  if (launched.status === 0) {
    return;
  }
  /**
   Why it did not start its batch, as the launcher's own words give it.
   */
  const reason = reasonInAFailedLauncher({
    status: launched.status,
    stdout: launched.stdout,
    stderr: launched.stderr,
  },);
  settings.write(batchNotStartedLineOf({
    at: new Date(),
    batch,
    reason,
  },),);
}

//endregion The launcher
