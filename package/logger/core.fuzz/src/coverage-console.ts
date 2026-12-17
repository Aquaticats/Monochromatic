/**
 Coverage-driver scenarios over the console sink: silent and verbose
 modes (environment, argv, and a browser `window`), warn suppression,
 same-level run grouping, the process stderr path for debug runs and both
 of its failure modes, a console method that throws, hosts whose `env`,
 `argv`, or `stderr` throw on access, verify declining for a missing
 method or a missing `queueMicrotask`, and the control-character
 neutralizer over the boundary corpus. Console methods are replaced with
 no-ops for the run so the gate's log stays readable.

 @module
 */

import {
  _neutralizeControlCharacters as neutralizeControlCharacters,
  type LogRecord,
  type Sink,
  sinks,
} from '@monochromatic-dev/logger-core/ts';

import {
  replacePropertyValue,
  withEnvironmentVariable,
  withProcessArguments,
} from '@monochromatic-dev/test-harness-core/ts/process-state.ts';

import {
  BOUNDARY_TOKENS,
  LEVELS,
} from './boundary-corpus.ts';
import {
  installGlobalValue,
  poisonProcessProperty,
} from './coverage-globals.ts';

//region Environment control

/**
 Appends `--verbose` to argv for a scope; disposing restores the arguments
 the scope started with.

 The whole vector is restored rather than the appended entry being popped,
 because another writer may append its own argument during the scope; popping
 would remove that argument and leave `--verbose` behind.

 @returns Disposable restoring the arguments from before the scope.

 @example
 ```ts
 using _flag = verboseArgv();
 ```
 */
export function verboseArgv(): Disposable {
  return withProcessArguments({ append: ['--verbose',], },);
}

//endregion Environment control

//region Console control

/**
 Console methods the sink can call.
 */
const CONSOLE_METHODS = [
  'debug',
  'error',
  'info',
  'trace',
  'warn',
] as const;

/**
 Stands in for a console method during the run.
 */
function ignoreOutput(): void {
  // The gate reads coverage, not output.
}

/**
 Stands in for `process.stderr.write`, reporting success without writing.

 @returns Always `true`, the stream's "accepted" answer.
 */
function acceptQuietly(): boolean {
  return true;
}

/**
 Stands in for a console method that has been torn down.
 */
function explodeConsole(): void {
  throw new Error('console unavailable',);
}

/**
 Stands in for a closed stderr stream.

 @returns Never returns; always throws.
 */
function explodeStderr(): boolean {
  throw new Error('stderr closed',);
}

/**
 Replaces every console method the sink can call with a no-op and
 `process.stderr.write` with a no-op that reports success; disposing
 restores them.

 @returns Disposable restoring the originals.

 @example
 ```ts
 using _quiet = quietConsole();
 ```
 */
function quietConsole(): Disposable {
  /**
   Restorers for every replaced method, plus stderr.
   */
  const restorers = [
    ...CONSOLE_METHODS.map(function silence(method,): Disposable {
      return replacePropertyValue({
        target: console,
        name: method,
        value: ignoreOutput,
      },);
    },),
    replacePropertyValue({
      target: process.stderr,
      name: 'write',
      value: acceptQuietly,
    },),
  ];
  return {
    [Symbol.dispose](): void {
      for (const restorer of restorers.toReversed())
        restorer[Symbol.dispose]();
    },
  };
}

//endregion Console control

//region Records

/**
 One record per boundary token, cycling through every level.

 @returns Records in corpus order.

 @example
 ```ts
 corpusRecords().length; // corpus size
 ```
 */
function corpusRecords(): readonly LogRecord[] {
  return BOUNDARY_TOKENS.map(function toRecord(
    message,
    index,
  ): LogRecord {
    return {
      level: LEVELS[index % LEVELS.length] ?? 'info',
      message,
      timestamp: index,
    };
  },);
}

/**
 Records forming same-level runs, so grouping extends a run instead of
 opening one for every record.

 @returns Two records per level, adjacent.

 @example
 ```ts
 groupedRecords().length; // twice the level count
 ```
 */
function groupedRecords(): readonly LogRecord[] {
  return LEVELS.flatMap(function pair(level,): readonly LogRecord[] {
    return [
      {
        level,
        message: `${level} first`,
        timestamp: 0,
      },
      {
        level,
        message: `${level} second`,
        timestamp: 1,
      },
    ];
  },);
}

/**
 Writes records through a fresh console sink in one synchronous frame,
 then flushes it.

 @param records - Records to write; the corpus when omitted.

 @example
 ```ts
 await writeThrough({});
 ```
 */
async function writeThrough({ records = corpusRecords(), }: { readonly records?: readonly LogRecord[]; },): Promise<void> {
  /**
   Fresh sink so verbose detection runs again under the current
   environment.
   */
  const sink: Sink = sinks.createConsoleSink();
  await sink.verify();
  await Promise.all(records.map(function writeOne(record,): Promise<void> {
    return sink.write(record,);
  },),);
  if (sink.flush !== undefined)
    await sink.flush();
}

