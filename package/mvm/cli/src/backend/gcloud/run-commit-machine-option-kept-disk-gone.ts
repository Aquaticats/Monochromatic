/**
 Switching one Google Cloud `run-commit` option whose kept template disk went
 away before its instance create: it drops the kept disk, makes the fresh
 candidate disk from the stored image, and answers the create words that attach
 that candidate.

 @module
 */

import type {
  GcloudCreateOption,
} from './create-size.ts';
import { newWriteRequestId, } from './gcloud-https-write-requests.ts';
import type { GcloudLog, } from './machine-presence.ts';
import {
  runCommitOptionInstanceCreateArgs,
} from './run-commit-machine-args.ts';
import type {
  GcloudRunCommitAttemptState,
  GcloudRunCommitCandidate,
  GcloudRunCommitOptionAnswer,
} from './run-commit-machine-option-types.ts';
import {
  prepareGcloudRunCommitDisk,
} from './run-commit-machine-option-disk.ts';
import {
  forgetGcloudRunCommitKeptDisk,
  type GcloudRunCommitSetup,
} from './run-commit-machine-setup.ts';
import type { GcloudDisk, } from './types.ts';
import type { RunCommitCreateRequest, } from '../run-commit/port.ts';

//region Kept disk gone

/**
 What switching an option to its fresh disk came to: `ready` carries the create
 words and request id that attach the candidate, or the option's own answer ends
 it.
 */
export type GcloudFreshDiskSwitch =
  | GcloudRunCommitOptionAnswer
  | {
    readonly kind: 'ready';
    readonly createArgs: readonly string[];
    readonly diskName: string;
    readonly requestId: string;
  };

/**
 Switches one option whose kept template disk the create refused as not found to
 a fresh candidate disk booted from the stored dev-tools image, saying in one
 line that the kept disk is gone.

 @param candidate - candidate disk state this run mutates

 @param dropCandidate - deletes the candidate disk and confirms it gone

 @param listedDisks - every disk the zones held when this run started

 @param option - priced option whose kept disk went away

 @param request - machine request

 @param rl - logger

 @param setup - resolved project, plan and kept disk

 @param state - state accumulated across the attempts

 @returns the fresh create words once the candidate stands, or what the option came to

 @example
 ```ts
 const switched = await switchGcloudOptionToFreshDisk({ candidate, dropCandidate, listedDisks, option, request, rl, setup, state });
 ```
 */
export async function switchGcloudOptionToFreshDisk({
  candidate,
  dropCandidate,
  listedDisks,
  option,
  request,
  rl,
  setup,
  state,
}: {
  readonly candidate: GcloudRunCommitCandidate;
  readonly dropCandidate: () => Promise<void>;
  readonly listedDisks: readonly GcloudDisk[];
  readonly option: GcloudCreateOption;
  readonly request: RunCommitCreateRequest;
  readonly rl: GcloudLog;
  readonly setup: GcloudRunCommitSetup;
  readonly state: GcloudRunCommitAttemptState;
},): Promise<GcloudFreshDiskSwitch> {
  forgetGcloudRunCommitKeptDisk({
    rl,
    setup,
  },);
  /**
   Whether the fresh candidate disk stands, or what this option came to without one.
   */
  const disk = await prepareGcloudRunCommitDisk({
    candidate,
    dropCandidate,
    listedDisks,
    option,
    request,
    rl,
    setup,
    state,
  },);
  if (disk !== 'ready')
    return disk;
  /**
   Disk name the fresh candidate disk keeps.
   */
  const diskName = setup.templateDiskName;
  return {
    createArgs: runCommitOptionInstanceCreateArgs({
      diskName,
      option,
      request,
      setup,
    },),
    diskName,
    kind: 'ready',
    requestId: newWriteRequestId(),
  };
}

//endregion Kept disk gone
