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
export { gcloudCreateArgs, } from './create-arguments.ts';
export { runCommitDiskCreateArgs, } from './run-commit-machine-args.ts';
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
export {
  GCLOUD_TOKEN_MIN_VALID_MS,
  gcloudConfigurationFolder,
  readGcloudCachedAccessToken,
  readGcloudCoreConfiguration,
} from './gcloud-configuration.ts';
export {
  GCLOUD_COMPUTE_API_URL_ENV,
  TOO_MANY_REQUESTS_STATUS,
  UNAUTHORIZED_STATUS,
} from './gcloud-https-requests.ts';
export { GCLOUD_LOCAL_TEST_TOKEN, } from './gcloud-access-token.ts';
export {
  isLocalComputeApiUrl,
  parseLabelFilter,
  parseMachineTypeFilter,
  readArgumentFallback,
} from './gcloud-https-read-flags.ts';
export {
  isGcloudHttpsRead,
  readGcloudOverHttps,
} from './gcloud-https-reads.ts';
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
export {
  GCLOUD_ANSWER_PAUSE_ENV,
  GCLOUD_ANSWER_WAIT_ENV,
  gcloudAnswerPauseMs,
  gcloudAnswerWaitMs,
} from './a-gcloud-call-that-got-no-answer.ts';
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
  listGcloudDisks,
  listGcloudMachines,
  listGcloudMachineTypes,
  type GcloudLog,
} from './machine-presence.ts';
export {
  destroyNotConfirmedMessage as gcloudDestroyNotConfirmedMessage,
  waitUntilGcloudGone,
} from './wait-until-a-gcloud-machine-is-gone.ts';
/**
 Google Cloud sizes and listing, exposed for built-artifact verification.

 @internal
 */
export { gcloudSizes, } from './sizes.ts';
export {
  deleteGcloudInstance,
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
export * from './exports-for-gcloud-operations-built-artifact-verification.ts';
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
  gcloudQuotaWaitDescription,
  gcloudQuotaWaitHolders,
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
  pullFileFromGcloudMachine,
  pushFileToGcloudMachine,
} from './gcloud-guest-file-transfer.ts';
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
  waitForGcloudRunCommitSsh,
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
  gcloudKeptCommandWords,
  KEPT_SCOPE_END_BOUND_MS,
  KEPT_SCOPE_NOT_ENDED_EXIT_STATUS,
  KEPT_SCOPE_UNIT,
} from './run-commit-kept-scope.ts';
export { GcloudRunCommitFailureError, } from './run-commit-failure.ts';
export {
  createGcloudRunCommitPort,
  gcloudRunCommitAttempt,
  gcloudRunCommitPort,
} from './run-commit-port.ts';
export {
  deleteGcloudRunCommitDisk,
  listGcloudRunCommitTemplates,
  markGcloudRunCommitTemplateDisk,
  templateDiskNameOf,
} from './run-commit-templates.ts';
export {
  RUN_COMMIT_HOST_LABEL,
  RUN_COMMIT_RUN_LABEL,
  RUN_COMMIT_TEMPLATE_LABEL,
} from './run-commit-disk-owner.ts';
export { isDiskOfALivingRun, } from './run-commit-disk-of-a-living-run.ts';
export * from './exports-for-run-commit-built-artifact-verification.ts';
export * from './exports-for-the-detached-stream-for-built-artifact-verification.ts';
