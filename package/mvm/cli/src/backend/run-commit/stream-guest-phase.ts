/**
 Streams one guest script through a provider port, telling a command's own exit
 from a lost connection.

 @module
 */

import type { GuestCommandOutcome, } from './connection-lost.ts';
import type { RunCommitPort, } from './port.ts';

//region Streaming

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
   Words this port uses to run one guest script.
   */
  const words = port.guestScriptWordsOf?.(guestScript,)
    ?? [
      'sh',
      '-c',
      guestScript,
    ];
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

//endregion Streaming
