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

//region Create wish

/**
 One wish for one machine: the disk it boots from, the words of its create
 command, and the request id that every retry of the same wish repeats, so
 Google makes at most one machine of it.
 */
export type GcloudCreateWish = {
  readonly createArgs: readonly string[];
  readonly diskName: string;
  readonly requestId: string;
  /**
   Whether the disk is the kept template disk of an earlier run.
   */
  readonly usesKept: boolean;
};

/**
 Makes the create wish of one option for one disk, with a request id of its own.

 @param diskName - disk the machine boots from

 @param option - priced option the wish is for

 @param request - machine request

 @param setup - resolved project, plan and kept disk

 @param usesKept - whether the disk is the kept template disk

 @returns the wish

 @example
 ```ts
 const wish = gcloudCreateWishOf({ diskName: 'mvm-wt-a', option, request, setup, usesKept: true });
 ```
 */
export function gcloudCreateWishOf({
  diskName,
  option,
  request,
  setup,
  usesKept,
}: {
  readonly diskName: string;
  readonly option: GcloudCreateOption;
  readonly request: RunCommitCreateRequest;
  readonly setup: Pick<GcloudRunCommitSetup, 'fullName' | 'hostMark' | 'project' | 'publicKey' | 'route'>;
  readonly usesKept: boolean;
},): GcloudCreateWish {
  return {
    createArgs: runCommitOptionInstanceCreateArgs({
      diskName,
      option,
      request,
      setup,
    },),
    diskName,
    requestId: newWriteRequestId(),
    usesKept,
  };
}

//endregion Create wish

//region Kept disk gone

/**
 What switching an option to its fresh disk came to: `ready` with the wish that
 boots from the candidate, or the option's own answer ends it.
 */
export type GcloudFreshDiskSwitch =
  | GcloudRunCommitOptionAnswer
    | {
      readonly kind: 'ready';
      readonly wish: GcloudCreateWish;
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

 @returns the wish for the fresh disk once the candidate stands, or what the option came to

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
  return {
    kind: 'ready',
    wish: gcloudCreateWishOf({
      diskName: setup.templateDiskName,
      option,
      request,
      setup,
      usesKept: false,
    },),
  };
}

//endregion Kept disk gone
