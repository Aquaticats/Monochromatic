/**
 OVHcloud configuration, pricing, sizing, lifecycle and API exports of the
 package entry, exposed for built-artifact verification.

 These blocks lived in `src/index.ts` until it reached its `eslint/max-lines`
 budget; keeping the OVHcloud exports together here leaves the package entry
 with room for the rest of the API.

 @module
 */

/**
 OVHcloud's signed request and its resource calls, exposed for built-artifact
 verification: the blocks live in the module named here, which this entry
 re-exports because the blocks' own doc and the names it holds belong together.

 @internal
 */
export * from './request-and-resource-calls-for-built-artifact-verification.ts';
/**
 OVHcloud configuration readers, exposed for built-artifact verification.

 @internal
 */
export {
  DEFAULT_ENDPOINT,
  envRegions,
  flavorOverride,
  isEndpointName,
  ovhDataDir,
  parseRegions,
  requireCredentials,
  resolveEndpointRoot,
  scpCommand,
  sshCommand,
  validateOvhName,
} from './config.ts';
/**
 The hourly price read from OVHcloud's public catalogue, exposed for
 built-artifact verification.

 @internal
 */
export {
  ADDRESS_PLAN_CODE,
  addressPriceOf,
  currencyOf,
  hourlyPriceOf,
  NO_PRICE,
  planHourOf,
  PRICE_CATALOG_PATH,
  PRICE_UNITS_PER_CURRENCY_UNIT,
  priceIndexOf,
  readPriceIndex,
  subsidiaryOf,
  type OvhPlanHour,
} from './catalog-prices.ts';
/**
 OVHcloud flavor selection, exposed for built-artifact verification.

 @internal
 */
export {
  flavorsThatFit,
  flexTwinOf,
  hourlyPriceFor,
  largestFlavor,
  orderFlavors,
  sizeTaken,
  type PriceChoice,
  type TakenSize,
} from './flavors-a-request-may-use.ts';
/**
 What a region's list answers a create with, exposed for built-artifact
 verification.

 @internal
 */
export {
  nearestSizes,
  NoFlavorInStockError,
  resolveFlavor,
  resolveFlavorsThatFit,
  selectFlavor,
} from './flavors.ts';
/**
 The words an OVHcloud size is described in, exposed for built-artifact
 verification.

 @internal
 */
export {
  describeFlavor,
  describeHourlyPrice,
  describeMachine,
  describeMachineHolding,
  describeSize,
  describeTwinClause,
  flexibleTwinName,
  NO_FLAVOR,
} from './size-words.ts';
export type { FlexTwin, } from './flavors-a-request-may-use.ts';
/**
 The families mvm may pick a machine size from, exposed for built-artifact
 verification.

 @internal
 */
export {
  flavorFamilyOf,
  isKeptFlavor,
  KEPT_FLAVOR_FAMILIES,
} from './flavor-families.ts';
/**
 OVHcloud image selection, exposed for built-artifact verification.

 @internal
 */
export {
  normalizeImageName,
  selectImage,
} from './images.ts';
/**
 OVHcloud instance reading and waiting, exposed for built-artifact verification.

 @internal
 */
export {
  assertNameIsFree,
  assertNotDeleting,
  findMvmInstance,
  instanceImageUser,
  instanceLoginUser,
  listMvmInstances,
  mvmInstances,
  mvmNamedIn,
  nameHeldMessage,
  publicIpv4,
  runningTimeoutMessage,
  snapshotTimeoutMessage,
  waitForSnapshotReady,
  waitUntilRunning,
} from './instances.ts';
/**
 The wait that ends an accepted delete, exposed for built-artifact verification.

 @internal
 */
export {
  destructionTimeoutMessage,
  waitUntilDeleted,
  type DeletedInstance,
  type StandingMachine,
} from './delete-wait.ts';
/**
 OVHcloud lifecycle operations, exposed for built-artifact verification.

 @internal
 */
export {
  ovhDestroy,
  ovhDestroyAll,
  ovhList,
} from './destroy-and-list.ts';
/**
 Which machines an OVHcloud destroy ends, read from the one word it was given,
 exposed for built-artifact verification.

 @internal
 */
export {
  bothReadingsMessage,
  noMachineWithIdentifierMessage,
  ovhDestroyTarget,
  type OvhDestroyTarget,
} from './destroy-target.ts';
export { ovhLeftovers, } from './leftover-folders.ts';
export {
  ovhClone,
  ovhCreate,
  ovhSizes,
} from './lifecycle.ts';
/**
 The size a clone makes when it picks one, exposed for built-artifact
 verification.

 @internal
 */
export { flavorMeetingFloors, } from './clone-size.ts';
/**
 The plan a create on OVHcloud reads before it makes anything, exposed for
 built-artifact verification.

 @internal
 */
export {
  describeCandidate,
  describePlannedMachine,
  noRegionCanGiveMessage,
  planOfStep,
  planOvhCreate,
  refusedRegionLine,
  walkCreateRegions,
  type CreateKind,
  type OvhCreateCandidate,
  type OvhCreatePlan,
  type OvhCreateResolution,
  type OvhRegionStep,
} from './create-plan.ts';
/**
 Whether a region's quota can hold a machine, and whether a create's refusal was
 the provider's quota, exposed for built-artifact verification.

 @internal
 */
export {
  roomFor,
  roomsByRegion,
  type RoomNumber,
  type RoomVerdict,
} from './room.ts';
export { quotaRefusal, } from './quota-refusal.ts';
/**
 Removing what a failed create or clone made, exposed for built-artifact
 verification.

 @internal
 */
export {
  failedProvisionError,
  safeDeleteSnapshot,
  safeDeleteUploadedKey,
} from './discarding.ts';
/**
 OVHcloud exec and file transfer, exposed for built-artifact verification.

 @internal
 */
export {
  ovhExec,
  ovhRun,
} from './exec.ts';
/**
 OVHcloud region selection, exposed for built-artifact verification.

 @internal
 */
export {
  listDefaultRegions,
  orderRegions,
  resolveRegions,
  selectDefaultRegions,
} from './regions.ts';
/**
 OVHcloud API models, copied from the provider's schema and exposed for
 built-artifact verification.

 @internal
 */
export { INSTANCE_DELETING_STATUS, } from './types.ts';
export type {
  OvhFailureBody,
  OvhFlavor,
  OvhImage,
  OvhInstance,
  OvhInstanceQuota,
  OvhIpAddress,
  OvhInstanceState,
  OvhQuotas,
  OvhRegion,
  OvhRegionService,
  OvhRegionServiceStatus,
  OvhRegionStatus,
  OvhSshKey,
  OvhSshKeyDetail,
} from './types.ts';
/**
 OVHcloud SSH and scp argument builders, exposed for built-artifact verification.

 @internal
 */
export {
  ovhConnectionTarget,
  ovhScpPullArgs,
  ovhScpPushArgs,
  ovhSshBaseOpts,
  ovhSshExecArgs,
} from './ssh.ts';
