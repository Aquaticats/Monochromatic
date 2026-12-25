/**
 Google Cloud listing, create, run and connection exports, kept beside the
 first half of the built-artifact verification exports so neither file exceeds
 the line bound.

 @module
 */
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
export * from './exports-for-the-detached-stream-for-built-artifact-verification.ts';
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
