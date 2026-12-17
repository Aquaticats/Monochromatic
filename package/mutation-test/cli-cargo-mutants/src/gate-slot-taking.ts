/**
 Takes a host-wide slot, naming the holder of each slot when every slot is held.

 @module
 */

import {
  type GateSlotOptions,
  slotClaimPrefix,
  slotLockPath,
} from './gate-slot.ts';
import { probeLegacyLock } from './legacy-flock.ts';
import {
  liveOwnerOf,
  type OwnerClaim,
  takeClaim,
} from './owner-claim.ts';
import { noLiveOwner } from './claim-liveness.ts';
import { holdLegacyLockOrGiveBack } from './legacy-hold-or-give-back.ts';

/**
 A slot held by a live process of this release.
 */
export type ProcessHolder = {
  /**
   Marks the holder as a process with a claim.
   */
  readonly kind: 'process';
  /**
   The slot, counted from one.
   */
  readonly slot: number;
  /**
   The holder's process id.
   */
  readonly pid: number;
};

/**
 A slot held by a gate of the earlier release, which holds a kernel lock on the slot file.
 */
export type EarlierReleaseHolder = {
  /**
   Marks the holder as a gate of the earlier release.
   */
  readonly kind: 'earlier-release';
  /**
   The slot, counted from one.
   */
  readonly slot: number;
};

/**
 Who holds a slot.
 */
export type SlotHolder = ProcessHolder | EarlierReleaseHolder;

/**
 A slot this gate took.
 */
export type SlotTaken = {
  /**
   Marks the attempt as having taken a slot.
   */
  readonly kind: 'taken';
  /**
   The slot, counted from one.
   */
  readonly slot: number;
  /**
   The claim, to release when the command ends.
   */
  readonly claim: OwnerClaim;
  /**
   The kernel lock on the slot file, which keeps a gate of the earlier release that polls the slot from starting a command
   in it; released with the claim.
   */
  readonly legacyLock: AsyncDisposable;
};

/**
 Every slot is held.
 */
export type SlotsFull = {
  /**
   Marks the attempt as having found every slot held.
   */
  readonly kind: 'full';
  /**
   The holder of each slot, in slot order.
   */
  readonly holders: readonly SlotHolder[];
};

/**
 Try the slots in order from one, probing the earlier release's lock file first, and take the first free one.

 @param options - slot settings
 
 @param slot - the slot to try now
 
 @param holders - who held the slots tried so far

 @returns the slot taken, or who holds every slot

 @example
 ```ts
 await tryFrom({ options, slot: 1, holders: [] });
 ```
 */
async function tryFrom({
  options,
  slot,
  holders,
}: {
  readonly options: GateSlotOptions;
  readonly slot: number;
  readonly holders: readonly SlotHolder[];
}): Promise<SlotTaken | SlotsFull> {
  if (slot > options.slotCount)
    return {
      kind: 'full',
      holders,
    };
  /**
   The earlier release's lock file of this slot.
   */
  const lockFile = slotLockPath({
    lockDirectory: options.lockDirectory,
    slot,
  });
  // A gate of the earlier release holds a kernel lock on the slot file instead of a claim, and a gate of this release holds
  // that lock too while its command runs: a held lock is a live owner either way. The file is never removed, because a gate of
  // the earlier release that is still waiting creates and locks it again on each poll.
  /**
   What the probe found at the earlier release's lock file.
   */
  const standing = await probeLegacyLock({
    path: lockFile,
    retireWhenFree: false,
  });
  if (standing === 'held')
    return await tryFrom({
      options,
      slot: slot + 1,
      holders: [
        ...holders,
        await holderOfLockedSlot({
          options,
          slot,
        }),
      ],
    });
  /**
   What taking this slot's claim came to.
   */
  const outcome = await takeClaim({
    directory: options.lockDirectory,
    prefix: slotClaimPrefix(slot),
  });
  if (outcome.kind === 'held') {
    /**
     The kernel lock a gate of the earlier release would poll for, kept for as long as the claim.
     */
    const hold = await holdLegacyLockOrGiveBack({
      path: lockFile,
      claim: outcome.claim,
    });
    if (hold.kind === 'kept')
      return {
        kind: 'taken',
        slot,
        claim: outcome.claim,
        legacyLock: hold.lock,
      };
    // A gate of the earlier release took the lock after the probe: give the claim back, and count the slot as held by it.
    await outcome.claim
      .release();
    return await tryFrom({
      options,
      slot: slot + 1,
      holders: [
        ...holders,
        {
          kind: 'earlier-release',
          slot,
        },
      ],
    });
  }
  return await tryFrom({
    options,
    slot: slot + 1,
    holders: [
      ...holders,
      {
        kind: 'process',
        slot,
        pid: outcome.owner
          .pid,
      },
    ],
  });
}

/**
 Name who holds a slot whose lock file is locked: a live process with a claim in the slot, which holds the lock too, or else a
 gate of the earlier release.

 @param options - slot settings

 @param slot - the slot

 @returns the holder

 @throws CargoMutantsToolingError when the slot's claim cannot be judged

 @example
 ```ts
 await holderOfLockedSlot({ options, slot: 1 });
 ```
 */
async function holderOfLockedSlot({
  options,
  slot,
}: {
  readonly options: GateSlotOptions;
  readonly slot: number;
}): Promise<SlotHolder> {
  /**
   The live owner of the slot's claim, if any.
   */
  const owner = await liveOwnerOf({
    directory: options.lockDirectory,
    prefix: slotClaimPrefix(slot),
  });
  if (owner === noLiveOwner)
    return {
      kind: 'earlier-release',
      slot,
    };
  return {
    kind: 'process',
    slot,
    pid: owner.pid,
  };
}

/**
 Take the lowest free slot at once, or report who holds every slot. Nothing waits.

 @param options - slot settings

 @returns the slot taken, or the holder of each slot

 @throws CargoMutantsToolingError when a slot's claim or the earlier release's lock cannot be judged

 @example
 ```ts
 const attempt = await takeAnySlot({ options });
 ```
 */
export async function takeAnySlot({ options }: { readonly options: GateSlotOptions }): Promise<SlotTaken | SlotsFull> {
  return await tryFrom({
    options,
    slot: 1,
    holders: [],
  });
}
