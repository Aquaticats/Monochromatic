/**
 The local, Beam, Google Cloud virtual provider.

 The backend named `auto` tries this machine's libvirt first when
 the `LXO` probe admits the work and the request is one a local guest can run,
 then Beam with a zero quota wait, then Google Cloud with the caller's quota
 wait. It records which provider made each machine and routes every follow-up
 call through that record, sweeping all three providers on destroy and cleanup.

 @module
 */

import type { Backend, } from '../types.ts';
import { sayingEachZoneOnce, } from '../gcloud/zone-failures.ts';
import {
  createContext,
  type AsksEachPlaceInTurnDeps,
} from './chain.ts';
import { runCommitOverChain, } from './run-commit-chain.ts';
import { createOverChain, } from './create.ts';
import {
  cloneOverChain,
  destroyAllOverChain,
  destroyOverChain,
  execOverChain,
  leftoversOverChain,
  listOverChain,
  pullOverChain,
  pushOverChain,
  runOverChain,
  screenshotOverChain,
  shellOverChain,
  sizesOverChain,
  updateOverChain,
} from './operations.ts';

/**
 Builds the virtual backend over injected or default providers, records and
 probes.

 @param deps - provider stand-ins, record store, probes and notification seams

 @returns the backend

 @example
 ```ts
 const backend = createAsksEachPlaceInTurnBackend({ providers: standIns });
 await backend.create({ name: 'dev-01' });
 ```
 */
export function createAsksEachPlaceInTurnBackend(deps: AsksEachPlaceInTurnDeps = {},): Backend {
  /**
   Resolved dependencies every operation reads.
   */
  const ctx = createContext(deps,);
  /**
   The assembled backend, whose run operation hands its own operations to the
   shared ephemeral-run helper.
   */
  const backend: Backend = {
    clone: async function clone(args,): Promise<void> {
      // A clone and a create read several listings, so a zone that did not answer is said once across them.
      await sayingEachZoneOnce(async function cloneOnce(): Promise<void> {
        await cloneOverChain({
          args,
          ctx,
        },);
      },);
    },
    create: async function create(args,) {
      return await sayingEachZoneOnce(async function createOnce() {
        return await createOverChain({
          args,
          ctx,
        },);
      },);
    },
    destroy: async function destroy(args,): Promise<void> {
      await destroyOverChain({
        ctx,
        target: args,
      },);
    },
    destroyAll: async function destroyAll(): Promise<void> {
      await destroyAllOverChain({ ctx, },);
    },
    exec: async function exec(args,) {
      return await execOverChain({
        args,
        ctx,
      },);
    },
    leftovers: async function leftovers() {
      return await leftoversOverChain({ ctx, },);
    },
    list: async function list() {
      return await listOverChain({ ctx, },);
    },
    pullFile: async function pullFile(args,) {
      return await pullOverChain({
        args,
        ctx,
      },);
    },
    pushFile: async function pushFile(args,) {
      return await pushOverChain({
        args,
        ctx,
      },);
    },
    run: function run(args,) {
      return runOverChain({
        args,
        backend,
        ctx,
      },);
    },
    screenshot: async function screenshot(args,) {
      return await screenshotOverChain({
        args,
        ctx,
      },);
    },
    runCommit: async function runCommit(args,) {
      /**
       Outcome the core answered, naming the provider that ran.
       */
      const outcome = await runCommitOverChain({
        args,
        ctx,
      },);
      return {
        exitCode: outcome.exitCode,
        machineGone: outcome.machineGone,
      };
    },
    shell: async function shell(args,): Promise<void> {
      await shellOverChain({
        args,
        ctx,
      },);
    },
    sizes: async function sizes(args,) {
      return await sizesOverChain({
        args,
        ctx,
      },);
    },
    update: async function update(): Promise<void> {
      await updateOverChain({ ctx, },);
    },
  };
  return backend;
}

/**
 The registered virtual backend, assembled from the real providers.

 @example
 ```ts
 await asksEachPlaceInTurnBackend.list();
 ```
 */
export const asksEachPlaceInTurnBackend: Backend = createAsksEachPlaceInTurnBackend();

export type {
  ChainProviders,
  AsksEachPlaceInTurnDeps,
  OwnerNotice,
  ProviderListing,
  VirtualContext,
} from './chain.ts';
export {
  attemptMayStandSentence,
  createContext,
  discardFailedAttempt,
  isLocalCapacityFailure,
  isoWithOffset,
  listAllProviders,
  listProvider,
  listingFailuresSentence,
  localOnlyReason,
  markReady,
  matchesOfName,
  newRecord,
  providerLabel,
  routeFollowUp,
  thresholdRefusalReason,
  validateNameAcrossChain,
  withGcloudPlacement,
} from './chain.ts';
export {
  createOverChain,
  type VirtualCreateRequest,
} from './create.ts';
export {
  askOrder,
  describeAskOrder,
  type AskPlace,
  type WorkstationStanding,
} from './creation-order.ts';
export {
  localPriceLine,
  offerPriceLine,
} from './create-offer-lines.ts';
export {
  AUTO_HOST_BOUND_MS,
  hostJobReason,
  tryHostPlaces,
  type HostPlace,
  type HostPlaceReason,
  type HostPlaces,
  type HostPlacesAnswer,
} from './host-places.ts';
export {
  defaultHostPlaces,
  hostPlacesOfChain,
} from './host-places-default.ts';
export { machineNameOfHost, } from './host-places-facts.ts';
export {
  imageExclusions,
  type ImageExclusions,
} from './image-exclusions.ts';
export {
  planCloudOffers,
  type CloudOffer,
  type CloudOfferPlan,
} from './create-offers.ts';
export {
  offersWorthTheirPrice,
  type OfferWithAPrice,
} from '../offers-worth-their-price.ts';
export {
  providersWithoutTheNeed,
  refuseANeedTheProviderLacks,
} from '../which-providers-meet-a-need.ts';
export { keepingNoNewTemplate, } from '../run-commit/port-that-keeps-no-new-template.ts';
export {
  allProvidersFullBody,
  notifyOwnerAllFull,
  OWNER_NOTIFICATION_TITLE,
  type OwnerNotificationOutcome,
} from './notify-owner.ts';
export {
  cloneOverChain,
  destroyAllOverChain,
  destroyOverChain,
  execOverChain,
  leftoversOverChain,
  listOverChain,
  pullOverChain,
  pushOverChain,
  runOverChain,
  screenshotOverChain,
  shellOverChain,
  sizesOverChain,
  updateOverChain,
} from './operations.ts';
export { placesTooOldForTheBuildTools, } from './run-commit-places-too-old-for-the-build-tools.ts';
export { runCommitOverChain, } from './run-commit-chain.ts';
export type { VirtualRunCommitArgs, } from './run-commit-chain-arguments.ts';
export {
  defaultRunCommitPorts,
  RUN_COMMIT_PODMAN_IMAGE,
} from './run-commit-ports.ts';

export { gcloudOfferArgs, } from './create-offer-args.ts';
