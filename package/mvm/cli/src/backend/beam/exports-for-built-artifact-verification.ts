/**
 Beam helpers and configuration re-exported for tests that read the built entry
 rather than the sources.

 @module
 */

/**
 Beam configuration and tier rates, exposed for built-artifact verification.

 @internal
 */
export {
  BEAM_COMMAND_ENV,
  beamCommand,
  beamDestroyPollMs,
  beamHourUsd,
  beamTtlSeconds,
  DEFAULT_TTL_SECONDS,
  DESTROY_POLL_ENV,
  DESTROY_POLL_MS,
  DESTROY_TIMEOUT_MS,
  formatBeamHour,
  PREFERRED_TIER,
  SETTLED_GONE_READS,
  TTL_ENV,
  validateBeamName,
  validateBeamTemplateName,
  type BeamTier,
} from './config.ts';
/**
 Beam size allocation and listing words, exposed for built-artifact verification.

 @internal
 */
export {
  BEAM_PRICE_REGION,
  beamAllocation,
  beamSizesLines,
  beamTiersForRental,
  beamTiersToTry,
  describeBeamMachine,
  type BeamAllocation,
} from './size.ts';
/**
 Beam record reading and masking, exposed for built-artifact verification.

 @internal
 */
export {
  isRecord,
  machineFromCreateAnswer,
  machineOfRecord,
  machinesFromListAnswer,
  parseBeamJson,
  type BeamMachine,
} from './records.ts';
export {
  maskBeamText,
  runBeam,
  type BeamAnswer,
} from './runner.ts';
export { execResultOf, } from './beam-exec-answer.ts';
export {
  BEAM_STREAM_END_MARKER,
  beamClientEndsWithGoneWords,
} from './beam-client-end.ts';
/**
 Beam lifecycle, exec, destroy and presence reads, exposed for built-artifact
 verification.

 @internal
 */
export { beamClone, } from './clone.ts';
export { beamCreate, } from './create.ts';
export {
  beamQuotaRetryIntervalMs,
  QUOTA_RETRY_INTERVAL_ENV,
  QUOTA_RETRY_INTERVAL_MS,
} from './quota-wait.ts';
export { beamSizes, } from './sizes.ts';
export {
  accountQuotaRefusalMessage,
  BeamCreateFailureError,
  beamFailureText,
  classifyBeamAnswer,
  isAccountQuotaRefusal,
  isCapacityRefusal,
  isSharedSizeRefusal,
  kindOfBeamCreateFailure,
  locationRefusal,
  namedSizeRefusal,
  type BeamCreateFailureKind,
} from './failure.ts';
export {
  beamExec,
  beamPull,
  beamPush,
  beamRun,
  beamShell,
  PULL_CHUNK_BYTES,
  PUSH_COMPRESSION_MIN_BYTES,
  pushRangePathOf,
  pushRangesOf,
  type PushRange,
} from './exec.ts';
export {
  beamDestroy,
  beamDestroyAll,
  beamLeftovers,
  beamList,
} from './destroy-and-list.ts';
export {
  beamListTimeoutMs,
  beamRmTimeoutMs,
  destroyNotConfirmedMessage,
  discardBeamMachine,
  listBeamMachines,
  waitUntilBeamGone,
  type BeamDiscard,
} from './machine-presence.ts';
export { beamUpdate, } from './update.ts';
export { beamBackend, } from './index.ts';
/**
 Commit checkout and run-commit helpers, exposed for built-artifact verification.

 @internal
 */
