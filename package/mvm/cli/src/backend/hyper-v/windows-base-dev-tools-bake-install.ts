/**
 Running the shared Windows dev-tools recipe inside the bake guest over
 PowerShell Direct, streaming its step lines into mvm's log and judging success
 by the guest program's exit code alone.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import { readHostText, } from '../hosts/host-files.ts';
import { hostPath, } from './base-image-facts.ts';
import { writeHostBinary, } from './create-local-files.ts';
import { runHostPowerShellFile, } from './windows-base-attempt.ts';
import {
  NO_TOOLS_INSTALL_EXIT,
  parseToolsInstallExit,
  toolsInstallExitText,
} from './windows-base-dev-tools-bake-helpers.ts';
import {
  INSTALL_OUTPUT_TAIL_CHARS,
  WINDOWS_TOOLS_INSTALL_HOST_DEADLINE_MS,
} from './windows-base-dev-tools-bake-constants.ts';
import {
  windowsToolsInstallGuestScript,
  windowsToolsInstallHostScript,
} from './windows-base-dev-tools-scripts.ts';
import { WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-dev-tools-pins.ts';

//region Constants

/**
 Milliseconds between reads of the host progress file while the install runs.
 */
const INSTALL_PROGRESS_POLL_MS = 2_000;

/**
 Prefix the host install script puts before each guest output line.
 */
const PROGRESS_LINE_PREFIX = 'MVM_LOG ';

//endregion Constants

//region Lines

/**
 A complete line's text after the host progress prefix, when it is one mvm logs.

 @param line - one line of the host progress file

 @returns the guest line to log, or empty text when it is not a step line
 */
function progressLogLineOf(line: string,): string {
  /**
   Guest line after the host prefix.
   */
  const guestLine = line.startsWith(PROGRESS_LINE_PREFIX,)
    ? line.slice(PROGRESS_LINE_PREFIX.length,)
    : line;
  // Windows ends a line with a carriage return before the newline, which would stand in the log as text.
  return guestLine.startsWith('mvm dev tools:',)
    ? guestLine.trimEnd()
    : '';
}

/**
 Logs every complete new `mvm dev tools:` line in the host progress text.

 @param state - how many lines were already logged

 @param text - progress file text read now

 @param onLine - one-line progress sink
 */
function logNewProgressLines({
  onLine,
  state,
  text,
}: {
  readonly onLine: (line: string,) => void;
  readonly state: { seen: number };
  readonly text: string;
},): void {
  if (text === '')
    return;
  /**
   All complete lines the file holds now.
   */
  const lines = text.split('\n',);
  /**
   Complete lines only, without a trailing partial line.
   */
  const complete = lines.slice(
    0,
    -1,
  );
  for (; state.seen < complete.length; state.seen += 1) {
    /**
     Guest step line, empty when the line is not one to log.
     */
    const guestLine = progressLogLineOf(complete[state.seen] ?? '',);
    if (guestLine !== '')
      onLine(guestLine,);
  }
}

/**
 The whole guest output the host progress text holds, with the host prefix
 removed.

 @param text - progress file text

 @returns guest output lines joined by newlines
 */
function guestOutputOf(text: string,): string {
  return text.split('\n',)
    .filter(function completeLine(line,) {
      return line !== '';
    },)
    .map(function guestText(line,) {
      return line.startsWith(PROGRESS_LINE_PREFIX,)
        ? line.slice(PROGRESS_LINE_PREFIX.length,)
        : line;
    },)
    .join('\n',);
}

//endregion Lines

//region Installing

/**
 Writes and runs the host script that installs the tools in the bake guest,
 streams one mvm log line per guest step while it runs, and fails naming the
 step and exit code when the guest exits nonzero.

 @param alias - SSH alias of the host

 @param credentialsPath - base credentials file path on the host

 @param machineId - Hyper-V identifier of the bake machine

 @param onLine - one-line progress sink

 @param recipeScript - shared Windows dev-tools recipe to run in the guest

 @param workFolder - work folder holding the pushed host script

 @throws Error when the install fails or prints no exit status
 
 @example
 ```ts
 await installWindowsToolsInBakeMachine({ alias, credentialsPath, machineId, onLine, recipeScript, workFolder });
 ```
 */
