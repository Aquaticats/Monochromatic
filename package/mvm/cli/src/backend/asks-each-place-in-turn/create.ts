/**
 The virtual provider's create chain: validate the name, refuse a name already
 held, try this machine when the `LXO` probe admits it, and otherwise ask the
 fitting cloud offers, cheapest first (`offers-worth-their-price.ts`), until one
 answers. This machine takes the job last when only its load passed it over.

 A capacity or quota refusal moves to the next offer that draws on another quota,
 and a wait the caller allowed is spent only when no offer is left; the all-full
 notification fires only when every cloud offer refused for capacity or quota
 while this workstation also had no room.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { processIdentityOf, } from '../end-with-process.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  machineKindForNeeds,
  validateVirtualMachineNeeds,
  type MachineKind,
} from '../machine-kind.ts';
import {
  allProvidersFull,
  tellOwnerAllFull,
} from './create-all-full.ts';
import {
  adoptOrClearCreatingRecord,
  ensureNameIsFree,
  NO_ADOPTED_MACHINE,
} from './create-existing-machine.ts';
import { createOnACloudOffer, } from './create-on-a-cloud-offer.ts';
import { stepsOnThisWorkstation, } from './create-this-workstation.ts';
import {
  askOrder,
  type WorkstationStanding,
} from './creation-order.ts';
import {
  imageExclusions,
  refuseImageNoPlaceMakes,
} from './image-exclusions.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';
import {
  localOnlyReason,
  validateNameAcrossChain,
} from './chain.ts';
import {
  hostJobReason,
  tryHostPlaces,
} from './host-places.ts';
import type { VirtualContext, } from './chain-types.ts';
import { PROVIDER_NAMES, } from '../provider-record-types.ts';
import { providersWithoutDiskSize, } from '../disk-size-providers.ts';
import { noRentedPlaceIsLeftReason, } from '../rental-kind.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

export type {
  ProviderAttempt,
  VirtualCreateRequest,
} from './create-attempt.ts';

//region Create over the chain

/**
 Creates a machine through the chain: this workstation first while the `LXO`
 lines admit the job, then every fitting cloud offer, cheapest first, then this
 workstation however full it is, when it was passed over only for its load.

 @param ctx - virtual context

 @param args - create request

 @returns the created machine, naming the provider, price, region and read date

 @throws Error when the name is invalid or held, a local-only request cannot run
 locally, or every machine offer refused

 @example
 ```ts
 const made = await createOverChain({ args: { name: 'dev-01' }, ctx });
 ```
 */
