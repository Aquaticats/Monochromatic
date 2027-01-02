/**
 Streams one guest script through a provider port, telling a command's own exit
 from a lost connection.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { GuestCommandOutcome, } from './connection-lost.ts';
import type { RunCommitPort, } from './port.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Streaming

/**
 Runs one guest script's words through the port's stream and answers its outcome.

 @param machineName - ephemeral machine name without mvm's prefix

 @param phase - guest phase this script is

 @param port - chosen provider port

 @param signal - abort signal that stops the stream

 @param startClaimPath - path the guest claims before starting, when the port asks for one

 @param words - words the port runs

 @returns the streamed outcome

 @example
 ```ts
 await streamGuestWords({ machineName: 'wt-1', phase: 'command', port, signal, words: ['sh', '-c', 'true'] });
 ```
 */
async function streamGuestWords({
  machineName,
  phase,
  port,
  signal,
  startClaimPath,
  words,
}: {
  readonly machineName: string;
  readonly phase: 'setup' | 'command' | 'single';
  readonly port: RunCommitPort;
  readonly signal: AbortSignal;
  readonly startClaimPath?: string;
  readonly words: readonly string[];
},): Promise<GuestCommandOutcome> {
  if (port.streamCommandOutcome !== undefined) {
    return await port.streamCommandOutcome({
      name: machineName,
      phase,
      signal,
      ...((startClaimPath === undefined) ? {} : { startClaimPath, }),
      words,
    },);
  }
  return {
    code: await port.streamCommand({
      name: machineName,
      phase,
      signal,
      ...((startClaimPath === undefined) ? {} : { startClaimPath, }),
      words,
    },),
    kind: 'exited',
  };
}

/**
 Streams one guest script and tells a command's own exit from a lost connection.

 @param guestScript - shell script to run in the guest

 @param machineName - ephemeral machine name without mvm's prefix

 @param phase - guest phase this script is

 @param port - chosen provider port

 @param signal - abort signal that stops the stream

 @param startClaimPath - path the guest claims before starting, when the port asks for one

 @returns the streamed outcome

 @example
 ```ts
 const outcome = await streamGuest({ guestScript: 'true', machineName: 'wt-1', phase: 'command', port, signal });
 ```
 */
export async function streamGuest({
  guestScript,
  machineName,
  phase,
  port,
  signal,
  startClaimPath,
}: {
  readonly guestScript: string;
  readonly machineName: string;
  readonly phase: 'setup' | 'command' | 'single';
  readonly port: RunCommitPort;
  readonly signal: AbortSignal;
  readonly startClaimPath?: string;
},): Promise<GuestCommandOutcome> {
  /**
   Logger scoped to this stream so a script file's fate is attributable.
   */
  const rl = tagged({
    tag: streamGuest.name,
    l,
  },);
  if (port.scriptFile === undefined) {
    /**
     Words this port uses to run one guest script.
     */
    const words = port.guestScriptWordsOf?.(guestScript,)
      ?? [
        'sh',
        '-c',
        guestScript,
      ];
    return await streamGuestWords({
      machineName,
      phase,
      port,
      signal,
      ...((startClaimPath === undefined) ? {} : { startClaimPath, }),
      words,
    },);
  }
  /**
   The port's script-file operations.
   */
  const {
    scriptFile,
  } = port;
  /**
   Guest path of this phase's script file, unique on the machine.
   */
  const guestPath = `/root/.mvm-run-commit-script.${randomUUID()}`;
  /**
   Script text written to the guest file.
   */
  const content = scriptFile.textOf?.(guestScript,)
    ?? guestScript;
  /**
   Removes the script file when this scope ends, also after a failure.
   */
  await using _scriptFile = {
    async [Symbol.asyncDispose](): Promise<void> {
      try {
        await scriptFile.remove({
          guestPath,
          name: machineName,
        },);
      }
      catch (error: unknown) {
        rl.warn(`could not remove the script file ${guestPath} after its phase ran: ${caughtValueText(error,)}`,);
      }
    },
  };
  await scriptFile.write({
    content,
    guestPath,
    name: machineName,
  },);
  return await streamGuestWords({
    machineName,
    phase,
    port,
    signal,
    ...((startClaimPath === undefined) ? {} : { startClaimPath, }),
    words: [
      'sh',
      guestPath,
    ],
  },);
}

//endregion Streaming
