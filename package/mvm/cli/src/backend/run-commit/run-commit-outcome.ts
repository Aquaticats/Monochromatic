/**
 What one `run-commit` call answers: the exit status, whether the machine is
 gone, and the provider that took it.

 @module
 */

import type { CreatedMachine, } from '../types.ts';
import type { RunCommitMachineGoneReason, } from './machine-gone.ts';

//region Shapes

/**
 What one `run-commit` call answers.
 */
export type RunCommitOutcome = {
  /**
   Exit status of the guest command, or 1 when a named file did not come back,
   or the port's failure status written by the caller.
   */
  readonly exitCode: number;
  /**
   Whether the ephemeral machine is confirmed gone.
   */
  readonly machineGone: boolean;
  /**
   Why the provider said the machine was gone, only when its command stream
   reported a lost connection rather than the command's own exit status.
   */
  readonly goneReason?: RunCommitMachineGoneReason;
  /**
   Provider that took the machine, when the port named one.
   */
  readonly provider: string;
  /**
   What the port said it made, when it said.
   */
  readonly created?: CreatedMachine;
};

//endregion Shapes