export {
  branchHoldingOf,
  anonymousRemoteUrlOf,
  isFullCommitHashOf,
  NO_BRANCH,
  pushCommandOf,
  remoteNameOf,
  remoteRefsOf,
  remoteUrlOf,
  REMOTE_UNANSWERED,
  type AnonymousRemoteUrl,
} from '../run-commit/commit-remote.ts';
export { isPublishedAtRemoteOf, } from '../run-commit/commit-published-at-remote.ts';
export {
  type GitAnswer,
  gitQueryOf,
  GIT_QUERY_TIMEOUT_MS,
} from '../run-commit/commit-git-query.ts';
export {
  commitSourceOf,
  fullBeamNameOf,
  type CommitSource,
} from '../run-commit/commit-source.ts';
export {
  RUN_COMMIT_FETCH_BOUNDS,
  RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV,
  runCommitFetchLinesOf,
} from '../run-commit/commit-fetch-retry.ts';
export {
  RUN_COMMIT_REPOSITORY_DIR,
  runCommitRefreshScriptOf,
  runCommitScriptOf,
} from '../run-commit/commit-checkout.ts';
export { beamRunCommit, } from './run-commit.ts';
export {
  acquireRunCommitLock,
  isRunCommitLockHeld,
  RunCommitMachineBusyError,
  type RunCommitLockPauseStep,
  type RunCommitMachineLock,
} from '../run-commit/run-commit-lock.ts';
export {
  DEFAULT_RUN_COMMIT_PREFIX,
  ephemeralRunCommitMachineNameOf,
  legacyWorktreeMachineNameOf,
  MACHINE_NAME_MAX_CHARS,
  TEMPLATE_NAME_MAX_CHARS,
  worktreeMachineNameOf,
  worktreeWordsOfTemplateName,
} from '../run-commit/run-commit-machine-name.ts';
export {
  machineNameFor,
  namedTemplateNameFor,
  normaliseRunCommitPrefix,
  templateNameFor,
  worktreeDigestOf,
} from '../run-commit/run-commit-name-words.ts';
export { runCommitWordsOf, } from '../run-commit/run-commit-name-thinning.ts';
export { BEAM_FULL_NAME_MAX_CHARS, } from '../machine-name-rules.ts';
export {
  BEAM_PLACE_NAME_LIMITS,
  GCLOUD_FULL_NAME_MAX_CHARS,
  GCLOUD_PLACE_NAME_LIMITS,
  nameLimitsOfProvider,
  type PlaceNameLimits,
} from '../run-commit/place-name-limits.ts';
export {
  bringBackRunCommitResults,
  resultTargetsOf,
} from '../run-commit/run-commit-results.ts';
export {
  attemptsThatCanPushFiles,
} from '../run-commit/run-commit-attempts.ts';
export { pinnedToolsAskedForByName, } from '../run-commit/run-commit-need-reasons.ts';
export {
  pushTargetsOf,
  type RunCommitPushTarget,
} from '../run-commit/run-commit-pushes.ts';
export {
  createBeamTemplate,
  listBeamTemplates,
  removeBeamTemplate,
} from './run-commit-template.ts';
export {
  runCommitPreparationScriptOf,
  RUN_COMMIT_TOOLCHAIN_ROOT,
} from '../run-commit/run-commit-toolchain.ts';
export { lockRootOf, } from '../run-commit/run-commit-work-needs.ts';
export { runCommitNeedsOf, } from '../run-commit/run-commit-work-needs.ts';
export { linesOfMachineCarries, } from '../run-commit/what-a-run-commit-machine-carries.ts';
export {
  keepMachineAskDifferenceOf,
  keepMachineAskOf,
} from '../run-commit/keep-machine-ask.ts';
export {
  CONNECTION_LOST_EXIT_STATUS,
  guestCommandOutcomeOf,
} from '../run-commit/connection-lost.ts';
export {
  commandStatusPathIn,
  RUN_COMMIT_COMMAND_STATUS_PATH,
} from '../run-commit/run-commit-command-status.ts';
export {
  commandStartClaimLines,
  RUN_COMMIT_CLAIM_TOKEN_ENV,
  RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS,
} from '../run-commit/command-start-claim.ts';
export {
  COMMAND_START_WAIT_ENV,
  MACHINE_QUESTION_TIMEOUT_ENV,
  STREAM_EXEC_TIMEOUT_ENV,
} from './stream-beam-command.ts';
export {
  GUEST_EARLY_WRITEBACK_BYTES,
  RUN_COMMIT_FRESH_TEMPORARY_FOLDER,
  RUN_COMMIT_GIT_CONFIG_PATH,
  RUN_COMMIT_PHASE_MARKER_DIRECTORY,
  RUN_COMMIT_SETUP_MARKER,
  runCommitCommandScriptOf,
  runCommitEnvironmentLinesOf,
  runCommitSetupScriptOf,
} from '../run-commit/run-commit-phase-scripts.ts';
export {
  commandScriptForPortOf,
  setupScriptForPortOf,
} from '../run-commit/run-commit-plan.ts';
export {
  attemptsThatCanRunAsNormalUser,
  normalUserRefusalSentence,
} from '../run-commit/normal-user.ts';
export { runFlushesGuestDisk, } from '../run-commit/port.ts';
export { beamRunCommitPort, } from './run-commit-port.ts';
export {
  createGcloudRunCommitPort,
  gcloudRunCommitPort,
} from '../gcloud/run-commit-port.ts';
export { exportedNamesOf, } from '../run-commit/setup-exports-reach-the-command.ts';
export {
  PODMAN_RELEASE,
  readToolchainPins,
  TOOLCHAIN_LOCK_FILE_NAME,
  type ToolchainPins,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/toolchain-pins.ts';
export { createMayStandSentence, } from './create-failure.ts';
/**
 Beam stored dev-tools template helpers, exposed for built-artifact verification.

 @internal
 */
export {
  BEAM_BAKE_ROOT_ENV,
  BEAM_BAKE_UNIT,
  startBeamDevToolsImageBake,
} from './stored-image-bake-start.ts';
export {
  bakeBeamDevToolsImage,
  type BeamStoredImageBakeOptions,
  type BeamStoredImageBakeOutcome,
} from './stored-image-bake.ts';
export {
  beamBootImageOf,
  beamUbuntuDevToolsDigestOf,
  lookUpBeamStoredImages,
  type BeamBootImageChoice,
  type BeamStoredImageListing,
} from './stored-image-choice.ts';
export {
  BEAM_DATA_DIR_ENV,
  BEAM_TEMPLATE_LIST_TIMEOUT_MS,
  BEAM_TEMPLATE_TIMEOUT_MS,
  beamDataDir,
  listBeamTemplateRecords,
  readBeamTemplatesAt,
  removeBeamTemplateRecord,
  type BeamStoredImagesState,
  type ExpiredTemplateRemovalFailure,
} from './stored-image-store.ts';
export {
  BEAM_DEVTOOLS_TEMPLATE_PREFIX,
  BEAM_PLAIN_IMAGE_NAME,
  beamBakeMachineNameOf,
  beamDevToolsTemplateDescriptionOf,
  beamDevToolsTemplateNameOf,
  isBeamDevToolsTemplateName,
  storedImageOfBeamTemplateRecord,
  type BeamTemplateRecord,
} from './stored-image-names.ts';
export { isBeamTemplateRefusal, } from './stored-image-refusal.ts';
export { beamRemoveStoredImage, } from './remove-image.ts';
/**
 Beam run-commit kept-template sweep helpers, exposed for built-artifact
 verification.

 @internal
 */
export {
  BEAM_RUN_COMMIT_TEMPLATE_DESCRIPTION_PREFIX,
  INTERNAL_BEAM_RUN_COMMIT_TEMPLATE_SWEEP_FLAG,
  isExpiredRunCommitTemplateRecord,
  runBeamRunCommitTemplateSweepWorker,
  startBeamRunCommitTemplateSweep,
} from './run-commit-template-sweep.ts';
