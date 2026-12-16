/**
 Library API for the mvm ephemeral VM manager.
 
 VM lifecycle ({@link create}, {@link clone}, {@link destroy},
 {@link destroyAll}, {@link list}, {@link update}), command execution
 ({@link exec}, {@link run}), file transfer ({@link pushFile}, {@link pullFile}),
 image registry, and per-VM metadata, plus the backend registry
 ({@link selectBackend}, {@link resolveBackendKind}, {@link BACKENDS})
 selecting the libvirt or Hetzner backend.
 The `mvm` executable lives in `./cli.ts`.
 
 @module
 */

export * from './agent-command.ts';
/**
 Hetzner API paging and action reads, exposed for built-artifact verification.

 @internal
 */
export {
  fetchAllPages,
  POLL_INTERVAL_MS,
  readAction,
  waitForAction,
} from './backend/hetzner/api.ts';
/**
 The wait that ends an accepted delete, exposed for built-artifact verification.

 @internal
 */
export {
  deleteActionsTimeoutMessage,
  waitForDeleteActions,
  type DeletedServer,
  type UnfinishedDelete,
} from './backend/hetzner/delete-wait.ts';
/**
 Hetzner resource calls, exposed for built-artifact verification.

 @internal
 */
export {
  createServer,
  deleteServer,
  getMvmServerByName,
} from './backend/hetzner/api-resources.ts';
/**
 Hetzner configuration readers, exposed for built-artifact verification.

 @internal
 */
export {
  DATA_DIR_ENV,
  hetznerDataDir,
  requireToken,
  resolveLocations,
  serverTypeOverride,
  validateHetznerName,
} from './backend/hetzner/config.ts';
/**
 Hetzner image resolution, exposed for built-artifact verification.

 @internal
 */
export { resolveHetznerImage, } from './backend/hetzner/images.ts';
/**
 Hetzner creation with location fallback, exposed for built-artifact verification.

 @internal
 */
export { createWithFallback, } from './backend/hetzner/lifecycle.ts';
/**
 Hetzner clone through a snapshot, exposed for built-artifact verification.

 @internal
 */
export { hetznerClone, } from './backend/hetzner/lifecycle.ts';
/**
 Hetzner server-type selection, exposed for built-artifact verification.

 @internal
 */
export {
  cheapestType,
  chooseServerTypeName,
  NOT_SIZED,
  resolveCheapestServerType,
  resolveServerType,
  type ChosenServerType,
} from './backend/hetzner/server-types.ts';
/**
 The line a Hetzner create prints about the machine it takes, exposed for
 built-artifact verification.

 @internal
 */
export {
  describeChosenMachine,
  describeChosenSize,
} from './backend/hetzner/size-line.ts';
/**
 The Hetzner server-type rules a size request is judged by, exposed for
 built-artifact verification.

 @internal
 */
export {
  refusalFor,
  typesThatFit,
} from './backend/hetzner/server-type-fit.ts';
/**
 The Hetzner hourly price read, exposed for built-artifact verification.

 @internal
 */
export {
  hourlyPriceOfType,
  NOT_OFFERED,
  priceCurrency,
} from './backend/hetzner/server-type-price.ts';
/**
 The words a Hetzner server type is described in, exposed for built-artifact
 verification.

 @internal
 */
export {
  describeServerType,
  describeTypeHour,
  orderServerTypes,
} from './backend/hetzner/server-type-words.ts';
/**
 The Hetzner size listing, exposed for built-artifact verification.

 @internal
 */
export { hetznerSizes, } from './backend/hetzner/sizes.ts';
/**
 The account's pricing header, exposed for built-artifact verification.

 @internal
 */
export { getPricing, } from './backend/hetzner/api-resources.ts';
export type { HetznerAction, } from './backend/hetzner/types.ts';
export type { HetznerPricing, } from './backend/hetzner/types.ts';
export type { HetznerServerType, } from './backend/hetzner/types.ts';
/**
 Hetzner SSH and scp argument builders, exposed for built-artifact verification.

 @internal
 */
export {
  scpPullArgs,
  scpPushArgs,
  sshBaseOpts,
  sshExecArgs,
} from './backend/hetzner/ssh.ts';
/**
 OVHcloud's signed request and its resource calls, exposed for built-artifact
 verification: the blocks live in the module named here, which this entry
 re-exports because the blocks' own doc and the names it holds belong together and
 this file is at its `eslint/max-lines` budget.

 @internal
 */