export async function createOverChain({
  args,
  ctx,
}: {
  readonly args: VirtualCreateRequest;
  readonly ctx: VirtualContext;
},): Promise<CreatedMachine> {
  /**
   Requested machine name without mvm's prefix.
   */
  const { name, } = args;
  validateNameAcrossChain(name,);
  if (args.endWithProcess !== undefined) {
    await processIdentityOf({
      pid: args.endWithProcess,
      records: ctx.records,
    },);
  }
  /**
   Needs this job declared, validated.
   */
  const needs = validateVirtualMachineNeeds(args.needs ?? [],);
  /**
   Kind the job declared, before local-only requests are considered.
   */
  const declaredKind: MachineKind = machineKindForNeeds(needs,);
  /**
   Logger scoped to this create.
   */
  const rl = tagged({
    tag: createOverChain.name,
    l,
  },);
  /**
   Why this request can run only locally, or empty text.
   */
  const localOnly = await localOnlyReason({
    ...((args.image === undefined) ? {} : { image: args.image, }),
    isLocalCustomTemplate: ctx.isLocalCustomTemplate,
    ...(args.network === undefined ? {} : { network: args.network, }),
    ...(args.screen === undefined ? {} : { screen: args.screen, }),
  },);
  /**
   Machine kind this job runs on: a local-only request is one only a virtual
   machine meets.
   */
  const kind: MachineKind = (localOnly === '') ? declaredKind : 'virtual-machine';
  /**
   Image the request names, or empty text.
   */
  const image = args.image ?? '';
  /**
   Places that cannot make this image, left out before they are asked.
   */
  const exclusions = new Map([
    ...imageExclusions({
      image,
      kind,
      providers: ctx.providers,
    },),
    ...providersWithoutDiskSize({
      ...((args.diskGiB === undefined) ? {} : { diskGiB: args.diskGiB, }),
      providers: PROVIDER_NAMES,
    },),
  ],);
  refuseImageNoPlaceMakes({
    exclusions,
    image,
    kind,
    name,
  },);
  /**
   Adopted machine an earlier crashed create left, or the sentinel.
   */
  const adopted = await adoptOrClearCreatingRecord({
    ctx,
    name,
    rl,
  },);
  if (adopted !== NO_ADOPTED_MACHINE)
    return adopted;
  await ensureNameIsFree({
    ctx,
    name,
  },);
  /**
   Sentences naming why each offer refused, in the order tried.
   */
  const refusals: string[] = [];
  /**
   Those of them that are not about room, such as a bad configuration, which the
   person is told of even when the job then runs on this workstation.
   */
  const notAboutRoom: string[] = [];
  /**
   Rental kind the create asked for, or undefined when it asked for none.
   */
  const { rental, } = args;
  if ((rental !== undefined) && (localOnly !== '')) {
    throw new Error(
      `creating ${name} failed: ${noRentedPlaceIsLeftReason(rental,)}: ${localOnly}`,
    );
  }
  /**
   Why a host computer may take this job as one only it offers, or empty text.
   */
  const hostReason = hostJobReason({
    ...(args.image === undefined ? {} : { image: args.image, }),
    ...(args.screen === undefined ? {} : { screen: args.screen, }),
  },);
  if ((rental !== undefined) && (hostReason !== '')) {
    throw new Error(
      `creating ${name} failed: ${noRentedPlaceIsLeftReason(rental,)}: this job needs ${hostReason}, which only a host place offers`,
    );
  }
  /**
   Lines about the host places tried for a Windows screen job that went on to
   this workstation instead.
   */
  const hostFallbackNotes: string[] = [];
  if ((hostReason !== '') && (rental === undefined)) {
    /**
     What the host places answered for this special job.
     */
    const onHost = await tryHostPlaces({
      args: {
        ...args,
        needs,
      },
      ctx,
      reason: hostReason,
      refusals,
      rl,
    },);
    if (onHost.kind === 'made')
      return onHost.made;
    /**
     Refusals the host places gave for this special job.
     */
    const hostRefusals = onHost.refusals;
    /**
     Why no host took this special job.
     */
    const why = (hostRefusals.length === 0)
      ? 'no host place in the hosts file offers it'
      : hostRefusals
        .join('; ',);
    if (hostReason !== 'a Windows screen')
      throw new Error(`creating ${name} failed: no host could take this job, which only a host offers: ${why}`,);
    /**
     Line saying the Windows screen job goes on to this workstation.
     */
    const fallbackLine = `mvm: the job for ${name} needs a Windows screen, and no host took it (${why}), so it goes on to this workstation`;
    rl.info(fallbackLine,);
    hostFallbackNotes.push(
      ...hostRefusals,
      fallbackLine,
    );
  }
  /**
   Adds lines about host places passed over for a Windows screen job to what
   this workstation made.

   @param made - machine this workstation made

   @returns machine carrying the passed-over lines in its notes
   */
  function withHostFallbackNotes(made: CreatedMachine,): CreatedMachine {
    if (hostFallbackNotes.length === 0)
      return made;
    return {
      ...made,
      notes: [
        ...(made.notes ?? []),
        ...hostFallbackNotes,
      ],
    };
  }
  /**
   What this workstation can be asked to do for this create.
   */
  const workstation = stepsOnThisWorkstation({
    args: {
      ...args,
      needs,
    },
    ctx,
    exclusions,
    kind,
    localOnly,
    name,
    notAboutRoom,
    refusals,
    rl,
  },);
  /**
   What the local step of the needed kind answered.
   */
  const local = (rental === undefined)
    ? await workstation.beforeEveryOtherPlace()
    : {
      capacityRefusal: false,
      kind: 'continue' as const,
      passedOverForLoad: false,
    };
  if (rental !== undefined) {
    /**
     Sentence naming why this workstation is not a candidate.
     */
    const whyHere = noRentedPlaceIsLeftReason(rental,);
    rl.info(`not trying this workstation for ${name}: ${whyHere}`,);
    refusals.push(`this workstation: ${whyHere}`,);
  }
  if (local.kind === 'made')
    return workstation.madeHere(withHostFallbackNotes(local.made,),);
  /**
   Where this workstation stands for the rest of the asks: last when only its
   load passed it over, never when it cannot be asked again.
   */
  const standing: WorkstationStanding = ((rental === undefined) && local.passedOverForLoad) ? 'last' : 'never';
  /**
   Places this job is still asked of, in the order the chain asks them.
   */
  const order = askOrder({ standing, },);
  /**
   Whether this workstation is the last place asked.
   */
  const workstationLast = order.at(-1,) === 'this-workstation';
  /**
   What asking the cloud offers came to.
   */
  const clouds = await createOnACloudOffer({
    args: {
      ...args,
      needs,
    },
    ctx,
    exclusions,
    kind,
    name,
    notAboutRoom,
    refusals,
    rl,
    workstationLast,
  },);
  if (clouds.kind === 'made')
    return clouds.made;
  /**
   Kinds of their refusals, and the notes about the price lists.
   */
  const {
    kinds,
    notes,
  } = clouds;
  /**
   What the local step came to in the end: a machine passed over only for its
   load takes the job now that no other place did.
   */
  const last = ((rental === undefined) && workstationLast)
    ? await workstation.afterEveryOtherPlace()
    : local;
  if (last.kind === 'made')
    return workstation.madeHere(withHostFallbackNotes(last.made,),);
  /**
   Whether every cloud offer refused for capacity or full quota while this
   workstation also had no room.
   */
  const allFull = allProvidersFull({
    awsKinds: kinds.aws,
    beamKinds: kinds.beam,
    gcloudKinds: kinds.gcloud,
    localCapacityRefusal: last.capacityRefusal,
  },);
  if ((rental === undefined)
    && (hostReason === '')
    && allFull) {
    /**
     What the host places answered when every cloud and this workstation refused.
     */
    const onHost = await tryHostPlaces({
      args: {
        ...args,
        needs,
      },
      ctx,
      reason: 'overflow',
      refusals,
      rl,
    },);
    if (onHost.kind === 'made')
      return onHost.made;
  }
  /**
   The line written for the owner, empty unless every provider was full.
   */
  const noteLine = allFull
    ? await tellOwnerAllFull({
      ctx,
      name,
      refusals,
    },)
    : '';
  /**
   Joined named fallback notes, empty when both price lists were current.
   */
  const fallbackNote = (notes.length === 0) ? '' : ` ${notes.join(' ')}`;
  throw new Error(
    `creating ${name} failed: every machine offer refused: ${refusals.length === 0 ? 'no machine offer was available' : refusals.join('; ',)}${fallbackNote}${
      (noteLine === '') ? '' : ` ${noteLine}`
    }`,
  );
}

//endregion Create over the chain
