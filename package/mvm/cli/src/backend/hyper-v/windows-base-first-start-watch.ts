/**
 Watching one Windows base's first start: bounded PowerShell Direct looks and a
 thumbnail picture saved and reported when no answer comes for a while.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runOnHost, } from '../hosts/ssh-command-run.ts';
import { hostPath, } from './base-image-facts.ts';
import {
  DIRECT_LOOK_MILLISECONDS,
  keepStallPicture,
  parseWindowsDirectLook,
  parseWindowsStallLines,
  WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS,
  WINDOWS_STALL_SECONDS,
} from './windows-base-progress.ts';
import { waitWindowsDirectScript, } from './windows-base-wait-script.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds in one second.
 */
const MS_PER_SECOND = 1_000;

/**
 Extra milliseconds one host look may take beyond the script's own bound.
 */
const LOOK_GRACE_MILLISECONDS = 60_000;

//region One look

/**
 Saves and reports the stall picture of one look when it carries one.

 @param alias - SSH alias of the host

 @param lines - what the stall lines said

 @returns the line naming the stall and its kept picture
 */
async function stallLineOf({
  alias,
  lines,
}: {
  readonly alias: string;
  readonly lines: ReturnType<typeof parseWindowsStallLines>;
},): Promise<string> {
  /**
   Kept copy of the stall picture, empty when it could not be brought over.
   */
  const keptPicture = await (async function copyPicture(): Promise<string> {
    if (lines.picturePath === undefined)
      return '';
    try {
      return await keepStallPicture({
        alias,
        hostPath: lines.picturePath,
        moment: Date.now(),
      },);
    }
    catch (error: unknown) {
      return `could not be brought over: ${caughtValueText(error,)}`;
    }
  })();
  /**
   Note naming the kept picture, empty when none was kept.
   */
  const pictureNote = keptPicture === '' ? '' : `; thumbnail of the machine saved at ${keptPicture}`;
  /**
   Note naming a thumbnail failure, empty when the picture worked.
   */
  const failedNote = lines.pictureFailed === undefined ? '' : `; thumbnail failed: ${lines.pictureFailed}`;
  return `waiting on host ${alias}: PowerShell Direct has not answered for ${String(lines.stallSeconds,)} s${pictureNote}${failedNote}`;
}

/**
 Reports one look's stall picture once and logs a silent failure of the look.

 @param alias - SSH alias of the host

 @param look - what the host call answered

 @param state - whether a stall was reported already

 @returns the stall line to show, or empty when this look carries none
 */
async function reportLook({
  alias,
  look,
  state,
}: {
  readonly alias: string;
  readonly look: Awaited<ReturnType<typeof runOnHost>>;
  readonly state: { reported: boolean; };
},): Promise<string> {
  /**
   What the stall and picture lines said.
   */
  const lines = parseWindowsStallLines(look.stdout,);
  if ((lines.stallSeconds !== undefined) && (!state.reported)) {
    state.reported = true;
    return await stallLineOf({
      alias,
      lines,
    },);
  }
  if (look.status !== 0) {
    /**
     Whether the failed look printed nothing at all.
     */
    /**
     Standard output the look printed.
     */
    const stdoutText = look.stdout;
    /**
     Trimmed standard output of the look.
     */
    const stdoutTrimmed = stdoutText.trim();
    const silent = stdoutTrimmed === '';
    if (silent) {
      /**
       Standard error text the host printed, trimmed.
       */
      /**
       Standard error text the look printed.
       */
      const stderr = look.stderr;
      /**
       Standard error text the look printed, trimmed.
       */
      const stderrText = stderr.trim();
      tagged({
        tag: reportLook.name,
        l,
      },)
        .warn(`one PowerShell Direct look on host ${alias} failed with status ${String(look.status,)}: ${stderrText}`,);
    }
  }
  return '';
}

//endregion One look

//region Waiting for the answer

/**
 Waits for PowerShell Direct to answer the guest running its first start;
 saves a thumbnail picture and reports in words when no answer comes for the
 stall span.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param machineId - Hyper-V identifier of the machine

 @param now - moment the base was made, naming the picture

 @param onLine - one-line progress sink

 @param password - the base's password, handed on standard input only

 @param startedAt - moment the making began

 @param waitScriptPath - path on the host the wait script is uploaded to

 @returns computer name PowerShell Direct answered with

 @example
 ```ts
 const name = await watchWindowsFirstStart({ alias: 'win-host', folder, machineId, now, onLine, password, startedAt, waitScriptPath });
 ```
 */
export async function watchWindowsFirstStart({
  alias,
  folder,
  machineId,
  now,
  onLine,
  password,
  startedAt,
  waitScriptPath,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly machineId: string;
  readonly now: number;
  readonly onLine: (line: string,) => void;
  readonly password: string;
  readonly startedAt: number;
  readonly waitScriptPath: string;
},): Promise<string> {
  /**
   Path of the stall picture on the host.
   */
  const stallPicturePath = hostPath({
    parts: [`mvm-windows-stall-${String(now,)}.png`,],
    root: folder,
  },);
  /**
   Wait script bytes uploaded to the host.
   */
  const waitScriptBytes = new TextEncoder()
    .encode(
    waitWindowsDirectScript({
      machineId,
      picturePath: stallPicturePath,
      stallSeconds: WINDOWS_STALL_SECONDS,
      waitSeconds: DIRECT_LOOK_MILLISECONDS / MS_PER_SECOND,
    },),
    );
  await (await import('./create-local-files.ts',)).writeHostBinary({
    alias,
    bytes: waitScriptBytes,
    path: waitScriptPath,
  },);
  /**
   Moment after which the maker refuses to wait for an answer.
   */
  const deadlineAt = startedAt + WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS;
  /**
   Whether a stall was reported already.
   */
  const state = { reported: false, };
  /**
   Waits for one bounded look to answer.

   @returns computer name PowerShell Direct answered with
   */
  async function waitForAnswer(): Promise<string> {
    if (Date.now() >= deadlineAt) {
      throw new Error(`the Windows base first start on host ${alias} did not answer PowerShell Direct within ${String(WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS / MS_PER_SECOND,)} s`,);
    }
    /**
     What one PowerShell Direct look answered.
     */
    const look = await runOnHost({
      alias,
      deadlineMs: DIRECT_LOOK_MILLISECONDS + LOOK_GRACE_MILLISECONDS,
      input: `${password}\n`,
      words: [
        'powershell',
        '-NoProfile',
        '-NonInteractive',
        '-ExecutionPolicy',
        'Bypass',
        '-File',
        waitScriptPath,
      ],
    },);
    /**
     Stall line this look carries, or empty when it carries none.
     */
    const stallLine = await reportLook({
      alias,
      look,
      state,
    },);
    if (stallLine !== '')
      onLine(stallLine,);
    /**
     The look's kind.
     */
    const parsed = parseWindowsDirectLook(look.stdout,);
    if (parsed.kind === 'gone')
      throw new Error(`the Windows base machine ${machineId} on host ${alias} vanished before PowerShell Direct answered`,);
    if (parsed.kind === 'ready')
      return parsed.computer;
    return await waitForAnswer();
  }
  /**
   Computer name PowerShell Direct answered with.
   */
  const readyName = await waitForAnswer();
  onLine(`the Windows base first start on host ${alias} answers PowerShell Direct: ${readyName}`,);
  return readyName;
}

//endregion Waiting for the answer