export * from './backend/ovh/request-and-resource-calls-for-built-artifact-verification.ts';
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
} from './backend/ovh/config.ts';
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
} from './backend/ovh/catalog-prices.ts';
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
} from './backend/ovh/flavors-a-request-may-use.ts';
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
} from './backend/ovh/flavors.ts';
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
} from './backend/ovh/size-words.ts';
export type { FlexTwin, } from './backend/ovh/flavors-a-request-may-use.ts';
/**
 The shape every size listing shares, exposed for built-artifact verification.

 @internal
 */
export {
  LISTED_SIZES,
  NOT_TAKEN_MARK,
  TAKEN_MARK,
} from './backend/sizes-listing.ts';
/**
 The local guest's allocation, exposed for built-artifact verification.

 @internal
 */
export {
  describeGuestAllocation,
  guestAllocation,
  guestOfImage,
  type GuestAllocation,
} from './guest-allocation.ts';
/**
 The local backend's size listing, exposed for built-artifact verification.

 @internal
 */
export { sizes, } from './sizes.ts';
/**
 The families mvm may pick a machine size from, exposed for built-artifact
 verification.

 @internal
 */
export {
  flavorFamilyOf,
  isKeptFlavor,
  KEPT_FLAVOR_FAMILIES,
} from './backend/ovh/flavor-families.ts';
/**
 OVHcloud image selection, exposed for built-artifact verification.

 @internal
 */
export {
  normalizeImageName,
  resolveImage,
  selectImage,
} from './backend/ovh/images.ts';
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
} from './backend/ovh/instances.ts';
/**
 The wait that ends an accepted delete, exposed for built-artifact verification.

 @internal
 */
export {
  destructionTimeoutMessage,
  waitUntilDeleted,
  type DeletedInstance,
  type StandingMachine,
} from './backend/ovh/delete-wait.ts';
/**
 OVHcloud lifecycle operations, exposed for built-artifact verification.

 @internal
 */
export {
  ovhDestroy,
  ovhDestroyAll,
  ovhList,
} from './backend/ovh/destroy-and-list.ts';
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
} from './backend/ovh/destroy-target.ts';
export { ovhLeftovers, } from './backend/ovh/leftover-folders.ts';
export {
  ovhClone,
  ovhCreate,
  ovhSizes,
} from './backend/ovh/lifecycle.ts';
/**
 The size a clone makes when it picks one, exposed for built-artifact
 verification.

 @internal
 */
export { flavorMeetingFloors, } from './backend/ovh/clone-size.ts';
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
} from './backend/ovh/create-plan.ts';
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
} from './backend/ovh/room.ts';
export { quotaRefusal, } from './backend/ovh/quota-refusal.ts';
/**
 Removing what a failed create or clone made, exposed for built-artifact
 verification.

 @internal
 */
export {
  failedProvisionError,
  safeDeleteSnapshot,
  safeDeleteUploadedKey,
} from './backend/ovh/discarding.ts';
/**
 OVHcloud exec and file transfer, exposed for built-artifact verification.

 @internal
 */
export {
  ovhExec,
  ovhRun,
} from './backend/ovh/exec.ts';
/**
 OVHcloud region selection, exposed for built-artifact verification.

 @internal
 */
export {
  listDefaultRegions,
  orderRegions,
  resolveRegions,
  selectDefaultRegions,
} from './backend/ovh/regions.ts';
/**
 OVHcloud API models, copied from the provider's schema and exposed for
 built-artifact verification.

 @internal
 */
export { INSTANCE_DELETING_STATUS, } from './backend/ovh/types.ts';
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
} from './backend/ovh/types.ts';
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
} from './backend/ovh/ssh.ts';
export * from './backend/beam/exports-for-built-artifact-verification.ts';
export * from './backend/registry.ts';
export * from './backend/size-request.ts';
/**
 The backend-neutral ephemeral run helper, exposed for built-artifact
 verification with a recording stand-in for its backend operations.

 @internal
 */
export {
  ephemeralRun,
  type EphemeralOps,
} from './backend/ephemeral-run.ts';
/**
 Hetzner exec and ephemeral run, exposed for built-artifact verification.

 @internal
 */
