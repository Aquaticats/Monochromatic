/**
 What a one-shot run says, and the status it ends with, when its destroy did not
 confirm that the machine it made is gone.

 A one-shot run creates a machine, runs one command in it, and destroys it. A
 destroy returns only once it has seen the machine gone, so a destroy that fails
 leaves a machine that may still stand, and a rented machine that stands still
 bills. A run that ended on that failure with the guest command's own status read
 as a success whenever the command succeeded, and one `info` line was all that
 said a machine might be left. So the sentence here goes to standard error, where
 the guest's own output cannot drown it, and the status here is the run's own.

 @module
 */

import type { BackendKind, } from './backend/types.ts';
import { VM_PREFIX, } from './config.ts';

//region The status the run ends with

/**
 The status a one-shot run ends with when its destroy could not confirm the
 machine gone and the guest command itself succeeded.

 Every other status a run ends with already means something: `0` is a run whose
 machine is gone, `1` is `mvm` reporting a failure of its own, `130` and `143` are
 a run a signal interrupted, and any other status is the guest command's own. No
 command of this package gives `3` a meaning of its own, so a script that reads a
 run's status can tell the machine's fate apart from both.

 @example
 ```ts
 process.exitCode = MACHINE_MAY_STILL_STAND_EXIT_STATUS;
 ```
 */
export const MACHINE_MAY_STILL_STAND_EXIT_STATUS = 3;

//endregion The status the run ends with

//region The sentence a person acts on

/**
 The sentence a one-shot run prints on standard error when its destroy could not
 confirm the machine gone.

 It names the machine's label as the provider knows it, the command that lists the
 machines the backend holds, and the command that ends this one, because those are
 the three things a person needs: what to look for, what to look at, and what to
 type.

 @param kind - backend the machine was made on, which the two commands must name,
 because `mvm` refuses a command that names no backend

 @param name - the machine's name, without the prefix its label carries

 @returns one line naming the machine and the two commands

 @example
 ```ts
 machineMayStillStandSentence({ kind: 'ovh', name: 'ephemeral-a8b127a6' });
 ```
 */
export function machineMayStillStandSentence({
  kind,
  name,
}: {
  readonly kind: BackendKind;
  readonly name: string;
},): string {
  /**
   The machine's label as the provider knows it, which is the name with the prefix
   every machine of this tool carries.
   */
  const label = `${VM_PREFIX}${name}`;
  return `mvm: the destroy of ${label} did not confirm it gone, so the machine may still stand, and still bill if it was rented; run \`mvm --backend ${kind} list\` to see the machines this backend holds, and \`mvm --backend ${kind} destroy ${name}\` to end it`;
}

//endregion The sentence a person acts on
