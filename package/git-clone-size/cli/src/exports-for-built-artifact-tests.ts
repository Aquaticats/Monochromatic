/**
 The symbols this package's unit tests reach through built output.

 The package's normal entry (`src/index.ts`) is the CLI itself, so importing
 it from a test would parse the test runner's arguments and run an estimate.
 This second entry re-exports the internals the unit tests exercise, so every
 test imports the artifact the package builds, never sibling source, as
 `test-import/require-eventual-artifact` requires.

 Nothing in this package imports it and no consumer needs it: these exports
 are internal to the test suite and are not part of the package API.

 @module
 */

export {
  buildEstimates,
  buildSnapshot,
  computePending,
} from './assemble.ts';
export type { Signals, } from './assemble.ts';
export { mergeAsArrived, } from './async-queue.ts';
export {
  colorizeJson,
  shouldColor,
} from './color.ts';
export { combineEstimates, } from './combine.ts';
export {
  DEFAULT_MAX_DEEPEN_COMMITS,
  DEFAULT_MAX_PACK_BYTES,
  DEFAULT_MAX_PROBE_SECONDS,
  PRIOR_ABSENT_TIP_BYTES,
  PRIOR_MULTIPLIER,
} from './constants.ts';
export {
  churnEstimate,
  deepenEstimate,
  priorAbsentEstimate,
  priorEstimate,
} from './estimators.ts';
export {
  clamp,
  computeRatio,
  computeSavings,
  roundTo,
  toSize,
} from './format.ts';
export {
  countObjectsSizePack,
  localExact,
} from './local-exact.ts';
export {
  isMeasured,
  UNMEASURED,
} from './measure.ts';
export { dirSize, } from './objects-size.ts';
export {
  countCommits,
  NO_DEEPEN,
  probeDeepen,
} from './probe-deepen.ts';
export {
  countPathObjects,
  NO_CHURN,
  NO_TREE0,
  partialChurn,
  partialCommitCount,
} from './probe-partial.ts';
export {
  gitRevList,
  NO_REV_LIST,
} from './rev-list.ts';
export { serializeSnapshot, } from './serialize.ts';
export {
  detectSource,
  isRemoteInput,
  parseRemoteUrl,
} from './source.ts';
export type { Source, } from './source.ts';
export { estimate, } from './stream.ts';
export type { EstimateOptions, } from './stream.ts';
export { makeTempDir, } from './temp-dir.ts';
export type { DisposableDir, } from './temp-dir.ts';
export type {
  EstimateSnapshot,
  FusionState,
} from './types.ts';
