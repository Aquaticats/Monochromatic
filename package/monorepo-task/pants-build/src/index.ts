/**
 Library entry for `@monochromatic-dev/monorepo-task-pants-build`: planning
 and rendering Pants BUILD files from the repository's mise task files, plus
 the write and check commands.

 @module
 */


export {
  checkBuilds,
  printNotices,
  writeBuilds,
  writeSandboxDeps,
} from './commands.ts';

export {
  parseCli,
  runCli,
} from './cli.ts';

export {
  classifyTextDifference,
  compareRunners,
  compareUsage,
  createFreshCopy,
  DEFAULT_WATCH_TIMEOUT_SECONDS,
  formatCompareReport,
  KILL_GRACE_MILLISECONDS,
  normalizeTimestamps,
  parseCompareCli,
  removeFreshCopy,
  runCompareCli,
  selectCompareTasks,
} from './compare.ts';

export type {
  CompareFieldMask,
  CompareFieldMaskKind,
  CompareFileDifference,
  CompareMaskConfig,
  CompareOptions,
  CompareResult,
  CompareTaskResult,
  FileChangeState,
  FileDifferenceClassification,
  ParsedCompareCli,
} from './compare.ts';

export {
  findRepositoryRoot,
  generateRepository,
} from './repository.ts';

export {
  binaryTargetName,
  resolveAddress,
  targetName,
} from './words.ts';

export {
  fanoutPackages,
  isWriterTask,
  planTask,
} from './plan.ts';

export {
  simpleArgv,
} from './words.ts';

export {
  collectBinaries,
  renderPackageBuild,
  renderRootBuild,
} from './render.ts';

export {
  stringList,
} from './starlark.ts';

export {
  activePackages,
  expandTemplate,
  readToml,
  resolveTask,
  tasksOf,
} from './toml.ts';

export type {
  GenerationResult,
  PackageInfo,
  RepositoryTasks,
  SandboxConfig,
  SequenceStep,
  TaskDefinition,
  TaskPlacement,
  TaskPlan,
  TomlTable,
} from './types.ts';

export type {
  Generation,
} from './repository.ts';
