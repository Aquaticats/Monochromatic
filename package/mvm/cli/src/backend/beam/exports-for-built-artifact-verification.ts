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
  BEAM_RATES_READ_ON,
  BEAM_TIER_RATES_USD,
  beamCommand,
  beamHourUsd,
  beamTtlSeconds,
  DEFAULT_TTL_SECONDS,
  DESTROY_POLL_MS,
  DESTROY_TIMEOUT_MS,
  formatBeamHour,
  PREFERRED_TIER,
  SETTLED_GONE_READS,
  TTL_ENV,
  validateBeamName,
  type BeamTier,
} from './config.ts';
/**
 Beam size allocation and listing words, exposed for built-artifact verification.

 @internal
 */
export {
  beamAllocation,
  beamSizesLines,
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
/**
 Beam lifecycle, exec, destroy and presence reads, exposed for built-artifact
 verification.

 @internal
 */
export { beamClone, } from './clone.ts';
export { beamCreate, } from './create.ts';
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
  destroyNotConfirmedMessage,
  discardBeamMachine,
  listBeamMachines,
  waitUntilBeamGone,
  type BeamDiscard,
} from './machine-presence.ts';
export { beamUpdate, } from './update.ts';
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
} from './commit-remote.ts';
export { isPublishedAtRemoteOf, } from './commit-published-at-remote.ts';
export {
  type GitAnswer,
  gitQueryOf,
  GIT_QUERY_TIMEOUT_MS,
} from './commit-git-query.ts';
export {
  commitSourceOf,
  fullBeamNameOf,
  type CommitSource,
} from './commit-source.ts';
export {
  RUN_COMMIT_REPOSITORY_DIR,
  runCommitScriptOf,
} from './commit-checkout.ts';
export { beamRunCommit, } from './run-commit.ts';
export {
  acquireRunCommitLock,
  RunCommitMachineBusyError,
  type RunCommitMachineLock,
} from './run-commit-lock.ts';
export {
  DEFAULT_RUN_COMMIT_PREFIX,
  ephemeralRunCommitMachineNameOf,
  normaliseRunCommitPrefix,
  worktreeMachineNameOf,
} from './run-commit-machine-name.ts';
export {
  bringBackRunCommitResults,
  resultTargetsOf,
} from './run-commit-results.ts';
export {
  createBeamTemplate,
  listBeamTemplates,
  removeBeamTemplate,
} from './run-commit-template.ts';
export {
  runCommitPreparationScriptOf,
  RUN_COMMIT_TOOLCHAIN_ROOT,
} from './run-commit-toolchain.ts';
export { lockRootOf, } from './run-commit-work-needs.ts';
export { runCommitNeedsOf, } from './run-commit-work-needs.ts';
export {
  PODMAN_RELEASE,
  readToolchainPins,
  TOOLCHAIN_LOCK_FILE_NAME,
  type ToolchainPins,
} from './toolchain-pins.ts';
export { createMayStandSentence, } from './create-failure.ts';
