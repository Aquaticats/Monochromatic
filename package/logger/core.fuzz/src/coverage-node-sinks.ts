/**
 Coverage-driver scenarios over the file sink and its ancestor search, the
 browser-only factories evaluated under Node (they must decline cleanly),
 the noop sink, and the neutral default sink list.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  dirname,
  join,
} from 'node:path';

import {
  type LogRecord,
  type Sink,
  sinks,
} from '@monochromatic-dev/logger-core/ts';
import {
  createIndexedDbSink,
  createOpfsSink,
} from '@monochromatic-dev/logger-core/ts/browser.ts';
import { createDefaultSinks, } from '@monochromatic-dev/logger-core/ts/default-sinks.neutral.ts';
import {
  _findNodeModulesUp as findNodeModulesUp,
  _sweepLogDirectory as sweepLogDirectory,
  _userLogDirectory as userLogDirectory,
  createFileSink,
  DEFAULT_LOG_MAX_AGE_DAYS,
  DEFAULT_LOG_MAX_BYTES,
  DEFAULT_LOG_MAX_FILES,
  NO_LOG_RETENTION_SWEEP,
} from '@monochromatic-dev/logger-core/ts/node.ts';

import { BOUNDARY_TOKENS, } from './boundary-corpus.ts';

//region Fixtures

/**
 Absolute override a layout probe feeds the state-root variable.
 */
const ABSOLUTE_STATE_HOME = '/srv/monochromatic-state';

/**
 Relative override a layout probe proves refused, since only an absolute root
 may replace the default.
 */
const RELATIVE_STATE_HOME = 'relative/state';

/**
 Absolute local-application-data override a Windows layout probe feeds.
 */
const ABSOLUTE_LOCAL_APP_DATA = String.raw`C:\Users\coverage\AppData\Local`;

/**
 Relative local-application-data override a Windows layout probe proves
 refused, since only an absolute root may replace the default.
 */
const RELATIVE_LOCAL_APP_DATA = String.raw`AppData\Local`;

/**
 Serializer method a record answers with, so `JSON.stringify` reports no JSON
 value at all: a symbol has none.

 @returns Symbol, which the serializer drops.
 */
function noJsonValue(): symbol {
  return Symbol('JSON.stringify yields no value for a symbol',);
}

/**
 Directory the file sink creates under the nearest `node_modules`.
 */
const LOG_DIR_NAME = '.monochromatic';

/**
 Destination directory name a scenario selects explicitly.
 */
const EXPLICIT_LOG_DIRECTORY_NAME = 'explicit-logs';

/**
 Shape of the throwaway package the file sink runs in: no `node_modules`
 anywhere above (verify declines), an empty `node_modules` (verify
 succeeds), or a `node_modules` whose log directory name is taken by a
 file (verify fails while creating the directory).
 */
type PackageLayout = 'bare' | 'blocked-log-dir' | 'node-modules';

/**
 Entered throwaway package; disposing leaves and removes it.
 */
type ThrowawayPackage = AsyncDisposable & {
  readonly dir: string;
};

/**
 Builds one info record.

 @param message - Message body.

 @returns Record at a fixed timestamp.

 @example
 ```ts
 record({ message: 'x' });
 ```
 */
function record({ message, }: { readonly message: string; },): LogRecord {
  return {
    level: 'info',
    message,
    timestamp: 0,
  };
}

/**
 `stat` stand-in that always reports a missing path, so the ancestor search
 exhausts silently; always throws.
 */
function statAlwaysMissing(): never {
  throw Object.assign(
    new Error('ENOENT',),
    { code: 'ENOENT', },
  );
}

/**
 `stat` stand-in that always reports a permission failure, so the ancestor
 search reports an unexpected fault; always throws.
 */
function statAlwaysDenied(): never {
  throw Object.assign(
    new Error('EACCES',),
    { code: 'EACCES', },
  );
}

/**
 Accepts an ancestor-search fault report without keeping it; the report
 call is the branch under coverage.
 */
function ignoreReport(): void {
  // Reported faults are expected from the denying stand-in.
}

/**
 Writes before verify, verifies twice (the second call shares the memo),
 writes after, and flushes when the sink has a hook.

 @param sink - Sink to walk.

 @example
 ```ts
 await walkSink({ sink: createNoopSink() });
 ```
 */
