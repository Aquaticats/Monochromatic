/**
 Google Cloud configuration, record reading, failure words and listing helpers
 re-exported for tests that read the built entry rather than the sources.

 @module
 */

/**
 Google Cloud configuration, naming and pinned price table, exposed for
 built-artifact verification.

 @internal
 */
export {
  bootDiskTypeForMachineType,
  DEFAULT_NETWORK_ROUTE,
  DELETE_TIMEOUT_MS,
  DESTROY_POLL_ENV as GCLOUD_DESTROY_POLL_ENV,
  DESTROY_POLL_MS as GCLOUD_DESTROY_POLL_MS,
  DESTROY_TIMEOUT_MS as GCLOUD_DESTROY_TIMEOUT_MS,
  gcloudDestroyPollMs,
  GCLOUD_BOOT_DISK_SIZE_GB,
  GCLOUD_COMMAND_ENV,
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  GCLOUD_DEFAULT_IMAGE_PROJECT,
  GCLOUD_GUEST_ACCOUNT,
  GCLOUD_MACHINE_TYPE_ENV,
  GCLOUD_NETWORK_ENV,
  GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
  GCLOUD_PROJECT_ENV,
  GCLOUD_ZONES_ENV,
  gcloudCommand,
  gcloudMachineTypeOverride,
  gcloudNetworkRoute,
  gcloudProjectOverride,
  gcloudZonesOverride,
  LIST_TIMEOUT_MS,
  MACHINE_TYPES_LIST_TIMEOUT_MS,
  NO_PRICE_ROW,
  parseGcloudZoneList,
  SETTLED_GONE_READS as GCLOUD_SETTLED_GONE_READS,
  validateGcloudName,
  type GcloudBootDiskType,
  type GcloudNetworkRoute,
  type GcloudPriceRow,
} from './config.ts';
export {
  gcloudPriceListClause,
  gcloudPriceListInfoOf,
  gcloudPriceRowOf,
  type GcloudPriceListInfo,
} from './price-rows.ts';
/**
 Google Cloud masking, exposed for built-artifact verification.

 @internal
 */
export {
  maskGcloudText,
  shortProjectForm,
} from './masking.ts';
export { projectIdMaskingWriter, } from './project-id-masking-writer.ts';
/**
 Google Cloud runner and project resolution, exposed for built-artifact
 verification.

 @internal
 */
export {
  resolveGcloudProject,
  runGcloud,
  type GcloudAnswer,
  type GcloudProject,
} from './runner.ts';
/**
 Google Cloud failure words and classifiers, exposed for built-artifact
 verification.

 @internal
 */
export {
  GcloudCreateFailureError,
  gcloudFailureText,
  isNameTakenRefusal,
  isQuotaExceededRefusal,
  isZoneCapacityRefusal,
  kindOfGcloudCreateFailure,
  NO_OPTION_QUOTA_REFUSAL,
  optionQuotaRefusalOf,
  type GcloudCreateFailureKind,
  type GcloudRegionQuotaRefusal,
} from './failure.ts';
/**
 Google Cloud record fields, exposed for built-artifact verification.

 @internal
 */
export {
  isRecord as isGcloudRecord,
  regionOfZone,
  zoneNameOf,
} from './record-fields.ts';
export * from './exports-of-answer-reading-for-built-artifact-verification.ts';
/**
 Google Cloud record shapes, exposed for built-artifact verification.

 @internal
 */
export type {
  GcloudDisk,
  GcloudMachine,
  GcloudMachineType,
  GcloudZone,
} from './types.ts';
/**
 Google Cloud zones, exposed for built-artifact verification.

 @internal
 */
export {
  listGcloudZones,
  resolveGcloudZones,
} from './zones.ts';
/**
 Google Cloud listing reads and destroy confirmation, exposed for built-artifact
 verification.

 @internal
 */
export {
  destroyNotConfirmedMessage as gcloudDestroyNotConfirmedMessage,
  listGcloudDisks,
  listGcloudMachines,
  listGcloudMachineTypes,
  waitUntilGcloudGone,
  type GcloudLog,
} from './machine-presence.ts';
/**
 Google Cloud sizes and listing, exposed for built-artifact verification.

 @internal
 */
