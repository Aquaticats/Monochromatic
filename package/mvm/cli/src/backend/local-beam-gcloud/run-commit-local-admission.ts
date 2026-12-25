/**
 Whether this workstation takes one `run-commit` job, and whether before every
 other place or only after them.

 @module
 */

import type { MachineKind, } from '../machine-kind.ts';
import { localRefusalReason, } from './chain.ts';
import type { VirtualContext, } from './chain-types.ts';
import { jobAsk, } from './job-ask.ts';

//region Admission

/**
 When this workstation is asked for one job: never, because it cannot run it;
 first; or last, because its load passed it over.
 */
export type LocalAdmission =
  | {
    readonly order: 'never';
    readonly reason: string;
  }
    | { readonly order: 'first'; }
    | {
      readonly order: 'last';
      readonly reason: string;
    };

/**
 Asks the toolchain whether this workstation can run the job, and the readings
 whether it takes it before the other places.

 @param ctx - virtual context

 @param kind - kind of machine the job runs on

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
  kind,
  memoryGiB,
  vcpus,
}: {
  readonly ctx: VirtualContext;
  readonly kind: MachineKind;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): Promise<LocalAdmission> {
  /**
   Toolchain answer of this kind's local route.
   */
  const toolchain = (kind === 'container')
    ? await ctx.containerToolchain()
    : await ctx.toolchain();
  if (!toolchain.usable) {
    return {
      order: 'never',
      reason: toolchain.reason,
    };
  }
  /**
   This machine's readings at the moment of the run.
   */
  const probe = await ctx.probeResources();
  ctx.logReadings(probe,);
  /**
   Why the machine is passed over, or empty text.
   */
  const reason = localRefusalReason({
    ask: jobAsk({
      kind,
      ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
      ...((vcpus === undefined) ? {} : { vcpus, }),
    },),
    probe,
  },);
  return (reason === '')
    ? { order: 'first', }
    : {
      order: 'last',
      reason,
    };
}

//endregion Admission
