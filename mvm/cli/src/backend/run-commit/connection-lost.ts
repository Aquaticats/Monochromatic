/**
 The outcome of streaming one guest command line, telling a command's own exit
 status from a connection to the machine that went away before the command
 answered.

 @module
 */

import type { RunCommitMachineGoneReason, } from './machine-gone.ts';

//region Shapes

/**
 What streaming one guest command line came to.
 */
export type GuestCommandOutcome =
  | {
    readonly kind: 'exited';
    readonly code: number;
  }
    | {
      /**
       Status the run ends with, when the transport names one of its own for this loss.
       */
      readonly code?: number;
      /**
       Why the provider said the machine is gone, when it said.
       */
      readonly goneReason?: RunCommitMachineGoneReason;
      readonly kind: 'connection-lost';
      readonly detail: string;
    };

/**
 Exit status OpenSSH and the remote command transports use when the connection
 itself failed rather than the guest command answered.
 */
export const CONNECTION_LOST_EXIT_STATUS: number = 255;

//endregion Shapes

//region Reading

/**
 Classifies one transport exit status as the command's own exit or a lost
 connection.

 @param code - exit status the transport reported

 @param detail - words naming what the transport said

 @returns the outcome

 @example
 ```ts
 guestCommandOutcomeOf({ code: 255, detail: 'ssh: connect to host closed' }); // { kind: 'connection-lost', detail: 'ssh: connect to host closed' }
 ```
 */
export function guestCommandOutcomeOf({
  code,
  detail = 'the connection to the machine went away',
}: {
  readonly code: number;
  readonly detail?: string;
},): GuestCommandOutcome {
  if (code === CONNECTION_LOST_EXIT_STATUS)
    return {
      detail,
      kind: 'connection-lost',
    };
  return {
    code,
    kind: 'exited',
  };
}

//endregion Reading
