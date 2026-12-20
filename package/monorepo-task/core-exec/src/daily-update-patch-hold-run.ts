/**
 Reports a command's exact-version patch hold to the update's journal and hold record.

 @module
 */

import type { HeldAtVersion, } from './daily-update-catalog-hold.ts';
import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import {
  firstHeldAtOf,
  type HoldRecord,
  NO_FIRST_HELD_AT,
} from './daily-update-hold-record.ts';
import { patchHoldSentence, } from './daily-update-patch-hold-words.ts';
import {
  applyPatchHold,
  liftPatchHold,
  type PatchHoldPlan,
  pinPatchOverrides,
} from './daily-update-patch-overrides.ts';
import { patchEntriesOf, } from './daily-update-patch-entries.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';
import type {
  PeerHold,
  UpdateCommand,
} from './daily-update-plan.ts';

/**
 Answer of {@link patchHoldResultOf} for a command that held no dependency at an exact version.
 */
export const NO_PATCH_RESULT: unique symbol = Symbol('this command held no dependency at an exact version',);

/**
 What a successful patch hold reports.
 */
export type PatchHoldResult = {
  /**
   The packages held at their patched versions.
   */
  readonly held: readonly HeldAtVersion[];
  /**
   The sentence the owner reads about the hold.
   */
  readonly sentence: string;
};

/**
 The current patch hold plan of one command, when it has one.
 */
export type PatchHoldState = {
  /**
   The plan written into the workspace, absent when no patch entry named an exact version.
   */
  plan?: PatchHoldPlan;
};

/**
 Reads the exact-version patch entries before a dependency update runs, pins them in the workspace and writes what it
 held to the journal.

 @param effects - the outside world

 @param command - the command about to run

 @param workspaceBefore - workspace text the group found, or its absence

 @param peerHold - the group's peer hold, naming the workspace file

 @param patchState - where the applied plan is kept for the command's end

 @example
 ```ts
 await preparePatchHold({ effects, command, workspaceBefore, peerHold, patchState, },);
 ```
 */
export async function preparePatchHold({
  effects,
  command,
  workspaceBefore,
  peerHold,
  patchState,
}: {
  readonly effects: DailyUpdateEffects;
  readonly command: UpdateCommand;
  readonly workspaceBefore: FileText;
  readonly peerHold?: PeerHold;
  readonly patchState: PatchHoldState;
},): Promise<void> {
  if ((command.holdsPatchedVersions !== true) || (peerHold === undefined))
    return;
  if (workspaceBefore === FILE_NOT_THERE)
    return;
  /**
   The exact-version patch entries of the workspace.
   */
  const entries = patchEntriesOf({ workspaceText: workspaceBefore, },);
  if (entries.length === 0)
    return;
  /**
   The patch hold plan for this command.
   */
  const plan = pinPatchOverrides({
    workspaceText: workspaceBefore,
    patches: entries,
  },);
  patchState.plan = plan;
  await applyPatchHold({
    effects,
    repositoryPath: peerHold.declarations,
    plan,
  },);
  /**
   The packages held at their patched versions.
   */
  const { patches, } = plan;
  effects.log(
    `holding patched packages for ${command.label}: ${patches
      .map(function named(patch,) {
        return `${patch.name} at ${patch.version}`;
      },)
      .join(', ')}`,
  );
}

/**
 Lifts the patch pins when the command ends by any path, so no temporary override reaches the commit.

 @param effects - the outside world

 @param repositoryPath - repository-relative path of the workspace file

 @param patchState - the command's patch hold state

 @example
 ```ts
 await releasePatchHold({ effects, repositoryPath: 'pnpm-workspace.yaml', patchState, },);
 ```
 */
export async function releasePatchHold({
  effects,
  repositoryPath,
  patchState,
}: {
  readonly effects: DailyUpdateEffects;
  readonly repositoryPath: string;
  readonly patchState: PatchHoldState;
},): Promise<void> {
  /**
   The plan to lift.
   */
  const { plan, } = patchState;
  if (plan === undefined)
    return;
  await liftPatchHold({
    effects,
    repositoryPath,
    plan,
  },);
}

/**
 Writes the declarations text with the peer hold and any patch hold together.

 @param effects - the outside world

 @param repositoryPath - repository-relative path of the workspace file

 @param plan - the peer hold plan

 @param patchState - the command's patch hold state, updated when the patch hold is reapplied

 @example
 ```ts
 await writePeerHoldPlan({ effects, repositoryPath: 'pnpm-workspace.yaml', plan, patchState, },);
 ```
 */
