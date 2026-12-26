/**
 Watching one Windows base's first start: bounded PowerShell Direct looks and a
 thumbnail picture saved and reported when no answer comes for a while.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runOnHost, } from '../hosts/ssh-command-run.ts';
import { hostPath, } from './base-image-facts.ts';
import { powerShellSingleQuoted, } from './maker-identity.ts';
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
  await (await import('./create-local-files.ts',)).writeHostBinary({
    alias,
    bytes: new TextEncoder()
      .encode(
        waitWindowsDirectScript({
          machineId,
          picturePath: stallPicturePath,
          stallSeconds: WINDOWS_STALL_SECONDS,
          waitSeconds: DIRECT_LOOK_MILLISECONDS / MS_PER_SECOND,
        },),
      ),
    path: waitScriptPath,
  },);
  /**
   Moment the stall was reported last, so one stall is named once.
   */
  let stallReported = false;
  /**
   Computer name PowerShell Direct answered with.
   */
  const readyName = (await (async function waitForAnswer(): Promise<string> {
    while (Date.now() - startedAt < WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS) {
      /**
       What one PowerShell Direct look answered.
       */
      const look = await runOnHost({
        alias,
        deadlineMs: DIRECT_LOOK_MILLISECONDS + 60_000,
        input: `${password}\n`,
        words: [
          'powershell',
          '-NoProfile',
          '-NonInteractive',
          '-ExecutionPolicy',
          'Bypass',
          '-File',
          powerShellSingleQuoted(waitScriptPath,),
        ],
      },);
      /**
       The look's kind.
       */
      const parsed = parseWindowsDirectLook(look.stdout,);
      /**
       What the stall and picture lines said.
       */
      const lines = parseWindowsStallLines(look.stdout,);
      if ((lines.stallSeconds !== undefined) && (!stallReported)) {
        stallReported = true;
        /**
         Kept copy of the stall picture, empty when it could not be brought over.
         */
        let keptPicture = '';
        if (lines.picturePath !== undefined) {
          try {
            keptPicture = await keepStallPicture({
              alias,
              hostPath: lines.picturePath,
              moment: Date.now(),
            },);
          }
          catch (error: unknown) {
            keptPicture = `could not be brought over: ${caughtValueText(error,)}`;
          }
        }
        onLine(`waiting on host ${alias}: PowerShell Direct has not answered for ${String(lines.stallSeconds,)} s`
          + (keptPicture === '' ? '' : `; thumbnail of the machine saved at ${keptPicture}`)
          + (lines.pictureFailed === undefined ? '' : `; thumbnail failed: ${lines.pictureFailed}`),);
      }
      if (parsed.kind === 'gone')
        throw new Error(`the Windows base machine ${machineId} on host ${alias} vanished before PowerShell Direct answered`,);
      if (parsed.kind === 'ready')
        return parsed.computer;
      if ((look.status !== 0) && (look.stdout.trim() === '')) {
        tagged({
          tag: watchWindowsFirstStart.name,
          l,
        },)
          .warn(`one PowerShell Direct look on host ${alias} failed with status ${String(look.status,)}: ${look.stderr
            .trim()}`,);
      }
    }
    throw new Error(`the Windows base first start on host ${alias} did not answer PowerShell Direct within ${String(WINDOWS_BASE_INSTALL_BOUND_MILLISECONDS / MS_PER_SECOND,)} s`,);
  })());
  onLine(`the Windows base first start on host ${alias} answers PowerShell Direct: ${readyName}`,);
  return readyName;
}
