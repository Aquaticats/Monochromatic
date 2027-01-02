/**
 Standing HTTP service that answers Claude Code's guardrail and Bash output filter hooks with the same bytes as their command programs.
 
 @module
 */

import {
  isMainThread,
} from 'node:worker_threads';

import { runServiceCli, } from './service-cli.ts';
import {
  parentPortOrThrow,
  runHookWorker,
} from './worker-thread.ts';

export type {
  HookOverride,
} from './endpoint-runtimes.ts';
export type {
  RunningHooksService,
  StartHooksServiceOptions,
} from './service.ts';
export type {
  RunnerReplacementWatch,
  RunnerWatchSources,
} from './runner-replacement-watch.ts';
export { runServiceCli, } from './service-cli.ts';
export { watchRunnerFile, } from './runner-replacement-watch.ts';
export { systemdListenFdFromEnvironment, } from './service-cli.ts';
export { startHooksService, } from './service.ts';
export { DEFAULT_WORKER_COUNT, } from './worker-pool-types.ts';

if (!isMainThread) {
  await runHookWorker(parentPortOrThrow(),);
}
else if (import.meta.main) {
  await runServiceCli();
}