export async function writePeerHoldPlan({
  effects,
  repositoryPath,
  plan,
  patchState,
}: {
  readonly effects: DailyUpdateEffects;
  readonly repositoryPath: string;
  readonly plan: { readonly pinnedText: string; };
  readonly patchState: PatchHoldState;
},): Promise<void> {
  /**
   The declarations text the peer hold computed.
   */
  const { pinnedText: peerPinnedText, } = plan;
  /**
   The patch hold as it stood before the peer hold rewrote the declarations.
   */
  const { plan: heldPatchPlan, } = patchState;
  if (heldPatchPlan === undefined) {
    await effects.writeText({
      absolutePath: `${effects.repository}/${repositoryPath}`,
      text: peerPinnedText,
    },);
    return;
  }
  /**
   The patch hold reapplied over the peer hold's declarations text.
   */
  const repinned = pinPatchOverrides({
    workspaceText: peerPinnedText,
    patches: heldPatchPlan.patches,
  },);
  patchState.plan = repinned;
  /**
   The pinned declarations text with both holds.
   */
  const { pinnedText: repinnedText, } = repinned;
  await effects.writeText({
    absolutePath: `${effects.repository}/${repositoryPath}`,
    text: repinnedText,
  },);
}

/**
 Reports a command's patch hold from its current state, or says it had none.

 @param patchState - the command's patch hold state

 @param groupName - the group the command belongs to

 @param commandLabel - the command that ran

 @param record - what earlier nights held back

 @param log - writes one journal line

 @returns the held packages and sentence, or {@link NO_PATCH_RESULT}

 @example
 ```ts
 const result = patchResultFromState({ patchState, groupName: 'dependency locks', commandLabel: 'pants --no-pantsd export-codegen //:deps.update', record, log, });
 ```
 */
export function patchResultFromState({
  patchState,
  groupName,
  commandLabel,
  record,
  log,
}: {
  readonly patchState: PatchHoldState;
  readonly groupName: string;
  readonly commandLabel: string;
  readonly record: HoldRecord;
  readonly log: (line: string,) => void;
},): PatchHoldResult | typeof NO_PATCH_RESULT {
  /**
   The plan this command wrote, absent when it held none.
   */
  const { plan, } = patchState;
  if (plan === undefined)
    return NO_PATCH_RESULT;
  return patchHoldResultOf({
    plan,
    groupName,
    commandLabel,
    record,
    log,
  },);
}

/**
 Builds the held packages and sentence for a command's patch hold, and writes the sentence to the journal.

 @param plan - the patch hold plan

 @param groupName - the group the command belongs to

 @param commandLabel - the command that ran

 @param record - what earlier nights held back

 @param log - writes one journal line

 @returns the held packages and sentence, or {@link NO_PATCH_RESULT} when the command had no patch hold

 @example
 ```ts
 const result = patchHoldResultOf({ plan, groupName: 'dependency locks', commandLabel: 'pants --no-pantsd export-codegen //:deps.update', record, log, });
 ```
 */
export function patchHoldResultOf({
  plan,
  groupName,
  commandLabel,
  record,
  log,
}: {
  readonly plan: PatchHoldPlan;
  readonly groupName: string;
  readonly commandLabel: string;
  readonly record: HoldRecord;
  readonly log: (line: string,) => void;
},): PatchHoldResult | typeof NO_PATCH_RESULT {
  /**
   The patch entries this plan holds.
   */
  const { patches, } = plan;
  /**
   The packages held at their patched versions.
   */
  const held: readonly HeldAtVersion[] = patches
    .map(function heldAtPatch(patch,): HeldAtVersion {
      return {
        name: patch.name,
        kept: patch.version,
      };
    },);
  /**
   The night an earlier record gave this hold, when one did.
   */
  const recorded = firstHeldAtOf({
    record,
    names: held.map(function nameOf(entry: Readonly<HeldAtVersion>,) {
      return entry.name;
    },),
  },);
  /**
   The sentence the owner reads, which keeps the night an earlier record gave this hold.
   */
  const sentence = patchHoldSentence({
    groupName,
    commandLabel,
    held: patches,
    ...(recorded === NO_FIRST_HELD_AT ? {} : { firstHeldAt: recorded, }),
  },);
  log(sentence,);
  return {
    held,
    sentence,
  };
}
