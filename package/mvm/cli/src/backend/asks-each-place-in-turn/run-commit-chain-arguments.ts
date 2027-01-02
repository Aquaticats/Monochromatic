/**
 The arguments one `run-commit` under `--backend auto` receives, kept out of `run-commit-chain.ts` for its line
 budget.

 @module
 */

import type { RentalKind, } from '../rental-kind.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';

/**
The parsed arguments one virtual `run-commit` receives.
 */
export type VirtualRunCommitArgs = {
  readonly againWhenTakenAway?: boolean;
  readonly asNormalUser?: boolean;
  readonly commit?: string;
  readonly keepNoDisk?: boolean;
  readonly name?: string;
  readonly prefix?: string;
  readonly quotaWaitSeconds?: number;
  readonly rental?: RentalKind;
  readonly vcpus?: number;
  readonly memoryGiB?: number;
  readonly diskGiB?: number;
  readonly addedNeeds?: readonly string[];
  readonly needs?: readonly VirtualMachineNeed[];
  readonly pull?: readonly string[];
  readonly push?: readonly string[];
  readonly quietReport?: boolean;
  readonly writeMachineName?: string;
  readonly words: readonly string[];
};
