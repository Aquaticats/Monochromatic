/**
 Whether this workstation is asked for one job at all, and if it is, before
 every other place or only after them.

 `create`, `run-commit` and `sizes` all read this answer, so the place order one
 command states is the order the others follow.

 @module
 */

import type { MachineKind, } from '../machine-kind.ts';
import { localRefusalReason, } from './chain.ts';
import type { VirtualContext, } from './chain-types.ts';
import type { ImageExclusions, } from './image-exclusions.ts';
import { jobAsk, } from './job-ask.ts';

//region Admission

/**
 When this workstation is asked for one job: never, because it cannot run it;
 first; or last, because its load passed it over.
 */
export type LocalAdmission =
  | {
    /**
     Why this workstation is not asked, in words a person reads.
     */
    readonly order: 'never';
    readonly reason: string;
    /**
     Whether the size asked for left this workstation out.
     */
    readonly sizeAsked?: true;
  }
    | {
      readonly order: 'first';
      /**
       Why this machine's load would pass it over, or empty text.
       */
      readonly loadRefusal: string;
    }
    | {
      readonly order: 'last';
      readonly reason: string;
    };

/**
 Asks whether this workstation's route for this kind of job can run it, and the
 readings whether it takes it before the other places.

 @param ctx - virtual context

 @param kind - kind of machine the job runs on

 @param exclusions - places that cannot make the request's image

 @param image - image the caller named, when one

 @param memoryGiB - memory the caller wrote, when any

 @param vcpus - processors the caller wrote, when any

 @returns when this workstation is asked, with why it is not asked first

 @example
 ```ts
 const admission = await admitThisWorkstation({ ctx, kind: 'container' });
 ```
 */
export async function admitThisWorkstation({
  ctx,
  exclusions,
  image,
  kind,
  memoryGiB,
  vcpus,
}: {
  readonly ctx: VirtualContext;
  readonly exclusions?: ImageExclusions;
  readonly image?: string;
  readonly kind: MachineKind;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): Promise<LocalAdmission> {
  /**
   This workstation's route for this kind of job.
   */
  const localPlace = (kind === 'container') ? 'podman' : 'libvirt';
  /**
   Why this route cannot make the image, when it cannot.
   */
  const leftOut = exclusions?.get(localPlace,);
  if (leftOut !== undefined) {
    return {
      order: 'never',
      reason: leftOut,
    };
  }
  /**
   Toolchain answer of this kind's local route.
   */
  const toolchain = (kind === 'container')
    ? await ctx.containerToolchain()
    : await ctx.toolchain();
  if (!toolchain.usable) {
    return {
      order: 'never',
      reason: (kind === 'container')
        ? `local container route cannot run: ${toolchain.reason}`
        : `local backend cannot run: ${toolchain.reason}`,
    };
  }
  /**
   This machine's readings at the moment of the ask.
   */
  const probe = await ctx.probeResources();
  ctx.logReadings(probe,);
  /**
   Why the machine is passed over, or empty text.
   */
  const reason = localRefusalReason({
    ask: jobAsk({
      ...((image === undefined) ? {} : { image, }),
      kind,
      ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
      ...((vcpus === undefined) ? {} : { vcpus, }),
    },),
    probe,
  },);
  return (reason === '')
    ? {
      loadRefusal: '',
      order: 'first',
    }
    : {
      order: 'last',
      reason,
    };
}

//endregion Admission