export { gcloudSizes, } from './sizes.ts';
export {
  gcloudDestroy,
  gcloudDestroyAll,
  gcloudLeftovers,
  gcloudList,
} from './destroy-and-list.ts';
export {
  gcloudNatNameForRegion,
  gcloudRouterNameForRegion,
  listGcloudRouters,
  readGcloudRouterQuotaLimit,
  routerHasPublicNatOnNetwork,
  routersFromListAnswer,
  type GcloudNatRecord,
  type GcloudNatSettings,
  type GcloudRouterRecord,
} from './router-and-nat-records.ts';
export {
  createGcloudIapNatGate,
  type GcloudIapNatGate,
  type GcloudIapNatRegionAnswer,
} from './iap-nat-gate.ts';
export { gcloudRemoveNetwork, } from './remove-network.ts';
export {
  RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS,
} from '../run-commit/command-not-started.ts';
export {
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  RUN_COMMIT_NO_RECORD_EXIT_STATUS,
  connectionLostSentence,
  noRecordSentence,
} from '../run-commit/connection-gave-up.ts';
export {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  runCommitMachineGoneSentence,
} from '../run-commit/machine-gone.ts';
export {
  GCLOUD_STREAM_GIVE_UP_ENV,
  lastStderrLines,
  streamDetachedGcloudCommand,
  streamGiveUpMs,
  streamSshKeepAliveOptions,
} from './run-commit-detached-stream.ts';
export {
  streamGcloudCommand,
} from './run-commit-stream.ts';
export {
  DETACHED_CHUNK_BYTES,
  DETACHED_COMMAND_KILLED_EXIT_STATUS,
  DETACHED_RECORD_PREFIX,
  DETACHED_RUNNER_MARKER,
  detachedRecordOfLine,
  detachedRunnerScript,
} from './run-commit-guest-runner.ts';
/**
 Google Cloud host key, host-key policy and connection arguments, exposed for
 built-artifact verification.

 @internal
 */
export {
  ensureGcloudKeypair,
  GCLOUD_DATA_DIR,
  GCLOUD_DATA_DIR_ENV,
  GCLOUD_OPENSSH_REMEDY,
  gcloudDataDir,
  gcloudKnownHostsPath,
  gcloudPrivateKeyPath,
  gcloudPublicKeyPath,
  readGcloudPublicKey,
} from './ssh-key.ts';
export {
  gcloudOpenSshOptionTokens,
  gcloudRouteArgs,
  gcloudScpBaseArgs,
  gcloudScpFlagArgs,
  gcloudSshBaseArgs,
  gcloudSshFlagArgs,
} from './ssh-arguments.ts';
/**
 Google Cloud create, clone, exec, transfer, run and update operations, exposed
 for built-artifact verification.

 @internal
 */
export { gcloudCreate, } from './create.ts';
export {
  gcloudCreateArgs,
  gcloudImageArgs,
  gcloudLabelsOf,
  gcloudMachineTypeArgs,
  gcloudMetadataArg,
  gcloudNetworkArgs,
  gcloudProvisioningArgs,
  roundPrefixOf,
} from './create-arguments.ts';
export { runCommitInstanceArgs, } from './run-commit-machine-args.ts';
export {
  chooseGcloudCreatePlan,
  GCLOUD_CUSTOM_MACHINE_PREMIUM,
  GCLOUD_CUSTOM_VM_TYPE,
  GCLOUD_MEBIBYTES_PER_GIBIBYTE,
  GCLOUD_NAT_PAIR_HOURLY_USD,
  gcloudOptionsOfAttempts,
  MODELS_TO_TRY,
  orderGcloudOptionsByStandingNatPairs,
  type GcloudCreateAttempt,
  type GcloudCreateOption,
  type GcloudCreatePlan,
  type GcloudCustomType,
  type GcloudProvisioningModel,
} from './create-size.ts';
export {
  forgetGcloudMachineTypes,
  KEPT_MACHINE_TYPES_MAX_AGE_MS,
  keptMachineTypesDir,
} from './kept-machine-types-file.ts';
export * from './kept-machine-types.ts';
/**
 Ending the kept SSH connections to one machine, exposed for built-artifact
 verification.

 @internal
 */