export async function installWindowsToolsInBakeMachine({
  alias,
  credentialsPath,
  machineId,
  onLine,
  recipeScript,
  workFolder,
}: {
  readonly alias: string;
  readonly credentialsPath: string;
  readonly machineId: string;
  readonly onLine: (line: string,) => void;
  readonly recipeScript: string;
  readonly workFolder: string;
},): Promise<void> {
  /**
   Host path of the recipe script pushed into the guest.
   */
  const recipeScriptPath = hostPath({
    parts: ['install-dev-tools.ps1',],
    root: workFolder,
  },);
  /**
   Host script file the bake runs.
   */
  const installHostPath = hostPath({
    parts: ['install-dev-tools-host.ps1',],
    root: workFolder,
  },);
  /**
   Host file the guest output lines stream into.
   */
  const progressPath = hostPath({
    parts: ['install-progress.log',],
    root: workFolder,
  },);
  /**
   Host script that copies the recipe script into the guest and runs it there.
   */
  const installHostScript = windowsToolsInstallHostScript({
    credentialsPath,
    innerScript: windowsToolsInstallGuestScript({
      hostScriptPath: recipeScriptPath,
      installScriptPath: WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH,
      machineId,
      progressPath,
    },),
    scriptBase64: Buffer.from(
      recipeScript,
      'utf8',
    )
      .toString('base64',),
    scriptPath: recipeScriptPath,
  },);
  await writeHostBinary({
    alias,
    bytes: new TextEncoder()
      .encode(installHostScript,),
    path: installHostPath,
  },);
  onLine(`about to install the Windows dev tools inside the bake machine on host ${alias}`,);
  /**
   What the host call that runs the install script answers, awaited below.
   */
  const installing = runHostPowerShellFile({
    alias,
    deadlineMs: WINDOWS_TOOLS_INSTALL_HOST_DEADLINE_MS,
    path: installHostPath,
  },);
  /**
   How many progress lines were already logged.
   */
  const progress = { seen: 0 };
  /**
   Answer of the host call once it ended.
   */
  const installed = await (async function waitWithProgress(): Promise<{
    readonly status: number;
    readonly stdout: string;
    readonly stderr: string;
  }> {
    for (;;) {
      /**
       Answer so far, or the waiting marker before the host call ended.
       */
      // oxlint-disable-next-line no-await-in-loop -- one progress poll waits for the next look at the running install
      const outcome = await Promise.race([
        installing.then(function answerOfInstall(answer,) {
          return {
            answer,
            kind: 'answer' as const,
          };
        },),
        delay(INSTALL_PROGRESS_POLL_MS,)
          .then(function waitTick() {
            return {
              kind: 'tick' as const,
            };
          },),
      ],);
      /**
       Host progress text read now, empty when the host wrote none.
       */
      // oxlint-disable-next-line no-await-in-loop -- one read of the progress file while the install runs
      const progressText = await readHostText({
        alias,
        os: 'windows',
        path: progressPath,
      },);
      logNewProgressLines({
        onLine,
        state: progress,
        text: progressText,
      },);
      if (outcome.kind === 'answer')
        return outcome.answer;
    }
  })();
  /**
   Final host progress text after the install ended.
   */
  const finalProgress = await readHostText({
    alias,
    os: 'windows',
    path: progressPath,
  },);
  logNewProgressLines({
    onLine,
    state: progress,
    text: finalProgress,
  },);
  /**
   Whole guest output, from the host progress file when it stands or the host
   call's own output otherwise.
   */
  const guestOutput = finalProgress.trim() !== ''
    ? guestOutputOf(finalProgress,)
    : installed.stdout
      .trim();
  /**
   Exit status the guest install script returned.
   */
  const parsedExit = parseToolsInstallExit(guestOutput,);
  /**
   Exit status read from the host call's own output when the progress file named none.
   */
  const installExit = (parsedExit === NO_TOOLS_INSTALL_EXIT)
    ? parseToolsInstallExit(installed.stdout,)
    : parsedExit;
  if ((installed.status !== 0) || ((typeof installExit) !== 'number')
    || (installExit !== 0)) {
    /**
     Last part of the guest output, bounded for a readable error.
     */
    const tail = (guestOutput.length > INSTALL_OUTPUT_TAIL_CHARS)
      ? guestOutput.slice(-INSTALL_OUTPUT_TAIL_CHARS,)
      : guestOutput;
    throw new Error(`installing the Windows dev tools in the bake machine on host ${alias} failed: host status ${String(installed.status,)} and install exit ${toolsInstallExitText(installExit,)}. The old bases stay whole. Last output: ${tail}`,);
  }
}

//endregion Installing