async function walkSink({ sink, }: { readonly sink: Sink; },): Promise<void> {
  await sink.write(record({ message: 'before verify', },),);
  await Promise.all([
    sink.verify(),
    sink.verify(),
  ],);
  await sink.write(record({ message: 'after verify', },),);
  if (sink.flush !== undefined)
    await sink.flush();
}

/**
 Enters a fresh temporary directory laid out per `layout`; disposing
 returns to the previous working directory and removes it. The file sink
 resolves its log path from `process.cwd()`, so the layout decides which
 verify branch it takes.

 @param layout - Package shape to stage.

 @returns Entered package.

 @example
 ```ts
 await using pkg = await enterThrowawayPackage({ layout: 'node-modules' });
 ```
 */
async function enterThrowawayPackage({ layout, }: { readonly layout: PackageLayout; },): Promise<ThrowawayPackage> {
  /**
   Working directory to restore.
   */
  const original = process.cwd();
  /**
   Process environment, read once so a fallback root can be set and put back.
   */
  const environment = process.env;
  /**
   Fallback state root before this package was entered, restored on dispose.
   Pointing it into the package keeps a falling-back scenario off the
   account's real state root, so the gate does not depend on its contents.
   */
  const previousStateHome = environment.XDG_STATE_HOME;
  /**
   Log-directory override before this package was entered, restored on dispose.
   It outranks the `process.cwd()` discovery these scenarios rely on, so
   entering removes it for the scope and records stay in the staged package.
   */
  const previousLogDirectory = environment.MONOCHROMATIC_LOG_DIRECTORY;
  delete environment.MONOCHROMATIC_LOG_DIRECTORY;
  /**
   Fresh temporary root.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'logger-coverage-',
  ),);
  if (layout !== 'bare')
    await mkdir(join(
      dir,
      'node_modules',
    ),);
  if (layout === 'blocked-log-dir')
    await writeFile(
      join(
        dir,
        'node_modules',
        LOG_DIR_NAME,
      ),
      'a file where the log directory must go',
    );
  process.chdir(dir,);
  environment.XDG_STATE_HOME = join(
    dir,
    'state',
  );
  return {
    dir,
    async [Symbol.asyncDispose](): Promise<void> {
      process.chdir(original,);
      if (previousLogDirectory === undefined)
        delete environment.MONOCHROMATIC_LOG_DIRECTORY;
      else
        environment.MONOCHROMATIC_LOG_DIRECTORY = previousLogDirectory;
      if (previousStateHome === undefined)
        delete environment.XDG_STATE_HOME;
      else
        environment.XDG_STATE_HOME = previousStateHome;
      await rm(
        dir,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

//endregion Fixtures

//region Scenarios

/**
 File sink inside a staged package (an ancestor `node_modules` exists): the
 corpus lands as JSONL in that package.
 */
async function exerciseFileSinkAvailable(): Promise<void> {
  /**
   Staged package entered for the scope.
   */
  await using _pkg = await enterThrowawayPackage({ layout: 'node-modules', },);
  /**
   Sink resolving its log file under the staged package's `node_modules`.
   */
  const sink = createFileSink();
  await walkSink({ sink, },);
  await Promise.all(BOUNDARY_TOKENS.map(function writeToken(message,): Promise<void> {
    return sink.write(record({ message, },),);
  },),);
}

/**
 File sink from a directory with no `node_modules` anywhere above it:
 verify declines without a fault.
 */
async function exerciseFileSinkUnavailable(): Promise<void> {
  /**
   Bare directory entered for the scope.
   */
  await using _outside = await enterThrowawayPackage({ layout: 'bare', },);
  await walkSink({ sink: createFileSink(), },);
}

/**
 File sink whose project log directory cannot be created because a file holds
 its name: default selection reports one fallback and writes to verified user
 state instead.
 */
async function exerciseFileSinkBlockedProjectDirectory(): Promise<void> {
  /**
   Blocked package entered for the scope.
   */
  await using _blocked = await enterThrowawayPackage({ layout: 'blocked-log-dir', },);
  await walkSink({ sink: createFileSink(), },);
}

/**
 File sink with a caller-selected destination: verify probes that directory and
 returns it unchanged, so an explicit path never needs the ancestor search.
 */
async function exerciseFileSinkExplicitDirectory(): Promise<void> {
  /**
   Bare package entered for the scope, so only the explicit path can verify.
   */
  await using pkg = await enterThrowawayPackage({ layout: 'bare', },);
  /**
   Sink owning a caller-selected directory inside the package.
   */
  const sink = createFileSink({
    directory: join(
      pkg.dir,
      EXPLICIT_LOG_DIRECTORY_NAME,
    ),
  },);
  await walkSink({ sink, },);
  await Promise.all(BOUNDARY_TOKENS.map(function writeToken(message,): Promise<void> {
    return sink.write(record({ message, },),);
  },),);
}

/**
 File sink whose caller-selected destination cannot be probed: verify reports
 one internal error and declines, rather than silently writing elsewhere.
 */
async function exerciseFileSinkExplicitDirectoryFailure(): Promise<void> {
  /**
   Bare package entered for the scope.
   */
  await using pkg = await enterThrowawayPackage({ layout: 'bare', },);
  /**
   Regular file holding the name the destination directory must take.
   */
  const blockedPath = join(
    pkg.dir,
    'not-a-directory',
  );
  await writeFile(
    blockedPath,
    'a file where the destination must go',
  );
  /**
   Sink whose destination sits below that file, so creating it fails.
   */
  const sink = createFileSink({
    directory: join(
      blockedPath,
      EXPLICIT_LOG_DIRECTORY_NAME,
    ),
  },);
  await walkSink({ sink, },);
}

/**
 File sink switched off through its environment: verify declines before any
 filesystem access, writes stay no-ops, and flush has no sweep to settle.
 */
async function exerciseFileSinkDisabled(): Promise<void> {
  await walkSink({
    sink: createFileSink({ environment: { MONOCHROMATIC_LOG_FILE: 'off', }, },),
  },);
}

/**
 File sink keeping a caller-owned destination unswept: verify starts no
 retention sweep, so flush has nothing to settle.
 */
async function exerciseFileSinkWithoutRetentionSweep(): Promise<void> {
  /**
   Bare package entered for the scope.
   */
  await using pkg = await enterThrowawayPackage({ layout: 'bare', },);
  await walkSink({
    sink: createFileSink({
      directory: join(
        pkg.dir,
        EXPLICIT_LOG_DIRECTORY_NAME,
      ),
      retention: NO_LOG_RETENTION_SWEEP,
    },),
  },);
}

/**
 File sink handed a record its serializer cannot express: the serialization
 error is reported and the write settles, so one record never wedges the queue.
 */
async function exerciseFileSinkSerializationFailure(): Promise<void> {
  /**
   Bare package entered for the scope.
   */
  await using pkg = await enterThrowawayPackage({ layout: 'bare', },);
  /**
   Sink whose explicit destination verified, so a record reaches its serializer.
   */
  const sink = createFileSink({
    directory: join(
      pkg.dir,
      EXPLICIT_LOG_DIRECTORY_NAME,
    ),
  },);
  await sink.verify();
  await sink.flush();
  /**
   Record `JSON.stringify` reduces to no JSON value at all, because a symbol
   has none: a boundary input of the serializer, not a stand-in for any
   program's output.
   */
  const recordWithoutJsonValue: LogRecord & { toJSON: () => symbol; } = {
    level: 'info',
    message: 'a record no serializer can express',
    timestamp: 0,
    toJSON: noJsonValue,
  };
  await sink.write(recordWithoutJsonValue,);
}

/**
 File sink whose log directory vanishes after verify: the append fails and
 reports, and the sink stays usable.
 */
async function exerciseFileSinkAppendFailure(): Promise<void> {
  /**
   Package entered for the scope.
   */
  await using pkg = await enterThrowawayPackage({ layout: 'node-modules', },);
  /**
   Sink whose log file lives under the package.
   */
  const sink = createFileSink();
  await sink.verify();
  await sink.flush();
  await rm(
    join(
      pkg.dir,
      'node_modules',
      LOG_DIR_NAME,
    ),
    {
      force: true,
      recursive: true,
    },
  );
  await sink.write(record({ message: 'appended after the directory vanished', },),);
}

/**
 Retention sweep twice in one instant over one staged destination: the second
 sweep sees the fresh stamp and takes the throttle return, independent of any
 log directory left behind by an earlier run.
 */
async function exerciseRetentionSweepThrottle(): Promise<void> {
  /**
   Bare package entered so only the staged destination participates.
   */
  await using pkg = await enterThrowawayPackage({ layout: 'bare', },);
  /**
   Destination directory owned by this scenario.
   */
  const directory = join(
    pkg.dir,
    EXPLICIT_LOG_DIRECTORY_NAME,
  );
  await mkdir(directory, { recursive: true, },);
  /**
   Sweep instant shared by both calls, so the stamp is fresh by construction.
   */
  const now = Date.now();
  /**
   Retention bounds wide enough that the empty destination needs no deletion.
   */
  const policy = {
    maxAgeDays: DEFAULT_LOG_MAX_AGE_DAYS,
    maxBytes: DEFAULT_LOG_MAX_BYTES,
    maxFiles: DEFAULT_LOG_MAX_FILES,
  };
  await sweepLogDirectory({
    directory,
    policy,
    now,
  },);
  await sweepLogDirectory({
    directory,
    policy,
    now,
  },);
}

/**
 Ancestor search with the real `stat`, a `stat` that always misses, and a
 `stat` that always denies.
 */
async function exerciseAncestorSearch(): Promise<void> {
  await findNodeModulesUp({
    cwd: import.meta.dirname,
    dirname,
    join,
    stat,
  },);
  await findNodeModulesUp({
    cwd: import.meta.dirname,
    dirname,
    join,
    reportError: ignoreReport,
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- The stand-in only throws; the search never reads a result from it.
    stat: statAlwaysMissing as unknown as typeof stat,
  },);
  await findNodeModulesUp({
    cwd: import.meta.dirname,
    dirname,
    join,
    reportError: ignoreReport,
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- The stand-in only throws; the search never reads a result from it.
    stat: statAlwaysDenied as unknown as typeof stat,
  },);
}

/**
 Fallback log layout on every supported platform, including both override
 rules: an absolute root replaces the default and a relative one is refused.
 Path arithmetic only, so no directory is created or probed.
 */
function exerciseFallbackLogLayouts(): void {
  userLogDirectory({
    environment: {},
    platform: 'linux',
  },);
  userLogDirectory({
    environment: { XDG_STATE_HOME: ABSOLUTE_STATE_HOME, },
    platform: 'linux',
  },);
  userLogDirectory({
    environment: { XDG_STATE_HOME: RELATIVE_STATE_HOME, },
    platform: 'linux',
  },);
  userLogDirectory({
    environment: {},
    platform: 'darwin',
  },);
  userLogDirectory({
    environment: { LOCALAPPDATA: ABSOLUTE_LOCAL_APP_DATA, },
    platform: 'win32',
  },);
  userLogDirectory({
    environment: { LOCALAPPDATA: RELATIVE_LOCAL_APP_DATA, },
    platform: 'win32',
  },);
}

/**
 Browser-only factories under Node decline at verify and drop writes; the
 noop sink accepts everything; the neutral default list builds.
 */
async function exerciseOtherFactories(): Promise<void> {
  await walkSink({ sink: createIndexedDbSink(), },);
  await walkSink({ sink: createOpfsSink(), },);
  await walkSink({ sink: sinks.createNoopSink(), },);
  createDefaultSinks();
}

//endregion Scenarios

/**
 Runs every Node sink scenario in order.

 @example
 ```ts
 await exerciseNodeSinks();
 ```
 */
export async function exerciseNodeSinks(): Promise<void> {
  await exerciseFileSinkAvailable();
  await exerciseFileSinkUnavailable();
  await exerciseFileSinkBlockedProjectDirectory();
  await exerciseFileSinkAppendFailure();
  await exerciseRetentionSweepThrottle();
  await exerciseFileSinkExplicitDirectory();
  await exerciseFileSinkExplicitDirectoryFailure();
  await exerciseFileSinkDisabled();
  await exerciseFileSinkWithoutRetentionSweep();
  await exerciseFileSinkSerializationFailure();
  await exerciseAncestorSearch();
  exerciseFallbackLogLayouts();
  await exerciseOtherFactories();
}
