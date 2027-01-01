/**
 Built testing seam for the crate publish step programs: the matrix entry reader, the crates.io readers, the version line
 rules and the archive paths, so the package's tests exercise the bundled code the workflow runs.

 A seam of its own rather than a block in `testing.ts`, for the reason `testing-music-player-release.ts` records. Every
 name re-exported here is internal and carries no compatibility promise.

 @module
 */

export {
  legFlag,
  legList,
  legText,
  parseLeg,
} from './crate-release-leg.ts';
export {
  askUntilListed,
  indexPath,
  requiredVersion,
  WAIT_ATTEMPTS,
  WAIT_PAUSE_MILLISECONDS,
} from './crate-publish-registry.ts';
export {
  gitPolicySmokeArguments,
  SMOKE_KINDS,
  versionLineFault,
} from './crate-release-smoke.ts';
export {
  builtProgram,
  isWindowsLeg,
  programName,
} from './crate-release-paths.ts';
export { cratePublishTestOf, } from './crate-publish-test-plan.ts';
export {
  RELEASE_SPEED_STEPS,
  TEST_TASKS_RUN_AS_A_PROGRAM,
} from './ci-push-checks-test-tasks-run-as-program.data.ts';
export {
  speedTasksIn,
  speedTasksOf,
  speedTasksRedReasonOf,
  type SpeedTask,
} from './crate-publish-speed-tasks.ts';
