/**
 One provider attempt of the virtual provider's create chain: the creating
 record, the provider call, and the ready record on success.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import {
  isProviderName,
  type ProviderName,
} from '../provider-records.ts';
import type {
  Backend,
  CreatedMachine,
} from '../types.ts';
import { processIdentityOf, } from '../end-with-process.ts';
import {
  markReady,
  newRecord,
} from './chain-records.ts';
import {
  providerLabel,
  type VirtualContext,
} from './chain-types.ts';
import type { RunCommitAttempt, } from '../run-commit/port.ts';

//region Types

/**
 The arguments one create over the chain takes.
 */
export type VirtualCreateRequest = Parameters<Backend['create']>[0];

/**
 What one provider attempt answered.
 */
export type ProviderAttempt =
  | {
    readonly kind: 'created';
    readonly made: CreatedMachine
  }
    | {
      readonly error: unknown;
      readonly kind: 'failed';
    };

//endregion Types

//region Arguments

/**
 Builds the provider create arguments an offer pinned.

 @param args - the offer's virtual create request

 @returns create arguments for one port's createMachine

 @example
 ```ts
 const create = createArgsFromOffer({ name: 'wt-e1', provisioningModel: 'SPOT', serverType: 'n4-highcpu-4', zone: 'z' });
 ```
 */
export function createArgsFromOffer(args: VirtualCreateRequest,): RunCommitAttempt['create'] {
  return {
    ...(args.vcpus === undefined ? {} : { vcpus: args.vcpus, }),
    ...(args.memoryGiB === undefined ? {} : { memoryGiB: args.memoryGiB, }),
    ...(args.diskGiB === undefined ? {} : { diskGiB: args.diskGiB, }),
    ...(args.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: args.quotaWaitSeconds, }),
    ...(args.cpuTier === undefined ? {} : { cpuTier: args.cpuTier, }),
    ...(args.location === undefined ? {} : { location: args.location, }),
    ...(args.needs === undefined ? {} : { needs: args.needs, }),
    ...(args.serverType === undefined ? {} : { serverType: args.serverType, }),
    ...(args.provisioningModel === undefined ? {} : { provisioningModel: args.provisioningModel, }),
    ...(args.awsMarket === undefined ? {} : { awsMarket: args.awsMarket, }),
    ...(args.rental === undefined ? {} : { rental: args.rental, }),
  };
}

//endregion Arguments

//region One provider attempt

/**
 Writes the creating record, calls one provider's create, and writes the ready
 record on success.

 @param ctx - virtual context

 @param provider - provider to call

 @param name - machine name without mvm's prefix

 @param args - create request

 @param rl - logger

 @returns the created machine or the failure thrown by the provider

 @example
 ```ts
 const attempt = await tryProvider({ args, ctx, name: 'dev-01', provider: 'beam', rl });
 ```
 */
export async function tryProvider({
  args,
  ctx,
  name,
  provider,
  rl,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
  readonly name: string;
  readonly provider: ProviderName;
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<ProviderAttempt> {
  /**
   Owner process identity the create named for its end, when it named one.
   */
  const ownerIdentity = (args.endWithProcess === undefined)
    ? undefined
    : await processIdentityOf({
      pid: args.endWithProcess,
      records: ctx.records,
    },);
  /**
   Record written before the provider is asked, so a crash during the call is
   recoverable.
   */
  const creating = await newRecord({
    ctx,
    ...(ownerIdentity === undefined ? {} : { identity: ownerIdentity, }),
    name,
    ...((args.forOneCommand === true) || (ownerIdentity !== undefined)
      ? { owner: 'run' as const, }
      : {}),
    provider,
    ...(args.rental === undefined ? {} : { rental: args.rental, }),
    state: 'creating',
  },);
  await ctx.records
    .writeCreating(creating,);
  /**
   What the provider create answered, or the failure it threw.
   */
  const attempt: ProviderAttempt = await (async function callProvider(): Promise<ProviderAttempt> {
    try {
      return {
        kind: 'created',
        made: await ctx.providers[provider]
          .create(args,),
      };
    }
    catch (error: unknown) {
      return {
        error,
        kind: 'failed',
      };
    }
  })();
  if (attempt.kind === 'failed')
    return attempt;
  /**
   What the provider create returned.
   */
  const {made} = attempt;
  /**
   Full name every provider than libvirt knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Provider word for the note naming the route.
   */
  const providerWord: ProviderName = ((made.provider !== undefined)
    && isProviderName(made.provider,))
    ? made.provider
    : provider;
  /**
   The record marked ready with the provider's own details.
   */
  const ready = await markReady({
    ctx,
    creating,
    ...(made.project === undefined ? {} : { project: made.project, }),
    ...(made.providerName === undefined ? {} : { providerName: made.providerName, }),
    ...((made.rental ?? args.rental) === undefined ? {} : { rental: made.rental ?? args.rental, }),
    ...(made.zone === undefined ? {} : { zone: made.zone, }),
    ...((made.providerName === undefined) && (provider !== 'libvirt')
      ? { providerName: fullName, }
      : {}),
  },);
  /**
   Human label of the provider that took the machine.
   */
  const label = providerLabel(providerWord,);
  /**
   Sentence naming the provider in the create answer.
   */
  const note = `mvm: ${fullName} was created on the ${label} provider`;
  rl.info(note,);
  return {
    kind: 'created',
    made: {
      ...made,
      notes: [
        ...(made.notes ?? []),
        note,
      ],
      ...((made.machineKind === undefined) ? {} : { machineKind: made.machineKind, }),
      provider: providerWord,
      ...(ready.providerName === undefined ? {} : { providerName: ready.providerName, }),
    },
  };
}

//endregion One provider attempt
