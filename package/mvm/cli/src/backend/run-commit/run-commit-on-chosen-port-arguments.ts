/**
 Arguments one run-commit call passes to the chosen provider's run.

 @module
 */

import type { RunCommitAttempt, } from './port.ts';
import type { CreatedMachine, } from '../types.ts';
import type { RunJob, } from '../run-report/job.ts';

/**
 Arguments one run-commit call passes to the chosen provider's run.
 */
export type RunOnChosenPortArguments = {
  readonly asNormalUser: boolean;
  readonly chosen: {
    readonly attempt: RunCommitAttempt;
    readonly created: CreatedMachine;
    readonly templatePresent: boolean;
  };
  readonly commandScript: string;
  readonly job?: RunJob;
  readonly machineCreateMilliseconds: number;
  readonly machineName: string;
  readonly machineNameFile?: string;
  readonly pushes: readonly {
    readonly guestPath: string;
    readonly localPath: string;
  }[];
  readonly quietReport: boolean;
  readonly results: readonly {
    readonly guestPath: string;
    readonly hostPath: string;
  }[];
  readonly rl: {
    readonly info: (message: string,) => void;
    readonly error: (message: string,) => void
  };
  readonly script: string;
  readonly setupScript: string;
  readonly templateName: string;
  readonly worktree: string;
};
