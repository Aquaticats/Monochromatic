/**
 What one `run-commit` call answers: the exit status, whether the machine is
 gone, and the provider that took it.

 @module
 */

import type { CreatedMachine, } from '../types.ts';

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
   Provider that took the machine, when the port named one.
   */
  readonly provider: string;
  /**
   What the port said it made, when it said.
   */
  readonly created?: CreatedMachine;
};

//endregion Shapes