export { closeGcloudConnections, } from './kept-ssh-connection-master.ts';
export * from './zone-failures.ts';
export {
  gcloudPricedOffersFromPlan,
  listGcloudPricedOffers,
  type GcloudPricedOffer,
} from './create-offers.ts';
export {
  customMachineTypeName,
  customNeedsExtensions,
  describeGcloudCreate,
} from './create-size-line.ts';
export {
  readCreateAnswer,
  type CreateAnswerRead,
} from './create-answer.ts';
export { GCLOUD_CREATE_TIMEOUT_MS, } from './create-limits.ts';
export {
  runGcloudCreateAttempts,
} from './create-attempts.ts';
export type {
  GcloudCreateOutcome,
  GcloudMadeMachine,
} from './create-attempt-result-types.ts';
export {
  callerPrefixOf,
  createMayStandSentence as gcloudCreateMayStandSentence,
  discardFailedCreateSentence,
  discardFailedGcloudCreate,
  outcomeAfterRefusal,
  type GcloudDiscardOutcome,
} from './create-cleanup.ts';
export {
  buildQuotaRefusalMessage,
} from './quota-refusal.ts';
export {
  quotaRefOf,
  readGcloudQuotaLine,
} from './quota-read.ts';
export {
  gcloudFamilyQuotaLeftOutLine,
} from './create-failure-messages.ts';
export {
  emptyGcloudFamilyQuotaPass,
  gcloudFamilyQuotaLeavesOptionOut,
  gcloudMachineFamilyOf,
  nextGcloudOptionAfterFamilyQuotaRefusal,
  optionIsLeftOutByGcloudFamilyQuota,
  recordGcloudFamilyQuotaRefused,
  type GcloudFamilyQuotaPass,
  type GcloudRefusedFamilyQuota,
} from './family-quota-pass.ts';
export {
  gcloudQuotaAcceptedLine,
  gcloudQuotaWaitStartLine,
  GCLOUD_MILLISECONDS_PER_SECOND,
  GCLOUD_QUOTA_RETRY_INTERVAL_ENV,
  GCLOUD_QUOTA_RETRY_INTERVAL_MS,
  gcloudQuotaRetryIntervalMs,
  handleGcloudQuotaRefusal,
  type GcloudQuotaWaitState,
} from './quota-wait.ts';
export {
  findGcloudMachine,
  gcloudMachinesNamed,
} from './find-machine.ts';
export {
  resolveGcloudTarget,
  targetScpArgs,
  targetSshArgs,
  type GcloudTarget,
} from './target.ts';
export {
  gcloudExec,
  gcloudShell,
  GCLOUD_EXEC_TIMEOUT_MS,
} from './ssh.ts';
export {
  gcloudPull,
  gcloudPush,
} from './scp.ts';
export { gcloudRun, } from './run.ts';
export { GCLOUD_ONE_COMMAND_DELETE_AFTER, } from './one-command-end.ts';
export { gcloudRunCommit, } from './run-commit.ts';
export {
  GCLOUD_SSH_READY_POLL_ENV,
  GCLOUD_SSH_READY_POLL_MS,
  gcloudSshReadyPollMs,
} from './run-commit-ssh-ready.ts';
export {
  isIapNotReadyFailure,
  runGcloudWaitingForIap,
} from './iap-not-ready-retry.ts';
export {
  GCLOUD_GUEST_IO_WEIGHT_AVAILABLE,
  gcloudGuestCommandWords,
  RUN_COMMIT_DISK_WEIGHT,
} from './run-commit-disk-weight.ts';
export {
  createGcloudRunCommitPort,
  gcloudRunCommitAttempt,
  gcloudRunCommitPort,
} from './run-commit-port.ts';
export {
  templateDiskNameOf,
  RUN_COMMIT_TEMPLATE_LABEL,
  listGcloudRunCommitTemplates,
} from './run-commit-templates.ts';
export {
  GcloudRunCommitFailureError,
  kindOfGcloudRunCommitFailure,
  type GcloudRunCommitFailureKind,
} from './run-commit-failure.ts';
export { gcloudClone, } from './clone.ts';
export {
  assertCreateSucceeded,
  cloneAttempt,
  deleteSnapshotQuietly,
  isCapacityAnswer,
  maskedCreateWords,
  snapshotLabels,
  snapshotNameOf,
} from './clone-parts.ts';
export { gcloudUpdate, } from './update.ts';
