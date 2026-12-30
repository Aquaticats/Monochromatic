/**
 Library surface of the yuku-based container-native mutation tester.
 
 @example
 ```ts
 import { enumerateMutants } from '@monochromatic-dev/mutation-test-cli/ts';
 ```
 */

//region Engine

export {
  enumerateMutants,
  type EnumerationResult,
  type IgnoredMutant,
} from './engine/enumerate.ts';
export {
  lineStarts,
  positionAt,
} from './engine/lines.ts';
export { mutantId, } from './engine/mutant-id.ts';
export { findOperatorToken, } from './engine/operator-token.ts';
export {
  allOperators,
  type OperatorFn,
} from './engine/operator/index.ts';
export { spliceReplacement, } from './engine/splice.ts';
export {
  matchingSuppressions,
  suppressionRules,
  type ParsedComment,
  type SuppressionRule,
} from './engine/suppression.ts';
export type {
  EstreeNode,
  Mutant,
  MutantStatus,
  OperatorName,
  Replacement,
} from './engine/types.ts';
export { isEstreeNode, } from './engine/node-access.ts';

//endregion Engine

//region Container
export {
  effectiveTimeoutMs,
  verdictOfTestRun,
} from './container/mutant-loop.ts';
export {
  runTests,
  type TestRunOutcome,
} from './container/test-run.ts';
/**
 Per-mutant tsrs check, exported so built-artifact tests can check its
 failure classification.

 @internal
 */
export {
  TSRS_BINARY,
  TSRS_TYPE_ERROR_EXIT_CODE,
  tsrsCheck,
  type TsrsOutcome,
} from './container/tsrs-check.ts';
/**
 Work-tree git marker shape and writer, exported so built-artifact tests
 can verify the shape against fs-path's `GIT_REPOSITORY` marker.

 @internal
 */
export {
  GIT_MARKER_DIRECTORIES,
  GIT_MARKER_FILES,
  materialiseGitMarker,
  RSYNC_EXCLUDES,
  rsyncSourceArgs,
} from './container/worktree.ts';

//endregion Container

//region Host
export {
  parseCliOptions,
  type CliOptions,
} from './host/cli-options.ts';
export { listSourceFiles, } from './host/source-file-list.ts';
/**
 ClampedSum fixture expectation check, exported so the built artifact tests
 can prove the integration gate rejects a surviving clampedSum mutant.

 @internal
 */
export { checkClampedSumExpectations, } from './integration-check.ts';
export {
  chunk,
  composeReshard,
  composeShards,
  type MutantGroup,
} from './host/shards.ts';
export { sanitizeShardTag, } from './host/shard-tag.ts';
/**
 Shard container argv and its disk weight, exported so built-artifact tests can check the options podman receives.

 @internal
 */
export { buildShardArgs, } from './host/podman.ts';
/**
 Shard report shape guard, exported so built-artifact tests can check its
 validation.

 @internal
 */
export { isShardReport, } from './host/podman.ts';
export {
  diskWeightArguments,
  LOWEST_DISK_WEIGHT,
} from '@monochromatic-dev/container-limit-core/ts';
/**
 Runtime image build argv and its bound, exported so built-artifact tests can check the options podman receives.

 @internal
 */
export {
  RUNTIME_IMAGE_BUILD_LIMITS,
  runtimeImageBuildArguments,
  runtimeImageBuildEnvironment,
} from './host/image.ts';
/**
 Staged runtime image build context, exported so built-artifact tests can check what it copies.

 @internal
 */
export {
  createRuntimeImageContext,
  stageRuntimeImageContext,
} from './host/image-context.ts';
export {
  selectSources,
  selectTests,
  stemsRelated,
} from './host/selection.ts';
export {
  buildRunReport,
  formatTerminalSummary,
  isActionableMutation,
  RUN_REPORT_SCHEMA_VERSION,
  type RunMutantRecord,
  type RunReport,
  type RunTotals,
} from './host/report.ts';
export type {
  FinalMutantResult,
  FinalMutantStatus,
  OrchestrateOptions,
  RunOutcome,
} from './host/orchestrate-types.ts';
/**
 Shard round-trip runner, exported so built-artifact tests can check its
 scratch cleanup.

 @internal
 */
export { runOneShard, } from './host/run-one-shard.ts';
export {
  SHARD_SCHEMA_VERSION,
  type ShardBaseline,
  type ShardManifest,
  type ShardMutantResult,
  type ShardReport,
} from './shard-schema.ts';
export {
  BAKED_ENTRYPOINT,
  MANIFEST_MOUNT,
  REPORT_MOUNT,
  SOURCE_FILE_LIST_NAME,
  SOURCE_MOUNT,
  WORK_MOUNT,
} from './mounts.ts';

//endregion Host
