/**
 The Pi extension entry point. Launch settings are internal to the package.
 */

import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';
import { driverOwnsTheRun, } from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts/driver-run.ts';

import { registerBash, } from './bash-operations.ts';
import { registerDiagnostics, } from './launch-diagnostics.ts';
import { registerInteractiveJobs, } from './interactive-jobs.ts';

/**
 Keep Pi's own tools and renderers and check the command provider that
 actually won after all the extensions have registered.

 @param pi - API of the active Pi host

 @example
 ```ts
 registerResourceLimits(pi);
 ```
 */
export default function registerResourceLimits(pi: ExtensionAPI,): void {
  if (driverOwnsTheRun(process.env,)) return;
  registerBash(pi,);
  registerDiagnostics(pi,);
  registerInteractiveJobs(pi,);
}

export { piIdentity, } from './host-cli.ts';
export { commandOperations, } from './bash-operations.ts';
export { activeProcessAdapter, } from './launch-diagnostics.ts';
export { properties, } from './profiles.ts';
export type { Profile, } from './profiles.ts';

export {
  installSettings,
  rollbackSettings,
} from './install-settings.ts';
export type { SettingsInstallOptions, } from './install-settings-paths.ts';
