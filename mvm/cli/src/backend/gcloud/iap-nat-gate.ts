/**
 Making and finding the Cloud Router and public Cloud NAT pair one region needs
 for mvm's IAP route, before a machine is made there.

 The first run that picks a region with no router and public NAT on mvm's
 network makes both, named under mvm's prefix and the region, with the settings
 of a pair that already stands, says so in one line, and leaves them. Later runs
 find them. Two runs that pick the same new region at once both end well without
 a lock: the resource names are the claim, and an answer that the resource
 already exists is treated as another caller having made it. When the project's
 router quota leaves no room, the region is left out and the caller tries its
 next priced option, which must be in a region that already has a NAT.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  GCLOUD_CREATE_TIMEOUT_MS,
} from './create-limits.ts';
import {
  isNameTakenRefusal,
  isQuotaExceededRefusal,
  gcloudFailureText,
} from './failure.ts';
import type { GcloudLog, } from './machine-presence.ts';
import { natSettingsArgs, } from './nat-settings-args.ts';
import { allowAnyRegion, } from './iap-nat-gate-pass.ts';
import {
  GCLOUD_NETWORK_NAME,
  gcloudNatNameForRegion,
  gcloudRouterNameForRegion,
  listGcloudRouters,
  networkReferenceOf,
  NO_NETWORK_REFERENCE,
  readGcloudRouterQuotaLimit,
  routerHasPublicNatOnNetwork,
  type GcloudNatSettings,
  type GcloudRouterRecord,
} from './router-and-nat-records.ts';
import {
  runGcloud,
  type GcloudProject,
} from './runner.ts';
import type { GcloudNetworkRoute, } from './config.ts';

//region Constants

/**
 Default NAT settings used only when no standing public NAT pair exists to copy
 them from; the values are gcloud's defaults for its own flags, checked against
 the standing pair in the project on 2026-12-20.
 */
const FALLBACK_NAT_SETTINGS: GcloudNatSettings = {
  autoNetworkTier: 'PREMIUM',
  enableEndpointIndependentMapping: false,
  endpointTypes: ['ENDPOINT_TYPE_VM',],
  natIpAllocateOption: 'AUTO_ONLY',
  sourceSubnetworkIpRangesToNat: 'ALL_SUBNETWORKS_ALL_IP_RANGES',
  type: 'PUBLIC',
};

//endregion Constants

//region Types

/**
 What one region's network check answered.
 */
export type GcloudIapNatRegionAnswer =
  | {
    /**
     The region has a router with a public NAT on mvm's network.
     */
    readonly ok: true;
  }
    | {
      /**
       The project's router quota leaves no room for a new router.
       */
      readonly ok: false;
      readonly kind: 'quota-full';
      /**
       Router quota limit the project reports.
       */
      readonly limit: number;
      /**
       Region this check was asked for.
       */
      readonly region: string;
      /**
       Routers the project holds now.
       */
      readonly used: number;
    };

/**
 The per-create network gate that checks one region before a machine is made
 there.
 */
export type GcloudIapNatGate = {
  /**
   Makes sure the named region has a router and public NAT on mvm's network, or
   answers that the project's router quota leaves no room.
   */
  readonly ensureRegion: (region: string,) => Promise<GcloudIapNatRegionAnswer>;
  /**
   Regions whose router and public NAT pair already stood when the gate was
   built, or absent when this route needs no pair.
   */
  readonly standingPairRegions?: ReadonlySet<string>;
};

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Sentinel returned by the gate's router lookup when the region holds no mvm
 router.
 */
const NO_REGION_ROUTER: unique symbol = Symbol('NO_REGION_ROUTER: the region holds no mvm router',);

//endregion Types

//region Gate

/**
 Builds the network gate one create uses.

 @param project - project the commands run in

 @param route - network route the create uses; only `iap-nat` needs the pair

 @param rl - logger the gate reports through

 @returns the gate

 @example
 ```ts
 const gate = await createGcloudIapNatGate({ project, route: 'iap-nat', rl });
 ```
 */