//endregion Records

//region Scenarios

/**
 Silent mode with warn suppressed.
 */
async function exerciseSilentMode(): Promise<void> {
  /**
   Verbose flag removed for the scope.
   */
  using _silent = withEnvironmentVariable({ name: 'MONOCHROMATIC_VERBOSE', },);
  /**
   Warn suppression on for the scope.
   */
  using _noWarn = withEnvironmentVariable({
    name: 'MONOCHROMATIC_WARN',
    value: 'false',
  },);
  await writeThrough({},);
}

/**
 Verbose mode through the environment, warn suppression off, with
 same-level runs so grouping extends a run.
 */
async function exerciseVerboseEnvironment(): Promise<void> {
  /**
   Verbose flag on for the scope.
   */
  using _verbose = withEnvironmentVariable({
    name: 'MONOCHROMATIC_VERBOSE',
    value: 'true',
  },);
  /**
   Warn suppression removed for the scope.
   */
  using _warn = withEnvironmentVariable({ name: 'MONOCHROMATIC_WARN', },);
  await writeThrough({},);
  await writeThrough({ records: groupedRecords(), },);
}

/**
 Verbose mode through `--verbose` on argv, then through a browser
 `window`, each with the environment flag removed.
 */
async function exerciseVerboseHosts(): Promise<void> {
  /**
   Verbose flag removed for the scope.
   */
  using _silent = withEnvironmentVariable({ name: 'MONOCHROMATIC_VERBOSE', },);
  {
    /**
     Flag appended for the scope.
     */
    using _flag = verboseArgv();
    await writeThrough({},);
  }
  {
    /**
     Browser window staged for the scope.
     */
    using _window = installGlobalValue({
      name: 'window',
      value: {},
    },);
    await writeThrough({},);
  }
}

/**
 A console method that throws, stderr that throws, and stderr that is
 absent, each in verbose mode so debug records take the stderr path.
 */
async function exerciseOutputFailures(): Promise<void> {
  /**
   Verbose flag on for every failure scenario.
   */
  using _verbose = withEnvironmentVariable({
    name: 'MONOCHROMATIC_VERBOSE',
    value: 'true',
  },);
  {
    /**
     `console.info` torn down for the scope.
     */
    using _broken = replacePropertyValue({
      target: console,
      name: 'info',
      value: explodeConsole,
    },);
    await writeThrough({},);
  }
  {
    /**
     stderr closed for the scope.
     */
    using _closed = replacePropertyValue({
      target: process.stderr,
      name: 'write',
      value: explodeStderr,
    },);
    await writeThrough({},);
  }
  {
    /**
     stderr absent for the scope.
     */
    using _absent = replacePropertyValue({
      target: process.stderr,
      name: 'write',
    },);
    await writeThrough({},);
  }
}

/**
 Hosts whose `process.env`, `process.argv`, or `process.stderr` throw on
 access: every probe takes its reporting path and the sink keeps working.
 */
async function exerciseHostileHosts(): Promise<void> {
  {
    /**
     `process.env` poisoned for the scope.
     */
    using _env = poisonProcessProperty({ name: 'env', },);
    await writeThrough({},);
  }
  {
    /**
     `process.argv` poisoned for the scope.
     */
    using _argv = poisonProcessProperty({ name: 'argv', },);
    await writeThrough({},);
  }
  {
    /**
     Verbose flag on so a debug run reaches the stderr probe.
     */
    using _verbose = withEnvironmentVariable({
      name: 'MONOCHROMATIC_VERBOSE',
      value: 'true',
    },);
    /**
     `process.stderr` poisoned for the scope.
     */
    using _stderr = poisonProcessProperty({ name: 'stderr', },);
    await writeThrough({},);
  }
}

/**
 Verify declines when the sample console method is not callable and when
 `queueMicrotask` is missing.
 */
async function exerciseVerifyDeclines(): Promise<void> {
  {
    /**
     `console.info` stripped for the scope.
     */
    using _stripped = replacePropertyValue({
      target: console,
      name: 'info',
    },);
    await sinks.createConsoleSink()
      .verify();
  }
  {
    /**
     `queueMicrotask` removed for the scope.
     */
    using _noMicrotask = replacePropertyValue({
      target: globalThis,
      name: 'queueMicrotask',
    },);
    await sinks.createConsoleSink()
      .verify();
  }
}

//endregion Scenarios

/**
 Runs every console scenario with console output silenced, then the
 neutralizer over the corpus.

 @example
 ```ts
 await exerciseConsoleSink();
 ```
 */
export async function exerciseConsoleSink(): Promise<void> {
  /**
   Console output silenced for every scenario.
   */
  using _quiet = quietConsole();
  await exerciseSilentMode();
  await exerciseVerboseEnvironment();
  await exerciseVerboseHosts();
  await exerciseOutputFailures();
  await exerciseHostileHosts();
  await exerciseVerifyDeclines();
  for (const token of BOUNDARY_TOKENS)
    neutralizeControlCharacters(token,);
}
