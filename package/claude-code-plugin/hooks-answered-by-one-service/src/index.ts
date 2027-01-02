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
export {
  type ServiceAnswer,
  ServiceDidNotAnswerError,
  askTheHooksService,
} from './asking-the-service.ts';
export { checkTheUnits, } from './checking-the-hooks-service.ts';
export { installTheUnits, } from './installing-the-units.ts';
export { uninstallTheUnits, } from './removing-the-units.ts';
export type {
  AskTheService,
  CheckStep,
  InstallStep,
  RemovalStep,
  UnitReport,
} from './what-a-step-of-the-hooks-service-is-given.ts';
export { main as mainOfInstallTheHooksService, } from './install-the-hooks-service-command.ts';
export {
  ALERT_UNIT_NAME,
  CLAUDE_CODE_HOOK_TIMEOUT_SECONDS,
  CLAUDE_CODE_SETTINGS_LINES,
  INSTALL_COMMAND,
  INTERPRETER_NAME,
  POST_NOTIFICATION_PROGRAM_PARTS,
  QUESTION_ANSWER_BOUND_MS,
  SERVICE_BASE_URL,
  SERVICE_BUNDLE_PARTS,
  SERVICE_LIMITS,
  SERVICE_PORT,
  SERVICE_UNIT_NAME,
  SOCKET_UNIT_NAME,
  UNIT_SOURCE_FOLDER_PARTS,
  notificationProgramOf,
  renderedUnitsOf,
  serviceBundleOf,
  valuesOf,
} from './service-units.ts';
export { runServiceCli, } from './service-cli.ts';
export { watchRunnerFile, } from './runner-replacement-watch.ts';
export { systemdListenFdFromEnvironment, } from './service-cli.ts';
export { startHooksService, } from './service.ts';
export {
  DEFAULT_WORKER_COUNT,
  MAX_WORKER_COUNT,
  QUEUE_WAIT_BEFORE_EXTRA_WORKER_MS,
  WORKER_THREADPOOL_SIZE,
} from './worker-pool-types.ts';

if (!isMainThread) {
  await runHookWorker(parentPortOrThrow(),);
}
else if (import.meta.main) {
  await runServiceCli();
}
