/**
 Reusable no-Vite Electron app build, distribution, and Wayland-test helpers.
 
 @example
 ```ts
 import { stageElectronApp } from '@monochromatic-dev/electron-infra-core/ts';
 ```
 
 @packageDocumentation
 */

export {
  writeJsonFileAtomically,
  type JsonObject,
  type JsonScalar,
} from './atomic-json.js';
export {
  distributeElectronApp,
  selectDistributionTargets,
  type ElectronAppDistributionOptions,
} from './distribute.js';
export {
  parseElectronDistributionArgs,
  type DistributionCliOptions,
} from './distribution-args.js';
export {
  DISTRIBUTION_TARGETS,
  targetKey,
  type DistributionArch,
  type DistributionPlatform,
  type DistributionTarget,
} from './distribution-targets.js';
export { readElectronVersion, } from './electron-version.js';
export {
  readProductModules,
  SUBSTANTIAL_MODULE_LINE_COUNT,
  unmarkedSubstantialModules,
  type ModuleText,
} from './region-markers.js';
export {
  stageElectronApp,
  type ElectronAppStageOptions,
  type StaticAssetMapping,
} from './stage.js';
export {
  type WaylandFixturePlace,
  type WaylandPlaced,
} from './wayland-constants.js';
export {
  expectOkControlCommand,
  sendControlCommand,
  waitForListedWindow,
  waitForPath,
} from './wayland-control.js';
export {
  expectFirstUseWithinTimesOfAnEmptyWindow,
  type FirstUseWithinTimesOfAnEmptyWindowOptions,
  type WaylandFirstUse,
} from './wayland-first-use-time-against-control.js';
export {
  NoProcessGroupProcessorTimeError,
  processorMsOfProcessGroup,
} from './wayland-processor-time.js';
export { waitForSuccessfulExit, } from './wayland-process.js';
export { type ExpectedObservedState, } from './wayland-state.js';
export {
  runBoundaryStep,
  runWaylandElectronBoundaryTest,
  type WaylandBoundaryStep,
  type WaylandElectronBoundaryTestOptions,
} from './wayland-test.js';
