/**
 What the backend of a provider, or the one that asks each place in turn, hands
 to the shared `run-commit` when it starts a run.

 @module
 */

import type { DevToolsArchitecture, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import type { ProviderRecordStore, } from '../provider-records.ts';
import type { RunCommitAttempt, } from './port.ts';
import type {
  RunCommitArguments,
  RunCommitAttemptsInput,
} from './run-commit-plan.ts';
import type { RecordedSizeReader, } from './run-commit-recorded-size.ts';

/**
 The caller's arguments, the places to try in their order, and what holds for
 every one of them.
 */
export type WhatARunCommitCallIsGiven = {
  readonly architecture?: DevToolsArchitecture;
  readonly args: RunCommitArguments & { readonly writeMachineName?: string; };
  readonly guestOs?: 'linux' | 'windows';
  readonly attemptsFor: (
    input: RunCommitAttemptsInput,
  ) => readonly RunCommitAttempt[] | Promise<readonly RunCommitAttempt[]>;
  readonly logName?: string;
  /**
   Store the run-owned machine record is written into, defaulting to this
   account's record folder when omitted.
   */
  readonly records?: ProviderRecordStore;
  readonly recordedSize?: RecordedSizeReader;
  readonly root?: string;
  readonly validateName: (name: string,) => void;
};
