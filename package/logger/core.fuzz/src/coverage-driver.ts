/**
 Deterministic coverage driver for the module-logger fuzz coverage gate.

 Imports the runtime package's source through its `/ts` subpath, so V8
 coverage attributes to `package/logger/core/src`, and replays fixed
 scenarios through every orchestration branch and every Node-reachable
 sink branch. Run under `NODE_V8_COVERAGE` (and `--localstorage-file`, so
 the localStorage sink elects) by the `fuzz:coverage` task, then
 summarized by `coverage-report.ts`.

 A reachability harness, not an oracle: it asserts nothing, because the
 property suite owns correctness. Console output, breadcrumbs included, is
 silenced for the run so the gate's log stays readable; every breadcrumb
 this driver provokes is deliberate.

 @module
 */

import {
  replacePropertyValue,
  withEnvironmentVariable,
} from '@monochromatic-dev/test-harness-core/ts/process-state.ts';

import { exerciseConsoleSink, } from './coverage-console.ts';
import { exerciseKeysAndQuota, } from './coverage-keys-quota.ts';
import { exerciseNodeSinks, } from './coverage-node-sinks.ts';
import { exerciseOrchestration, } from './coverage-orchestration.ts';
import { exerciseRetentionSweepThrottle, } from './coverage-retention-sweep.ts';
import { exerciseWebStorageSinks, } from './coverage-web-storage.ts';

/**
 Console methods the sinks and breadcrumbs can call.
 */
const CONSOLE_METHODS = [
  'debug',
  'error',
  'info',
  'trace',
  'warn',
] as const;

/**
 Stands in for every console method during the run.
 */
function ignoreOutput(): void {
  // The gate reads coverage, not output.
}

/**
 Console silence held for the whole run, restoring every replaced method on
 dispose.
 */
using _quiet = new DisposableStack();
for (const method of CONSOLE_METHODS)
  _quiet.use(replacePropertyValue({
    target: console,
    name: method,
    value: ignoreOutput,
  },),);
/**
 Log-directory isolation held for the whole run, so every file sink resolves
 its destination from the staged layout or working directory, never from the
 caller's environment, and the override is restored on dispose.
 */
using _fixedLogDirectory = withEnvironmentVariable({ name: 'MONOCHROMATIC_LOG_DIRECTORY', },);
await exerciseOrchestration();
await exerciseConsoleSink();
await exerciseNodeSinks();
await exerciseRetentionSweepThrottle();
await exerciseWebStorageSinks();
exerciseKeysAndQuota();