export async function createGcloudIapNatGate({
  project,
  route,
  rl,
}: {
  readonly project: GcloudProject;
  readonly route: GcloudNetworkRoute;
  readonly rl: GcloudLog;
},): Promise<GcloudIapNatGate> {
  if (route !== 'iap-nat') {
    return { ensureRegion: allowAnyRegion, };
  }
  /**
   Gate state: routers read now, quota limit once read, and regions already
   reported as left out.
   */
  const state: {
    quotaLimit?: number;
    readonly reportedQuotaRegions: Set<string>;
    routers: readonly GcloudRouterRecord[];
  } = {
    reportedQuotaRegions: new Set<string>(),
    routers: await listGcloudRouters({ project, },),
  };
  /**
   Re-reads every router in the project into the gate's state.
   */
  async function refreshRouters(): Promise<void> {
    state.routers = await listGcloudRouters({ project, },);
  }
  /**
   Finds mvm's router for one region, when it stands.

   @param region - region whose router is asked

   @returns the router, or {@link NO_REGION_ROUTER}
   */
  function ourRouterIn(region: string,): GcloudRouterRecord | typeof NO_REGION_ROUTER {
    /**
     Name mvm gives the region's router.
     */
    const name = gcloudRouterNameForRegion(region,);
    /**
     Router carrying mvm's name in this region, when one does.
     */
    const found = state.routers
      .find(function sameRouter(router,) {
        return (router.name === name) && (router.region === region);
      },);
    if (found === undefined)
      return NO_REGION_ROUTER;
    return found;
  }
  /**
   Tells whether any router in one region carries a public NAT on mvm's network.

   @param region - region to inspect

   @returns whether a public NAT stands there
   */
  function regionHasPair(region: string,): boolean {
    /**
     Routers the project holds now.
     */
    const { routers, } = state;
    return routers
      .some(function sameRegion(router,) {
        return (router.region === region)
          && routerHasPublicNatOnNetwork({
            network: GCLOUD_NETWORK_NAME,
            router,
          },);
      },);
  }
  /**
   Creates the NAT on mvm's router in one region and verifies the pair stands.

   @param region - region the router stands in

   @param router - router the NAT joins

   @param settings - settings copied from the standing pair

   @returns whether this call created the NAT
   */
  async function ensureNat({
    region,
    router,
    settings,
  }: {
    readonly region: string;
    readonly router: GcloudRouterRecord;
    readonly settings: GcloudNatSettings;
  },): Promise<boolean> {
    /**
     Name mvm gives the region's NAT.
     */
    const natName = gcloudNatNameForRegion(region,);
    /**
     NAT already carrying mvm's name on this router, when one does.
     */
    const existing = router.nats
      .find(function sameNat(nat,) {
        return nat.name === natName;
      },);
    if ((existing !== undefined)
      && (existing.settings
        .type
        === 'PUBLIC'))
      return false;
    /**
     What `gcloud compute routers nats create` answered.
     */
    const answer = await runGcloud({
      args: [
        'compute',
        'routers',
        'nats',
        'create',
        natName,
        `--router=${router.name}`,
        `--region=${region}`,
        ...natSettingsArgs(settings,),
        ...project.projectArgs,
      ],
      deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
    },);
    /**
     Whether another caller created it at the same moment.
     */
    const alreadyExists = ((!answer.timedOut) && (answer.status !== 0))
      && isNameTakenRefusal(answer,);
    if ((answer.timedOut) || ((answer.status !== 0) && (!alreadyExists))) {
      throw new Error(
        `creating the Cloud NAT ${natName} on ${router.name} in ${region} failed: ${
          gcloudFailureText({
            answer,
            project: project.id,
          },)
        }`,
      );
    }
    await refreshRouters();
    /**
     Router after the NAT create, as the fresh listing reads it.
     */
    const refreshed = ourRouterIn(region,);
    if ((refreshed === NO_REGION_ROUTER)
      || (!refreshed.nats
        .some(function sameNat(nat,) {
          return (nat.name === natName)
            && (nat.settings
              .type
              === 'PUBLIC');
        },))) {
      throw new Error(
        `the Cloud NAT ${natName} on ${router.name} in ${region} was not found after its create answered; refusing to make a machine without its way out`,
      );
    }
    return !alreadyExists;
  }
  /**
   Regions whose router and public NAT pair already stands, read from the
   routers the gate read when it was built.
   */
  const standingPairRegions = new Set(
    state.routers
      .filter(function hasPair(router,) {
        return routerHasPublicNatOnNetwork({
          network: GCLOUD_NETWORK_NAME,
          router,
        },);
      },)
      .map(function regionOf(router,) {
        return router.region;
      },),
  );
  return {
    standingPairRegions,
    async ensureRegion(region: string,): Promise<GcloudIapNatRegionAnswer> {
      /**
       When this region's check began, for the timing in its creation line.
       */
      const startedAt = Date.now();
      if (regionHasPair(region,))
        return { ok: true, };
      /**
       mvm's own router in this region, when a previous or concurrent run made it.
       */
      const own = ourRouterIn(region,);
      /**
       Settings a new NAT copies from a standing public NAT pair.
       */
      const reference = networkReferenceOf({
        network: GCLOUD_NETWORK_NAME,
        routers: state.routers,
      },);
      /**
       Settings copied from the standing pair, or the fallback when none stands.
       */
      const settings = (reference === NO_NETWORK_REFERENCE)
        ? FALLBACK_NAT_SETTINGS
        : reference
          .nat
          .settings;
      if (own !== NO_REGION_ROUTER) {
        if (own.network !== GCLOUD_NETWORK_NAME) {
          throw new Error(
            `the Cloud Router ${own.name} in ${region} stands on network ${own.network}, not on ${GCLOUD_NETWORK_NAME}, so mvm cannot add its Cloud NAT to it`,
          );
        }
        /**
         Whether this call created the NAT on the existing router.
         */
        const madeNat = await ensureNat({
          region,
          router: own,
          settings,
        },);
        if (madeNat) {
          rl.info(
            `created the Cloud NAT ${gcloudNatNameForRegion(region,)} on the Cloud Router ${own.name} in ${region} for mvm's IAP route, keeping the Cloud Router and Cloud NAT (took ${String(Date.now() - startedAt,)} ms)`,
          );
        }
        return { ok: true, };
      }
      /**
       Router quota limit read from the project the first time it is needed.
       */
      const quotaLimit = state.quotaLimit ?? await readGcloudRouterQuotaLimit({ project, },);
      state.quotaLimit = quotaLimit;
      /**
       Routers the project holds now, counted against the quota.
       */
      /**
       Routers the project holds now.
       */
      const { routers, } = state;
      /**
       Number of routers counted against the quota.
       */
      const used = routers
        .length;
      if (used >= quotaLimit) {
        /**
         Regions already reported as left out.
         */
        const { reportedQuotaRegions: reported, } = state;
        if (!reported.has(region,)) {
          reported.add(region,);
          rl.info(
            `leaving out ${region}: the project's Cloud Router quota is full (${String(used,)} of ${String(quotaLimit,)} routers in use; ask Google for a higher quota), so mvm takes the cheapest option in a region that already has a Cloud NAT instead`,
          );
        }
        return {
          kind: 'quota-full',
          limit: quotaLimit,
          ok: false,
          region,
          used,
        };
      }
      /**
       Router name mvm claims in this region.
       */
      const routerName = gcloudRouterNameForRegion(region,);
      /**
       What `gcloud compute routers create` answered.
       */
      const routerAnswer = await runGcloud({
        args: [
          'compute',
          'routers',
          'create',
          routerName,
          `--network=${GCLOUD_NETWORK_NAME}`,
          `--region=${region}`,
          ...project.projectArgs,
        ],
        deadlineMs: GCLOUD_CREATE_TIMEOUT_MS,
      },);
      /**
       Whether another caller created the router at the same moment.
       */
      const routerAlreadyExists = ((!routerAnswer.timedOut) && (routerAnswer.status !== 0))
        && isNameTakenRefusal(routerAnswer,);
      if ((!routerAnswer.timedOut) && (routerAnswer.status !== 0)
        && isQuotaExceededRefusal(routerAnswer,)) {
        /**
         Regions already reported as left out.
         */
        const { reportedQuotaRegions: reported, } = state;
        if (!reported.has(region,)) {
          reported.add(region,);
          rl.info(
            `leaving out ${region}: the project's Cloud Router quota is full (${String(used,)} routers in use against a limit of ${String(quotaLimit,)}; ask Google for a higher quota), so mvm takes the cheapest option in a region that already has a Cloud NAT instead`,
          );
        }
        return {
          kind: 'quota-full',
          limit: quotaLimit,
          ok: false,
          region,
          used,
        };
      }
      if (routerAnswer.timedOut
        || ((routerAnswer.status !== 0) && (!routerAlreadyExists))) {
        throw new Error(
          `creating the Cloud Router ${routerName} in ${region} failed: ${
            gcloudFailureText({
              answer: routerAnswer,
              project: project.id,
            },)
          }`,
        );
      }
      await refreshRouters();
      /**
       Router after the create, as the fresh listing reads it.
       */
      const createdRouter = ourRouterIn(region,);
      if (createdRouter === NO_REGION_ROUTER) {
        throw new Error(
          `the Cloud Router ${routerName} in ${region} was not found after its create answered; refusing to make a machine without its way out`,
        );
      }
      if (createdRouter.network !== GCLOUD_NETWORK_NAME) {
        throw new Error(
          `the Cloud Router ${routerName} in ${region} stands on network ${createdRouter.network}, not on ${GCLOUD_NETWORK_NAME}`,
        );
      }
      /**
       Whether this call created the NAT.
       */
      const madeNat = await ensureNat({
        region,
        router: createdRouter,
        settings,
      },);
      if ((!routerAlreadyExists) || madeNat) {
        rl.info(
          `created the Cloud Router ${routerName} and Cloud NAT ${gcloudNatNameForRegion(region,)} in ${region} for mvm's IAP route, keeping both (took ${String(Date.now() - startedAt,)} ms)`,
        );
      }
      return { ok: true, };
    },
  };
}

//endregion Gate
