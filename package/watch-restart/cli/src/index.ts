/**
 Public library entry for `@monochromatic-dev/watch-restart-cli`.
 Re-exports the implementations that consumers compose into a watcher.
 
 Further exports (startWatchRestart, filter helpers) land as each
 underlying module is implemented; the package is staged so each
 commit ships a working build + tests for that module.
 */
export {
  Child,
  type ChildOptions,
  type ChildState,
  DEFAULT_STOP_TIMEOUT_MS,
  type ExitListener,
  type ExitResult,
  NO_CHILD,
  type ProcessSignalFn,
  type SpawnedChildHandle,
  type SpawnFn,
  type WriteClearFn,
} from './child.ts';
/**
 CLI helpers used by the built-artifact tests.

 @internal
 */
export {
  compileRegex,
  FLAG_UNSET,
  parseKillSignal,
  parseTypeToken,
  resolveBoolPair,
} from './cli-helpers.ts';
/**
 CLI argument parsing and option mapping, exposed for built-artifact tests.

 @internal
 */
export {
  argsToOptions,
  parseArgs,
} from './cli.ts';
export type { ParsedArgs, } from './cli-types.ts';
export {
  anyFilter,
  composeFilters,
} from './filter/compose.ts';
export { contentHashFilter, } from './filter/content-hash.ts';
export { extFilter, } from './filter/ext.ts';
/**
 Gitignore-backed filter, exposed for built-artifact tests.

 @internal
 */
export { gitignoreFilter, } from './filter/gitignore.ts';
export { globFilter, } from './filter/glob.ts';
/**
 Hidden-path filter, exposed for built-artifact tests.

 @internal
 */
export { hiddenFilter, } from './filter/hidden.ts';
/**
 Regex-backed filter, exposed for built-artifact tests.

 @internal
 */
export { regexFilter, } from './filter/regex.ts';
export { typeFilter, } from './filter/type.ts';
export {
  DEFAULT_MAX_HASH_SIZE_BYTES,
  DEFAULT_MAX_HASH_SIZE_MIB,
  HashCache,
  type HashCacheOptions,
  OVERSIZED,
} from './hash-cache.ts';
export {
  DEFAULT_DEBOUNCE_MS,
  startWatchRestart,
  type StartWatchRestartOptions,
  type WatchRestartHandle,
} from './start.ts';
export type {
  WatchCtx,
  WatchEntityType,
  WatchEvent,
  WatchEventKind,
  WatchFilter,
} from './types.ts';
export { Watcher, } from './watcher.ts';
export type {
  AwaitWriteFinishOptions,
  IgnoredPredicate,
  WatcherOptions,
} from './watcher-types.ts';