export { hetznerRun, } from './backend/hetzner/exec.ts';
export type {
  Backend,
  BackendKind,
  BackendMeta,
  CreatedMachine,
  DestroyReading,
  DestroyTarget,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from './backend/types.ts';
export * from './branch-scan-additions.ts';
export * from './branch-scan-addresses.ts';
export * from './branch-scan-characters.ts';
export * from './branch-scan-identifiers.ts';
export * from './branch-scan-kept-listings-on-main.ts';
export * from './branch-scan-kept-listings.ts';
export * from './branch-scan-keys.ts';
export * from './branch-scan-live-listing.ts';
export * from './branch-scan-live-names.ts';
export * from './branch-scan-main.ts';
export * from './branch-scan-projects-and-accounts.ts';
export * from './branch-scan-report.ts';
export * from './branch-scan-tree.ts';
export * from './branch-scan-what-a-branch-adds.ts';
export * from './branch-scan.ts';
export * from './clone.ts';
/**
 The cloud-init user-data generators and the guest agent drop-in path, exposed
 for built-artifact verification.

 @internal
 */
export {
  createSeedIso,
  templateUserData,
} from './cloud-init.ts';
/**
 The systemd drop-in paths mvm writes for the guest agent, exposed for
 built-artifact verification.

 @internal
 */
export {
  GUEST_AGENT_COMMAND_OOM_DROP_IN_PATH,
  GUEST_AGENT_DROP_IN_PATH,
} from './cloud-init-init-systems.ts';
/**
 The session daemon's unit name and idle limit, exposed for built-artifact
 verification.

 @internal
 */
export {
  DEFAULT_MEMORY_MIB,
  DEFAULT_VCPUS,
  MEBIBYTES_PER_GIBIBYTE,
  SESSION_DAEMON_IDLE_TIMEOUT_SECONDS,
  SESSION_DAEMON_UNIT,
} from './config.ts';
export * from './create.ts';
export * from './destroy.ts';
/**
 The libvirt domain definition generator, exposed for built-artifact
 verification.

 @internal
 */
export { domainXml, } from './domain-xml.ts';
export * from './exec.ts';
export * from './file-transfer-route.ts';
export * from './file-transfer.ts';
/**
 Download progress display, exposed for built-artifact verification of the
 poller's end when a stream fails.

 @internal
 */
export { writeWithProgress, } from './download-progress.ts';
/**
 The folder a scan's Git reads run in, found from the folder the scan was started in
 without asking Git, exposed for built-artifact verification.

 @internal
 */
export * from './folder-git-reads-run-in.ts';
export * from './guest-exec-errors.ts';
export * from './guest-exec.ts';
export * from './guest-file-retry.ts';
export * from './guest-file-transfer.ts';
/**
 The ISO 9660 writer used for cloud-init seed images, exposed for
 built-artifact verification.

 @internal
 */
export { createIso, } from './iso9660.ts';
export * from './libvirt-errors.ts';
export * from './libvirt-tools.ts';
export * from './list.ts';
export * from './listing-states.ts';
export * from './machines-of-round.ts';
export * from './meta.ts';
export * from './meta-errors.ts';
export * from './network-mode.ts';
/**
 The move of the images an earlier mvm left in the data folder into the account's
 cache folder, exposed for built-artifact verification.

 @internal
 */
export * from './move-images-into-the-cache-folder.ts';
/**
 What a Flatpak running libvirt and QEMU can see of the images folder, exposed for
 built-artifact verification.

 @internal
 */
export * from './flatpak-image-access.ts';
/**
 The XDG cache folder rule, exposed for built-artifact verification.

 @internal
 */
export { userCacheHome, } from './user-cache-home.ts';
/**
 The existence probe, exposed for built-artifact verification.

 @internal
 */
export * from './path-exists.ts';
export * from './registry.ts';
export * from './run.ts';
export * from './session-daemon.ts';
export * from './session-daemon-fallback.ts';
export * from './session-daemon-memory.ts';
export * from './session-daemon-question.ts';
/**
 The retry of a start the unit name refuses, and the constants it schedules by,
 exposed for built-artifact verification: its own clock is handed in, so a case
 runs the policy on a clock it controls.

 @internal
 */
export * from './session-daemon-retry.ts';
export * from './spawn-errors.ts';
/**
 Host command runner, exposed for built-artifact verification.

 @internal
 */
export { spawn, } from './spawn.ts';
/**
 The definition each template bake writes for the machine that bakes it, exposed for
 built-artifact verification: each builder takes the bake's own arguments and no network
 word, so a test of what a bake defines runs no machine.

 @internal
 */
export * from './template-definition.ts';
/**
 The image downloads and the template cache, exposed for built-artifact
 verification.

 @internal
 */
export {
  ensureImage,
  ensureMiseWindows,
  ensureWinFsp,
} from './image.ts';
export { ensureTemplate, } from './template.ts';
export { ensureLinuxTemplate, } from './template-linux.ts';
/**
 The VirtioFS installer a Windows bake runs in its guest, exposed for
 built-artifact verification.

 @internal
 */
export { installVirtioFs, } from './template-windows.ts';
export * from './update.ts';
/**
 Guest agent readiness and shutdown waits, exposed for built-artifact verification.

 @internal
 */
export * from './vm-sizes.ts';
export * from './virsh-wait.ts';
/**
 The virsh wrapper, exposed for built-artifact verification.

 @internal
 */
export {
  virsh,
  VIRSH_DEADLINE_MS,
} from './virsh.ts';
