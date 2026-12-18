/**
 Compares every Pants target the generator emits for one package or the root
 against `task-run` on the same commit, each runner in a fresh copy of the
 checkout.

 The comparison snapshots both copies after the run and reports files whose
 contents differ. Differences that are only an absolute copy path or a
 generated timestamp are named separately from real differences, using the
 same text with each copy root replaced by a placeholder and timestamp tokens
 replaced by another placeholder.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-returns-check -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-magic-numbers -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-await-in-loop -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable eslint/max-lines -- scoped suppression justified in README.md */

import {
  spawn,
} from 'node:child_process';
import {
  createHash,
} from 'node:crypto';
import {
  createReadStream,
  type Dirent,
} from 'node:fs';
import {
  chmod,
  copyFile,
  lstat,
  mkdir,
  mkdtemp,
  open,
  readFile,
  readdir,
  readlink,
  realpath,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  basename,
  dirname,
  isAbsolute,
  join,
  relative,
  resolve as resolvePath,
  sep,
} from 'node:path';

import {
  writeBuilds,
} from './commands.ts';
import {
  findRepositoryRoot,
  generateRepository,
} from './repository.ts';
import type {
  TaskPlan,
} from './types.ts';
import {
  targetName,
} from './words.ts';

//region Constants

/**
 Directory names never walked or compared because they hold checkout metadata,
 tool caches, dependency links, Cargo build outputs or the Pants work directory.
 */
const IGNORED_DIRECTORIES = new Set([
  '.cache',
  '.git',
  '.pants.d',
  'node_modules',
  'target',
]);

/**
 Path prefix of Pants' export materialization, which is not a task's own file.
 */
const PANTS_EXPORT_PREFIX = 'dist/codegen/';

/**
 Directory names not searched for nested dependency link trees.
 */
const UNSEARCHED_DIRECTORY_NAMES = new Set([
  '.cache',
  '.git',
  '.pants.d',
  '.turbo',
  'build',
  'coverage',
  'dist',
  'target',
]);

/**
 Directory names not searched for package build output folders.
 */
const UNSEARCHED_FOR_BUILD_OUTPUTS_NAMES = new Set([
  '.cache',
  '.git',
  '.pants.d',
  '.turbo',
  'build',
  'coverage',
  'node_modules',
]);

/**
 Trailing comment pnpm writes in its command shims with the target it runs.
 */
const CMD_SHIM_TARGET_MARKER = '# cmd-shim-target=';

/**
 Default time allowed to a watch task, in seconds, before the comparison ends it.
 */
export const DEFAULT_WATCH_TIMEOUT_SECONDS = 15;

/**
 Grace period after a timeout signal before the process group is killed, in milliseconds.
 */
const KILL_GRACE_MILLISECONDS = 2_000;

/**
 Largest file read for path and timestamp classification, in bytes.
 */
const MAX_CLASSIFIABLE_FILE_BYTES = 4 * 1_024
  * 1_024;

/**
 Status reported by the shell for a command ended by a timeout.
 */
const TIMED_OUT_STATUS = 124;

/**
 Exit status Pants' command-line process returns when an adhoc tool fails.
 */
const PANTS_ENGINE_FAILURE_EXIT = 1;

//endregion Constants

//region Types

/**
 How one file changed from the copy's baseline.
 */
export type FileChangeState = 'unchanged' | 'changed' | 'added' | 'removed';

/**
 Whether a difference is only a copy path, a timestamp, both, or a real difference.
 */
export type FileDifferenceClassification =
  | 'real'
    | 'absolute-path-only'
    | 'timestamp-only'
    | 'absolute-path-and-timestamp-only';

/**
 One file whose content differs between the two runner copies.
 */
export type CompareFileDifference = {
  /**
   Repository-relative path of the file.
   */
  readonly path: string;
  /**
   Change state in the task-run copy.
   */
  readonly taskRun: FileChangeState;
  /**
   Change state in the Pants copy.
   */
  readonly pants: FileChangeState;
  /**
   How the two contents differ.
   */
  readonly classification: FileDifferenceClassification;
};

/**
 Outcome of comparing one generated task.
 */
export type CompareTaskResult = {
  /**
   Mise task name of the compared task.
   */
  readonly taskName: string;
  /**
   Mise task spec, with `//package/<path>:` or `//:` before the task name.
   */
  readonly spec: string;
  /**
   Pants target address of the compared task.
   */
  readonly address: string;
  /**
   Whether the task was compared or is marked unsupported.
   */
  readonly status: 'compared' | 'unsupported';
  /**
   Exit status of the task-run arm, or null when it did not exit.
   */
  readonly taskRunExit: number | null;
  /**
   Exit status of the Pants arm, or null when it did not exit.
   */
  readonly pantsExit: number | null;
  /**
   Whether the task-run arm was ended by the comparison timeout.
   */
  readonly taskRunTimedOut: boolean;
  /**
   Whether the Pants arm was ended by the comparison timeout.
   */
  readonly pantsTimedOut: boolean;
  /**
   Files that differ after the two arms ran.
   */
  readonly differences: readonly CompareFileDifference[];
  /**
   Reason the generator marks the task unsupported.
   */
  readonly unsupportedReason?: string;
  /**
   Log path for the task-run arm.
   */
  readonly taskRunLog?: string;
  /**
   Log path for the Pants arm.
   */
  readonly pantsLog?: string;
};

/**
 Complete comparison report.
 */
export type CompareResult = {
  /**
   Scope compared, a package path or `root`.
   */
  readonly scope: string;
  /**
   Per-task comparison results in generator order.
   */
  readonly tasks: readonly CompareTaskResult[];
  /**
   Whether any compared task had a status mismatch or a real file difference.
   */
  readonly mismatched: boolean;
};

/**
 Options for running the comparison.
 */
export type CompareOptions = {
  /**
   Source checkout whose HEAD commit is copied for both arms.
   */
  readonly rootDir: string;
  /**
   Repository-relative package path to compare, or null for the root tasks.
   */
  readonly packagePath: string | null;
  /**
   Task-name filters, each an exact name or a prefix ending in `*`.
   */
  readonly only?: readonly string[];
  /**
   Directory under which the temporary fresh copies are created.
   */
  readonly workDir: string;
  /**
   Directory for per-arm logs, or omitted to put them under the temporary work directory.
   */
  readonly logDir?: string;
  /**
   Maximum seconds one non-watch arm may run, or omitted to use the plan timeout.
   */
  readonly timeoutSeconds?: number;
  /**
   Maximum seconds one watch arm may run.
   */
  readonly watchTimeoutSeconds?: number;
  /**
   Executable invoked for the task-run arm, or omitted to run the copy's task CLI source with node.
   */
  readonly taskRunCommand?: string;
  /**
   Executable invoked for the Pants arm.
   */
  readonly pantsCommand?: string;
};

/**
 Snapshot entry for one path after a run.
 */
type SnapshotEntry =
  | {
    readonly kind: 'file';
    readonly hash: string;
    readonly size: number;
  }
    | {
      readonly kind: 'symlink';
      readonly target: string;
    };

/**
 Result of running one child command.
 */
type CommandRun = {
  readonly exit: number | null;
  readonly timedOut: boolean;
  readonly signal: string | null;
  readonly startError?: string;
};

//endregion Types

//region Text classification

/**
 Replace occurrences of each copy root with one placeholder.

 @param text - file text

 @param root - absolute copy root

 @returns text with the root replaced
 */
function replaceRoot({
  text,
  root,
}: {
  readonly text: string;
  readonly root: string;
},): string {
  /**
   normalized value computed for this task.
   */
  const normalized = root.endsWith(sep,) ? root.slice(
    0,
    -1,
  ) : root;
  return text.split(normalized,)
    .join('<COPY_ROOT>',);
}

/**
 Replace timestamp tokens with one placeholder, keeping their key labels.

 @param text - file text

 @returns text with timestamp values replaced
 */
export function normalizeTimestamps(text: string,): string {
  return text
    .replaceAll(
    /\b\d{4}-\d{2}-\d{2}[T ]\d{2}[:-]\d{2}[:-]\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})?\b/gu,
    '<TIMESTAMP>',
    )
    .replaceAll(
    /\b(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun), \d{2} (?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) \d{4} \d{2}:\d{2}:\d{2} GMT\b/gu,
    '<TIMESTAMP>',
    )
    .replaceAll(
    /\b\d{4}-\d{2}-\d{2}\b/gu,
    '<TIMESTAMP>',
    )
    .replaceAll(
    /(?<prefix>["']?(?:mtime|timestamp|builtAt|generatedAt|createdAt|updatedAt)["']?\s*[:=]\s*)["']?\d+(?:\.\d+)?["']?/giu,
    '$<prefix><TIMESTAMP>',
    );
}

/**
 Classify two differing texts by whether only copy paths or timestamps differ.

 @param leftText - text from the first copy

 @param rightText - text from the second copy

 @param leftRoot - absolute root of the first copy

 @param rightRoot - absolute root of the second copy

 @returns classification of the difference
 */
export function classifyTextDifference({
  leftText,
  rightText,
  leftRoot,
  rightRoot,
}: {
  readonly leftText: string;
  readonly rightText: string;
  readonly leftRoot: string;
  readonly rightRoot: string;
},): FileDifferenceClassification {
  /**
   leftPath value computed for this task.
   */
  const leftPath = replaceRoot({
    text: leftText,
    root: leftRoot,
  },);
  /**
   rightPath value computed for this task.
   */
  const rightPath = replaceRoot({
    text: rightText,
    root: rightRoot,
  },);
  if (leftPath === rightPath) {
    return 'absolute-path-only';
  }
  /**
   leftNormalized value computed for this task.
   */
  const leftNormalized = normalizeTimestamps(leftPath,);
  /**
   rightNormalized value computed for this task.
   */
  const rightNormalized = normalizeTimestamps(rightPath,);
  if (leftNormalized === rightNormalized) {
    /**
     pathChanged value computed for this task.
     */
    const pathChanged = (leftPath !== leftText) || (rightPath !== rightText);
    return pathChanged ? 'absolute-path-and-timestamp-only' : 'timestamp-only';
  }
  return 'real';
}

//endregion Text classification

//region Process execution

/**
 Kill a child and its process group.

 @param child - started child process

 @param signal - signal to send

 @returns nothing
 */
function killChildGroup({
  child,
  signal,
}: {
  readonly child: ReturnType<typeof spawn>;
  readonly signal: NodeJS.Signals;
},): void {
  if ((child.pid === undefined) || child.killed) {
    return;
  }
  if (process.platform === 'win32') {
    child.kill(signal,);
    return;
  }
  try {
    process.kill(
      -child.pid,
      signal,
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ESRCH') {
      child.kill(signal,);
    }
  }
}

/**
 Run one child command with its output written to a log file and an optional deadline.

 @param command - executable to start

 @param args - argument words

 @param cwd - working directory

 @param env - process environment

 @param logPath - file receiving combined standard output and error

 @param timeoutSeconds - deadline in seconds, or null for no comparison deadline

 @returns exit status, timeout and start error
 */
async function runCommand({
  command,
  args,
  cwd,
  env,
  logPath,
  timeoutSeconds,
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly env: NodeJS.ProcessEnv;
  readonly logPath: string;
  readonly timeoutSeconds: number | null;
},): Promise<CommandRun> {
  await mkdir(
    dirname(logPath,),
    { recursive: true, },
  );
  /**
   log value computed for this task.
   */
  const log = await open(
    logPath,
    'w',
  );
  /**
   child value computed for this task.
   */
  const child = spawn(
    command,
    [...args,],
    {
      cwd,
      env,
      detached: process.platform !== 'win32',
      stdio: [
        'ignore',
        log.fd,
        log.fd,
      ],
    },
  );
  /**
   timedOut value computed for this task.
   */
  let timedOut = false;
  /**
   killTimer value computed for this task.
   */
  let killTimer: ReturnType<typeof setTimeout> | undefined = undefined;
  /**
   timeoutTimer value computed for this task.
   */
  const timeoutTimer = timeoutSeconds === null
    ? undefined
    : setTimeout(
      function timeOut(): void {
        timedOut = true;
        killChildGroup({
          child,
          signal: 'SIGTERM',
        },);
        killTimer = setTimeout(
          function forceKill(): void {
            killChildGroup({
              child,
              signal: 'SIGKILL',
            },);
          },
          KILL_GRACE_MILLISECONDS,
        );
      },
      Math.max(
        0,
        timeoutSeconds,
      ) * 1_000,
    );
  /**
   state value computed for this task.
   */
  const state: {
    startError?: string;
  } = {};
  /**
   exit value computed for this task.
   */
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through an event; this bridge resolves once, which PP1 allows at a callback-API boundary.
  const exit = await new Promise<number | null>(function waitForChild(resolve,) {
    child.once(
      'error',
      function onError(error: unknown,): void {
        state.startError = String(error,);
        resolve(null,);
      },
    );
    child.once(
      'close',
      function onClose(code: number | null,): void {
        resolve(code,);
      },
    );
  },);
  if (timeoutTimer !== undefined) {
    clearTimeout(timeoutTimer,);
  }
  if (killTimer !== undefined) {
    clearTimeout(killTimer,);
  }
  await log.close();
  return {
    exit: timedOut ? TIMED_OUT_STATUS : exit,
    timedOut,
    signal: child.signalCode,
    ...(state.startError === undefined ? {} : { startError: state.startError, }),
  };
}

/**
 Run git and return its exit status and output.

 @param args - git argument words

 @param cwd - working directory

 @returns exit status and combined output
 */
async function gitCommand({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<{
  readonly exit: number | null;
  readonly output: string;
}> {
  /**
   child value computed for this task.
   */
  const child = spawn(
    'git',
    [...args,],
    {
      cwd,
      env: {
        ...process.env,
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        GIT_TERMINAL_PROMPT: '0',
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   chunks value computed for this task.
   */
  const chunks: Buffer[] = [];
  child.stdout
    ?.on(
    'data',
    function collect(chunk: Buffer,): void {
      chunks.push(chunk,);
    },
    );
  child.stderr
    ?.on(
    'data',
    function collect(chunk: Buffer,): void {
      chunks.push(chunk,);
    },
    );
  /**
   exit value computed for this task.
   */
  // oxlint-disable-next-line promise/avoid-new -- git is a child process reporting its end through an event; this bridge resolves once, which PP1 allows at a callback-API boundary.
  const exit = await new Promise<number | null>(function waitForGit(resolve,) {
    child.once(
      'error',
      function onError(): void {
        resolve(null,);
      },
    );
    child.once(
      'close',
      function onClose(code: number | null,): void {
        resolve(code,);
      },
    );
  },);
  return {
    exit,
    output: Buffer.concat(chunks,)
      .toString('utf8',),
  };
}

//endregion Process execution

//region Leftover processes

/**
 Kill every process whose working directory is inside one of the given roots.

 A task ended by the comparison deadline can leave descendants that escaped
 the killed process group, such as Pants sandbox processes or a watch build;
 killing them keeps them from writing into a copy while it is snapshotted or
 removed.

 @param roots - absolute directory roots whose processes to kill

 @returns nothing
 */
async function killProcessesUnderRoots({ roots }: {
  readonly roots: readonly string[];
},): Promise<void> {
  if (process.platform !== 'linux') {
    return;
  }
  /**
   Numeric entries of the process table.
   */
  let entries: string[] = [];
  try {
    entries = await readdir('/proc',);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
      throw error;
    }
    return;
  }
  /**
   Paths normalized without a trailing separator, one per root.
   */
  const normalizedRoots = roots.map(function withoutTrailingSep(root: string,) {
    return root.endsWith(sep,) ? root.slice(
      0,
      -1,
    ) : root;
  },);
  for (const entry of entries) {
    if (!/^\d+$/u.test(entry,)) {
      continue;
    }
    /**
     Process identifier parsed from the directory name.
     */
    const pid = Number(entry,);
    if (pid === process.pid) {
      continue;
    }
    /**
     Absolute working directory of the process, or null when unreadable.
     */
    let cwd: string | null = null;
    try {
      cwd = await readlink(`/proc/${entry}/cwd`,);
    }
    catch (error) {
      if (((error as NodeJS.ErrnoException).code !== 'ENOENT')
        && ((error as NodeJS.ErrnoException).code !== 'ESRCH')
        && ((error as NodeJS.ErrnoException).code !== 'EACCES')
        && ((error as NodeJS.ErrnoException).code !== 'EPERM')) {
        throw error;
      }
      cwd = null;
    }
    if (cwd === null) {
      continue;
    }
    /**
     Whether the working directory lies inside one of the roots.
     */
    const inside = normalizedRoots.some(function containsRoot(root: string,) {
      return (cwd === root) || cwd.startsWith(`${root}${sep}`,);
    },);
    if (!inside) {
      continue;
    }
    try {
      process.kill(
        pid,
        'SIGKILL',
      );
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== 'ESRCH') {
        throw error;
      }
    }
  }
}

//endregion Leftover processes

//region Fresh copies

/**
 Resolve one symbolic link copied from the source checkout as a link inside the
 fresh copy for targets within the source, and as an absolute link otherwise.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @param sourcePath - link path in the source checkout

 @param destPath - link path in the fresh copy

 @returns nothing
 */
async function copySymlink({
  sourceRoot,
  destRoot,
  sourcePath,
  destPath,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly sourcePath: string;
  readonly destPath: string;
},): Promise<void> {
  /**
   rawTarget value computed for this task.
   */
  const rawTarget = await readlink(sourcePath,);
  /**
   resolvedTarget value computed for this task.
   */
  const resolvedTarget = resolvePath(
    dirname(sourcePath,),
    rawTarget,
  );
  /**
   relativeTarget value computed for this task.
   */
  const relativeTarget = relative(
    sourceRoot,
    resolvedTarget,
  );
  /**
   insideSource value computed for this task.
   */
  const insideSource = (relativeTarget === '')
    || ((relativeTarget !== '..')
      && (!relativeTarget.startsWith(`..${sep}`,))
      && (!isAbsolute(relativeTarget,)));
  /**
   target value computed for this task.
   */
  let target = '';
  if (insideSource) {
    target = relative(
      dirname(destPath,),
      join(
        destRoot,
        relativeTarget,
      ),
    );
  }
  else {
    try {
      target = await realpath(resolvedTarget,);
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
        throw error;
      }
      target = resolvedTarget;
    }
  }
  await symlink(
    target,
    destPath,
  );
}

/**
 Rewrite one pnpm command shim's relative target so it resolves from the fresh
 copy instead of the source checkout.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @param sourcePath - shim path in the source checkout

 @param destPath - shim path in the fresh copy

 @returns rewritten shim text, or null when the file is not a command shim
 */
async function rewrittenCmdShimTextOf({
  sourceRoot,
  destRoot,
  sourcePath,
  destPath,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly sourcePath: string;
  readonly destPath: string;
},): Promise<string | null> {
  /**
   sourceText value computed for this task.
   */
  const sourceText = await readFile(
    sourcePath,
    'utf8',
  );
  /**
   markerIndex value computed for this task.
   */
  const markerIndex = sourceText.lastIndexOf(CMD_SHIM_TARGET_MARKER,);
  if (markerIndex === (-1)) {
    return null;
  }
  /**
   lineEnd value computed for this task.
   */
  const lineEnd = sourceText.indexOf(
    '\n',
    markerIndex,
  );
  /**
   rawTargetSlice value computed for this task.
   */
  const rawTargetSlice = sourceText.slice(
    markerIndex + CMD_SHIM_TARGET_MARKER.length,
    lineEnd === (-1) ? undefined : lineEnd,
  );
  /**
   rawTarget value computed for this task.
   */
  const rawTarget = rawTargetSlice.trim();
  if (rawTarget === '') {
    return null;
  }
  /**
   sourceDir value computed for this task.
   */
  const sourceDir = dirname(sourcePath,);
  /**
   sourceTarget value computed for this task.
   */
  const sourceTarget = isAbsolute(rawTarget,)
    ? rawTarget
    : resolvePath(
      sourceDir,
      rawTarget,
    );
  /**
   relativeSourceTarget value computed for this task.
   */
  const relativeSourceTarget = relative(
    sourceRoot,
    sourceTarget,
  );
  /**
   insideSource value computed for this task.
   */
  const insideSource = (relativeSourceTarget === '')
    || ((relativeSourceTarget !== '..')
      && (!relativeSourceTarget.startsWith(`..${sep}`,))
      && (!isAbsolute(relativeSourceTarget,)));
  /**
   destTarget value computed for this task.
   */
  const destTarget = insideSource
    ? join(
      destRoot,
      relativeSourceTarget,
    )
    : sourceTarget;
  /**
   oldRelative value computed for this task.
   */
  const oldRelative = relative(
    sourceDir,
    sourceTarget,
  )
    .split(sep,)
    .join('/',);
  /**
   newRelative value computed for this task.
   */
  const newRelative = relative(
    dirname(destPath,),
    destTarget,
  )
    .split(sep,)
    .join('/',);
  if (oldRelative === newRelative) {
    return sourceText;
  }
  return sourceText.replaceAll(
    `'${oldRelative}'`,
    `'${newRelative}'`,
  );
}

/**
 Copy one regular file, rewriting pnpm command shim targets for the new location.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @param sourcePath - source file

 @param destPath - destination file

 @returns nothing
 */
async function copyRegularFile({
  sourceRoot,
  destRoot,
  sourcePath,
  destPath,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly sourcePath: string;
  readonly destPath: string;
},): Promise<void> {
  /**
   shimText value computed for this task.
   */
  const shimText = basename(dirname(sourcePath,),) === '.bin'
    ? await rewrittenCmdShimTextOf({
      sourceRoot,
      destRoot,
      sourcePath,
      destPath,
    },)
    : null;
  await (shimText === null
    ? copyFile(
      sourcePath,
      destPath,
    )
    : writeFile(
      destPath,
      shimText,
    ));
  /**
   metadata value computed for this task.
   */
  const metadata = await lstat(sourcePath,);
  await chmod(
    destPath,
    metadata.mode,
  );
}

/**
 Copy a directory tree preserving links as described by {@link copySymlink}.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @param sourcePath - source directory

 @param destPath - destination directory

 @returns nothing
 */
async function copyDirectoryTree({
  sourceRoot,
  destRoot,
  sourcePath,
  destPath,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
  readonly sourcePath: string;
  readonly destPath: string;
},): Promise<void> {
  await mkdir(
    destPath,
    { recursive: true, },
  );
  /**
   entries value computed for this task.
   */
  const entries = (await readdir(
    sourcePath,
    { withFileTypes: true, },
  ))
    .toSorted(function byName(
      left,
      right,
    ) {
      return left.name
        .localeCompare(right.name,);
    },);
  for (const entry of entries) {
    /**
     from value computed for this task.
     */
    const from = join(
      sourcePath,
      entry.name,
    );
    /**
     to value computed for this task.
     */
    const to = join(
      destPath,
      entry.name,
    );
    if (entry.isSymbolicLink()) {
      await copySymlink({
        sourceRoot,
        destRoot,
        sourcePath: from,
        destPath: to,
      },);
    }
    else if (entry.isDirectory()) {
      await copyDirectoryTree({
        sourceRoot,
        destRoot,
        sourcePath: from,
        destPath: to,
      },);
    }
    else if (entry.isFile()) {
      await copyRegularFile({
        sourceRoot,
        destRoot,
        sourcePath: from,
        destPath: to,
      },);
    }
  }
}

/**
 List every package folder's node_modules directory plus the root one.

 @param sourceRoot - source checkout root

 @returns repository-relative node_modules directories that exist
 */
async function nodeModulesDirectories(sourceRoot: string,): Promise<string[]> {
  /**
   found value computed for this task.
   */
  const found: string[] = [];
  /**
   rootModules value computed for this task.
   */
  const rootModules = join(
    sourceRoot,
    'node_modules',
  );
  try {
    await lstat(rootModules,);
    found.push('node_modules',);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
      throw error;
    }
  }
  /**
   stack value computed for this task.
   */
  const stack: string[] = ['package',];
  while (stack.length > 0) {
    /**
     relativeDir value computed for this task.
     */
    const relativeDir = stack.pop();
    if (relativeDir === undefined) {
      continue;
    }
    /**
     entries value computed for this task.
     */
    let entries: Dirent[] = [];
    try {
      entries = await readdir(
        join(
          sourceRoot,
          relativeDir,
        ),
        { withFileTypes: true, },
      );
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
        continue;
      }
      throw error;
    }
    for (const entry of entries) {
      if (!entry.isDirectory()) {
        continue;
      }
      /**
       childRelative value computed for this task.
       */
      const childRelative = join(
        relativeDir,
        entry.name,
      );
      if (entry.name === 'node_modules') {
        try {
          await lstat(join(
            sourceRoot,
            childRelative,
          ),);
          found.push(childRelative,);
        }
        catch (error) {
          if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
            throw error;
          }
        }
        continue;
      }
      if (UNSEARCHED_DIRECTORY_NAMES.has(entry.name,)) {
        continue;
      }
      stack.push(childRelative,);
    }
  }
  return found;
}

/**
 Copy every dependency link tree from the source checkout into a fresh copy.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @returns nothing
 */
async function copyNodeModules({
  sourceRoot,
  destRoot,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
},): Promise<void> {
  for (const relativePath of await nodeModulesDirectories(sourceRoot,)) {
    /**
     sourcePath value computed for this task.
     */
    const sourcePath = join(
      sourceRoot,
      relativePath,
    );
    /**
     destPath value computed for this task.
     */
    const destPath = join(
      destRoot,
      relativePath,
    );
    /**
     metadata value computed for this task.
     */
    const metadata = await lstat(sourcePath,);
    if (metadata.isDirectory()) {
      await copyDirectoryTree({
        sourceRoot,
        destRoot,
        sourcePath,
        destPath,
      },);
    }
    else if (metadata.isSymbolicLink()) {
      await copySymlink({
        sourceRoot,
        destRoot,
        sourcePath,
        destPath,
      },);
    }
  }
}

/**
 List every package build output `dist` or `target` folder in the source checkout.

 @param sourceRoot - source checkout root

 @returns repository-relative build output directories that exist
 */
async function buildOutputDirectories(sourceRoot: string,): Promise<string[]> {
  /**
   found value computed for this task.
   */
  const found: string[] = [];
  /**
   stack value computed for this task.
   */
  const stack: string[] = ['package',];
  while (stack.length > 0) {
    /**
     relativeDir value computed for this task.
     */
    const relativeDir = stack.pop();
    if (relativeDir === undefined) {
      continue;
    }
    /**
     entries value computed for this task.
     */
    let entries: Dirent[] = [];
    try {
      entries = await readdir(
        join(
          sourceRoot,
          relativeDir,
        ),
        { withFileTypes: true, },
      );
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
        continue;
      }
      throw error;
    }
    for (const entry of entries) {
      if (!entry.isDirectory()) {
        continue;
      }
      /**
       childRelative value computed for this task.
       */
      const childRelative = join(
        relativeDir,
        entry.name,
      );
      if ((entry.name === 'dist') || (entry.name === 'target')) {
        found.push(childRelative,);
        continue;
      }
      if (UNSEARCHED_FOR_BUILD_OUTPUTS_NAMES.has(entry.name,)) {
        continue;
      }
      stack.push(childRelative,);
    }
  }
  return found;
}

/**
 Copy every package build output folder (`dist` and Cargo's `target`) from the
 source checkout into a fresh copy, so both arms start from the built tree the
 project's rule asks for and Cargo does not compile dependencies again for each
 task of a comparison.

 @param sourceRoot - source checkout root

 @param destRoot - fresh copy root

 @returns nothing
 */
async function copyBuildOutputs({
  sourceRoot,
  destRoot,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
},): Promise<void> {
  for (const relativePath of await buildOutputDirectories(sourceRoot,)) {
    /**
     sourcePath value computed for this task.
     */
    const sourcePath = join(
      sourceRoot,
      relativePath,
    );
    /**
     destPath value computed for this task.
     */
    const destPath = join(
      destRoot,
      relativePath,
    );
    /**
     metadata value computed for this task.
     */
    const metadata = await lstat(sourcePath,);
    if (metadata.isDirectory()) {
      await copyDirectoryTree({
        sourceRoot,
        destRoot,
        sourcePath,
        destPath,
      },);
    }
    else if (metadata.isSymbolicLink()) {
      await copySymlink({
        sourceRoot,
        destRoot,
        sourcePath,
        destPath,
      },);
    }
  }
}

/**
 Create a fresh copy of the source HEAD commit and prepare its generated files,
 dependency links and build outputs.

 @param sourceRoot - source checkout root

 @param destRoot - directory to create for the copy

 @returns nothing
 */
async function createFreshCopy({
  sourceRoot,
  destRoot,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
},): Promise<void> {
  /**
   head value computed for this task.
   */
  const head = await gitCommand({
    args: [
      '-C',
      sourceRoot,
      'rev-parse',
      'HEAD',
    ],
    cwd: sourceRoot,
  },);
  if (head.exit !== 0) {
    throw new Error(`cannot read source HEAD for ${sourceRoot}: ${head.output
      .trim()}`,);
  }
  /**
   commit value computed for this task.
   */
  const commit = head.output
    .trim();
  /**
   cloned value computed for this task.
   */
  const cloned = await gitCommand({
    args: [
      'clone',
      '--shared',
      '--no-checkout',
      sourceRoot,
      destRoot,
    ],
    cwd: sourceRoot,
  },);
  if (cloned.exit !== 0) {
    throw new Error(`cannot create fresh copy at ${destRoot}: ${cloned.output
      .trim()}`,);
  }
  /**
   checkedOut value computed for this task.
   */
  const checkedOut = await gitCommand({
    args: [
      '-C',
      destRoot,
      'checkout',
      '--detach',
      commit,
    ],
    cwd: destRoot,
  },);
  if (checkedOut.exit !== 0) {
    throw new Error(`cannot check out ${commit} at ${destRoot}: ${checkedOut.output
      .trim()}`,);
  }
  await copyNodeModules({
    sourceRoot,
    destRoot,
  },);
  await copyBuildOutputs({
    sourceRoot,
    destRoot,
  },);
  writeBuilds({ rootDir: destRoot, },);
}

/**
 Remove a fresh copy created for one arm.

 @param destRoot - fresh copy root

 @returns nothing
 */
async function removeFreshCopy({ destRoot, }: {
  readonly destRoot: string;
},): Promise<void> {
  await killProcessesUnderRoots({
    roots: [destRoot],
  },);
  await rm(
    destRoot,
    {
      recursive: true,
      force: true,
    },
  );
}

/**
 Create a fresh copy for one arm and dispose of it when the scope ends.

 @param sourceRoot - source checkout root

 @param destRoot - directory to create for the copy

 @returns the copy root and an async disposer removing the worktree
 */
async function useFreshCopy({
  sourceRoot,
  destRoot,
}: {
  readonly sourceRoot: string;
  readonly destRoot: string;
},): Promise<{
  readonly root: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  await createFreshCopy({
    sourceRoot,
    destRoot,
  },);
  return {
    root: destRoot,
    async [Symbol.asyncDispose](): Promise<void> {
      await removeFreshCopy({ destRoot, },);
    },
  };
}

/**
 Create a temporary directory under the scratch parent and remove it when the scope ends.

 @param parent - directory holding the temporary directory

 @returns temporary path and an async disposer removing it
 */
async function useWorkDir({ parent, }: {
  readonly parent: string;
},): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  await mkdir(
    parent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   path value computed for this task.
   */
  const path = await mkdtemp(join(
    parent,
    'pants-compare-',
  ),);
  await chmod(
    path,
    0o700,
  );
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

//endregion Fresh copies

//region Snapshots

/**
 Hash one regular file with SHA-256.

 @param path - file to hash

 @returns hex digest
 */
async function hashFile(path: string,): Promise<string> {
  /**
   hash value computed for this task.
   */
  const hash = createHash('sha256',);
  for await (const chunk of createReadStream(path,)) {
    hash.update(chunk as Buffer,);
  }
  return hash.digest('hex',);
}

/**
 Walk one copy and record its files and symbolic links, skipping ignored tool
 metadata directories.

 @param root - fresh copy root

 @returns snapshot entries keyed by repository-relative POSIX path
 */
async function snapshotTree(root: string,): Promise<Map<string, SnapshotEntry>> {
  /**
   entriesOut value computed for this task.
   */
  const entriesOut = new Map<string, SnapshotEntry>();
  /**
   Visit one directory in the snapshot walk.

   @param relativeDir - directory path relative to the copy root

   @returns nothing
   */
  async function visit(relativeDir: string,): Promise<void> {
    /**
     absoluteDir value computed for this task.
     */
    const absoluteDir = relativeDir === '' ? root : join(
      root,
      relativeDir,
    );
    /**
     entries value computed for this task.
     */
    const entries = await readdir(
      absoluteDir,
      { withFileTypes: true, },
    );
    for (const entry of entries) {
      /**
       relativePath value computed for this task.
       */
      const relativePath = relativeDir === ''
        ? entry.name
        : `${relativeDir}/${entry.name}`;
      if (IGNORED_DIRECTORIES.has(entry.name,)
        || (relativePath === 'dist/codegen')
        || relativePath.startsWith(PANTS_EXPORT_PREFIX,)) {
        continue;
      }
      /**
       absolutePath value computed for this task.
       */
      const absolutePath = join(
        root,
        relativePath,
      );
      /**
       metadata value computed for this task.
       */
      const metadata = await lstat(absolutePath,);
      if (metadata.isSymbolicLink()) {
        entriesOut.set(
          relativePath,
          {
            kind: 'symlink',
            target: await readlink(absolutePath,),
          },
        );
      }
      else if (metadata.isDirectory()) {
        await visit(relativePath,);
      }
      else if (metadata.isFile()) {
        entriesOut.set(
          relativePath,
          {
            kind: 'file',
            hash: await hashFile(absolutePath,),
            size: metadata.size,
          },
        );
      }
    }
  }
  await visit('',);
  return entriesOut;
}

/**
 Compare one path's snapshot entry against the baseline.

 @param entry - current entry, when the path exists

 @param baseline - baseline entry, when the path existed before the task

 @returns change state
 */
function changeState({
  entry,
  baseline,
}: {
  readonly entry: SnapshotEntry | undefined;
  readonly baseline: SnapshotEntry | undefined;
},): FileChangeState {
  if (entry === undefined) {
    return baseline === undefined ? 'unchanged' : 'removed';
  }
  if (baseline === undefined) {
    return 'added';
  }
  if (entry.kind !== baseline.kind) {
    return 'changed';
  }
  if ((entry.kind === 'file') && (baseline.kind === 'file')) {
    return entry.hash === baseline.hash ? 'unchanged' : 'changed';
  }
  if ((entry.kind === 'symlink') && (baseline.kind === 'symlink')) {
    return entry.target === baseline.target ? 'unchanged' : 'changed';
  }
  return 'changed';
}

/**
 Whether two snapshot entries have identical content and kind.

 @param left - one entry

 @param right - the other entry

 @returns true when the entries match
 */
function sameEntry({
  left,
  right,
}: {
  readonly left: SnapshotEntry | undefined;
  readonly right: SnapshotEntry | undefined;
},): boolean {
  if ((left === undefined) || (right === undefined)) {
    return left === right;
  }
  if (left.kind !== right.kind) {
    return false;
  }
  if ((left.kind === 'file') && (right.kind === 'file')) {
    return left.hash === right.hash;
  }
  if ((left.kind === 'symlink') && (right.kind === 'symlink')) {
    return left.target === right.target;
  }
  return false;
}

/**
 Classify a pair of added files whose paths differ only by timestamp tokens.

 @param taskRunRoot - task-run copy root

 @param pantsRoot - Pants copy root

 @param taskRunEntry - task-run file entry

 @param pantsEntry - Pants file entry

 @param taskRunPath - task-run repository-relative path

 @param pantsPath - Pants repository-relative path

 @returns classification when the contents agree apart from paths and timestamps, otherwise undefined
 */
async function classifyTimestampedPathPair({
  taskRunRoot,
  pantsRoot,
  taskRunEntry,
  pantsEntry,
  taskRunPath,
  pantsPath,
}: {
  readonly taskRunRoot: string;
  readonly pantsRoot: string;
  readonly taskRunEntry: SnapshotEntry;
  readonly pantsEntry: SnapshotEntry;
  readonly taskRunPath: string;
  readonly pantsPath: string;
},): Promise<FileDifferenceClassification | undefined> {
  if ((taskRunEntry.kind !== 'file') || (pantsEntry.kind !== 'file')
    || (taskRunEntry.size > MAX_CLASSIFIABLE_FILE_BYTES)
    || (pantsEntry.size > MAX_CLASSIFIABLE_FILE_BYTES)) {
    return undefined;
  }
  /**
   task-run file bytes.
   */
  const leftBytes = await readFile(join(
    taskRunRoot,
    taskRunPath,
  ),);
  /**
   Pants file bytes.
   */
  const rightBytes = await readFile(join(
    pantsRoot,
    pantsPath,
  ),);
  if (leftBytes.includes(0,) || rightBytes.includes(0,)) {
    return undefined;
  }
  /**
   task-run file text.
   */
  const leftText = leftBytes.toString('utf8',);
  /**
   Pants file text.
   */
  const rightText = rightBytes.toString('utf8',);
  /**
   Content classification with each copy root replaced.
   */
  const contentClassification = classifyTextDifference({
    leftText,
    rightText,
    leftRoot: taskRunRoot,
    rightRoot: pantsRoot,
  },);
  if (contentClassification === 'real') {
    return undefined;
  }
  if (leftText === rightText) {
    return 'timestamp-only';
  }
  if (contentClassification === 'absolute-path-only') {
    return 'absolute-path-and-timestamp-only';
  }
  return contentClassification;
}

/**
 Compare two snapshots and classify each differing file.

 @param taskRunRoot - task-run copy root

 @param pantsRoot - Pants copy root

 @param baseline - snapshot before the task ran

 @param taskRunSnapshot - snapshot after the task-run arm

 @param pantsSnapshot - snapshot after the Pants arm

 @returns differing files in sorted path order
 */
async function compareSnapshots({
  taskRunRoot,
  pantsRoot,
  baseline,
  taskRunSnapshot,
  pantsSnapshot,
}: {
  readonly taskRunRoot: string;
  readonly pantsRoot: string;
  readonly baseline: ReadonlyMap<string, SnapshotEntry>;
  readonly taskRunSnapshot: ReadonlyMap<string, SnapshotEntry>;
  readonly pantsSnapshot: ReadonlyMap<string, SnapshotEntry>;
},): Promise<CompareFileDifference[]> {
  /**
   paths value computed for this task.
   */
  const paths = [...new Set([
    ...taskRunSnapshot.keys(),
    ...pantsSnapshot.keys(),
  ],),].toSorted();
  /**
   differences value computed for this task.
   */
  const differences: CompareFileDifference[] = [];
  /**
   Paths already paired with a timestamped counterpart in the other copy.
   */
  const handledPaths = new Set<string>();
  /**
   Added Pants paths keyed by timestamp-normalized path.
   */
  const pantsAddedByNormalized = new Map<string, string>();
  for (const [pantsPath, entry,] of pantsSnapshot) {
    if (baseline.has(pantsPath,) || taskRunSnapshot.has(pantsPath,)) {
      continue;
    }
    /**
     Timestamp-normalized Pants path.
     */
    const normalized = normalizeTimestamps(pantsPath,);
    if ((entry.kind === 'file') && (!pantsAddedByNormalized.has(normalized,))) {
      pantsAddedByNormalized.set(
        normalized,
        pantsPath,
      );
    }
  }
  for (const [taskRunPath, entry,] of taskRunSnapshot) {
    if (baseline.has(taskRunPath,) || pantsSnapshot.has(taskRunPath,)) {
      continue;
    }
    /**
     Timestamp-normalized task-run path.
     */
    const normalized = normalizeTimestamps(taskRunPath,);
    /**
     Matching added Pants path, when present.
     */
    const pantsPath = pantsAddedByNormalized.get(normalized,);
    if ((pantsPath === undefined) || (pantsPath === taskRunPath)) {
      continue;
    }
    /**
     Pants snapshot entry for the paired path.
     */
    const pantsEntry = pantsSnapshot.get(pantsPath,);
    if (pantsEntry === undefined) {
      continue;
    }
    /**
     Classification of the paired files.
     */
    const classification = await classifyTimestampedPathPair({
      taskRunRoot,
      pantsRoot,
      taskRunEntry: entry,
      pantsEntry,
      taskRunPath,
      pantsPath,
    },);
    if (classification === undefined) {
      continue;
    }
    handledPaths.add(taskRunPath,);
    handledPaths.add(pantsPath,);
    pantsAddedByNormalized.delete(normalized,);
    differences.push({
      path: normalized,
      taskRun: 'added',
      pants: 'added',
      classification,
    },);
  }
  for (const path of paths) {
    if (handledPaths.has(path,)) {
      continue;
    }
    /**
     left value computed for this task.
     */
    const left = taskRunSnapshot.get(path,);
    /**
     right value computed for this task.
     */
    const right = pantsSnapshot.get(path,);
    if (sameEntry({
      left,
      right,
    },)) {
      continue;
    }
    /**
     classification value computed for this task.
     */
    let classification: FileDifferenceClassification = 'real';
    if ((left !== undefined) && (right !== undefined)
      && (left.kind === 'file')
      && (right.kind === 'file')
      && (left.size <= MAX_CLASSIFIABLE_FILE_BYTES)
      && (right.size <= MAX_CLASSIFIABLE_FILE_BYTES)) {
      /**
       leftBytes value computed for this task.
       */
      const leftBytes = await readFile(join(
        taskRunRoot,
        path,
      ),);
      /**
       rightBytes value computed for this task.
       */
      const rightBytes = await readFile(join(
        pantsRoot,
        path,
      ),);
      if ((!leftBytes.includes(0,)) && (!rightBytes.includes(0,))) {
        classification = classifyTextDifference({
          leftText: leftBytes.toString('utf8',),
          rightText: rightBytes.toString('utf8',),
          leftRoot: taskRunRoot,
          rightRoot: pantsRoot,
        },);
      }
    }
    else if ((left !== undefined) && (right !== undefined)
      && (left.kind === 'symlink')
      && (right.kind === 'symlink')) {
      /**
       leftTarget value computed for this task.
       */
      const leftTarget = replaceRoot({
        text: left.target,
        root: taskRunRoot,
      },);
      /**
       rightTarget value computed for this task.
       */
      const rightTarget = replaceRoot({
        text: right.target,
        root: pantsRoot,
      },);
      if (leftTarget === rightTarget) {
        classification = 'absolute-path-only';
      }
    }
    differences.push({
      path,
      taskRun: changeState({
        entry: left,
        baseline: baseline.get(path,),
      },),
      pants: changeState({
        entry: right,
        baseline: baseline.get(path,),
      },),
      classification,
    },);
  }
  differences.sort(function byPath(
    left,
    right,
  ) {
    if (left.path < right.path) {
      return -1;
    }
    if (left.path > right.path) {
      return 1;
    }
    return 0;
  },);
  return differences;
}

//endregion Snapshots

//region Task selection

/**
 Whether one task name passes the requested filters.

 @param taskName - mise task name

 @param only - exact names or prefix patterns ending in `*`

 @returns true when no filter is given or one matches
 */
function matchesOnly({
  taskName,
  only,
}: {
  readonly taskName: string;
  readonly only: readonly string[];
},): boolean {
  if (only.length === 0) {
    return true;
  }
  return only.some(function matches(pattern: string,): boolean {
    if (pattern.endsWith('*',)) {
      return taskName.startsWith(pattern.slice(
        0,
        -1,
      ),);
    }
    return taskName === pattern;
  },);
}

/**
 One task selected for comparison.
 */
type SelectedTask = {
  readonly taskName: string;
  readonly spec: string;
  readonly taskRunSpec: string;
  readonly address: string;
  readonly plan: TaskPlan;
};

/**
 Select the tasks the generator emits for one scope.

 @param rootDir - repository root

 @param packagePath - package path, or null for root tasks

 @param only - task-name filters

 @returns selected tasks in generator order
 */
export function selectCompareTasks({
  rootDir,
  packagePath,
  only = [],
}: {
  readonly rootDir: string;
  readonly packagePath: string | null;
  readonly only?: readonly string[];
},): SelectedTask[] {
  /**
   generation value computed for this task.
   */
  const generation = generateRepository(rootDir,);
  /**
   plans value computed for this task.
   */
  const plans = packagePath === null
    ? generation.rootPlans
    : new Map(
      [...generation.packagePlans
        .entries(),]
        .filter(function inPackage(entry: readonly [
          string,
          TaskPlan,
        ],) {
          return entry[0]
            .startsWith(`${packagePath}\0`,);
        },)
        .map(function withoutPackage(entry: readonly [
          string,
          TaskPlan,
        ],) {
          return [
            entry[0]
              .slice(packagePath.length + 1,),
            entry[1],
          ] as const;
        },),
    );
  /**
   selected value computed for this task.
   */
  const selected: SelectedTask[] = [];
  for (const [taskName, plan] of plans) {
    if (!matchesOnly({
      taskName,
      only,
    },)) {
      continue;
    }
    selected.push({
      taskName,
      spec: packagePath === null ? `//:${taskName}` : `//${packagePath}:${taskName}`,
      taskRunSpec: packagePath === null ? taskName : `//${packagePath}:${taskName}`,
      address: packagePath === null
        ? `//:${targetName(taskName,)}`
        : `//${packagePath}:${targetName(taskName,)}`,
      plan,
    },);
  }
  return selected;
}

//endregion Task selection

//region Environment and arms

/**
 Build the process environment for one fresh copy, adding the copy's node_modules
 bins and the source checkout's chromapm exposure links before inherited PATH.

 @param sourceRoot - source checkout root

 @param copyRoot - fresh copy root

 @returns environment for the arm
 */
async function environmentFor({
  sourceRoot,
  copyRoot,
}: {
  readonly sourceRoot: string;
  readonly copyRoot: string;
},): Promise<NodeJS.ProcessEnv> {
  /**
   pathKey value computed for this task.
   */
  const pathKey = Object.keys(process.env,)
    .find(function pathKey(key: string,): boolean {
      return key.toLowerCase() === 'path';
    },)
    ?? 'PATH';
  /**
   inheritedPath value computed for this task.
   */
  const inheritedPath = process.env[pathKey] ?? '';
  /**
   directories value computed for this task.
   */
  const directories: string[] = [
    join(
      copyRoot,
      'node_modules',
      '.bin',
    ),
    join(
      sourceRoot,
      '.cache',
      'chromapm-bin',
    ),
  ];
  for (const relativeModules of await nodeModulesDirectories(copyRoot,)) {
    /**
     bin value computed for this task.
     */
    const bin = join(
      copyRoot,
      relativeModules,
      '.bin',
    );
    if (!directories.includes(bin,)) {
      directories.push(bin,);
    }
  }
  directories.push(inheritedPath,);
  /**
   trusted value computed for this task.
   */
  const trusted = process.env
    .MISE_TRUSTED_CONFIG_PATHS;
  return {
    ...process.env,
    [pathKey]: directories.join(sep === '\\' ? ';' : ':',),
    MISE_TRUSTED_CONFIG_PATHS: (trusted === undefined) || (trusted === '')
      ? copyRoot
      : `${copyRoot}:${trusted}`,
  };
}

/**
 Run one task through the task-run arm in its fresh copy.

 @param sourceRoot - source checkout root

 @param copyRoot - fresh copy root

 @param selected - task being compared

 @param options - comparison options

 @param logPath - log file for this arm

 @param timeoutSeconds - deadline in seconds

 @returns command run result
 */
async function runTaskRunArm({
  sourceRoot,
  copyRoot,
  selected,
  options,
  logPath,
  timeoutSeconds,
}: {
  readonly sourceRoot: string;
  readonly copyRoot: string;
  readonly selected: SelectedTask;
  readonly options: CompareOptions;
  readonly logPath: string;
  readonly timeoutSeconds: number;
},): Promise<CommandRun> {
  /**
   env value computed for this task.
   */
  const env = await environmentFor({
    sourceRoot,
    copyRoot,
  },);
  /**
   command value computed for this task.
   */
  const command = options.taskRunCommand ?? process.execPath;
  /**
   args value computed for this task.
   */
  const args = options.taskRunCommand === undefined
    ? [
      join(
        copyRoot,
        'package',
        'monorepo-task',
        'cli',
        'src',
        'run.ts',
      ),
      selected.taskRunSpec,
    ]
    : [selected.taskRunSpec,];
  return runCommand({
    command,
    args,
    cwd: copyRoot,
    env,
    logPath,
    timeoutSeconds,
  },);
}

/**
 Read a failed Pants process's own exit status from its log.

 Pants returns exit status 1 whenever an adhoc tool fails and prints the tool's
 own exit status in its `ProcessExecutionFailure` line, so comparing task
 statuses uses that status when the log names one.

 @param exit - Pants command exit status

 @param logPath - log file of the Pants arm

 @returns the failed tool's exit status, or the Pants status when none is named
 */
async function pantsTaskExitStatus({
  exit,
  logPath,
}: {
  readonly exit: number | null;
  readonly logPath: string;
},): Promise<number | null> {
  if (exit !== PANTS_ENGINE_FAILURE_EXIT) {
    return exit;
  }
  /**
   Log text written by the Pants command.
   */
  const text = await readFile(
    logPath,
    'utf8',
  );
  /**
   Matches of Pants' process-failure line, with the tool's own status.
   */
  const matches = [...text.matchAll(
    /^ProcessExecutionFailure: Process '.*' failed with exit code (?<exitCode>-?\d+)\.\r?$/gmu,
  ),];
  /**
   Last failure line, when there is one.
   */
  const lastMatch = matches.at(
    -1,
  );
  if (lastMatch === undefined) {
    return exit;
  }
  /**
   Named groups captured on that failure line.
   */
  const { groups } = lastMatch;
  if (groups === undefined) {
    return exit;
  }
  /**
   Tool exit status captured by the last failure line.
   */
  const { exitCode: captured } = groups;
  if (captured === undefined) {
    return exit;
  }
  /**
   Parsed tool exit status.
   */
  const parsed = Number(captured,);
  return Number.isInteger(parsed,) ? parsed : exit;
}

/**
 Run one task through the Pants arm in its fresh copy.

 @param sourceRoot - source checkout root

 @param copyRoot - fresh copy root

 @param selected - task being compared

 @param options - comparison options

 @param logPath - log file for this arm

 @param timeoutSeconds - deadline in seconds

 @param sandboxRoot - directory Pants puts this arm's sandboxes under

 @returns command run result
 */
async function runPantsArm({
  sourceRoot,
  copyRoot,
  selected,
  options,
  logPath,
  timeoutSeconds,
  sandboxRoot,
}: {
  readonly sourceRoot: string;
  readonly copyRoot: string;
  readonly selected: SelectedTask;
  readonly options: CompareOptions;
  readonly logPath: string;
  readonly timeoutSeconds: number;
  readonly sandboxRoot: string;
},): Promise<CommandRun> {
  /**
   env value computed for this task.
   */
  const env = await environmentFor({
    sourceRoot,
    copyRoot,
  },);
  /**
   storeDir value computed for this task.
   */
  const storeDir = join(
    dirname(copyRoot,),
    `${selected.address
      .replaceAll(
        /[^A-Za-z0-9_.-]/gu,
        '_',
      )}-pants-store`,
  );
  /**
   command value computed for this task.
   */
  const command = options.pantsCommand ?? 'pants';
  /**
   args value computed for this task.
   */
  const args = [
    '--no-pantsd',
    `--local-store-dir=${storeDir}`,
    `--local-execution-root-dir=${sandboxRoot}`,
    'export-codegen',
    selected.address,
  ];
  /**
   Raw runner result of the Pants command.
   */
  const run = await runCommand({
    command,
    args,
    cwd: copyRoot,
    env,
    logPath,
    timeoutSeconds,
  },);
  return {
    ...run,
    exit: await pantsTaskExitStatus({
      exit: run.exit,
      logPath,
    },),
  };
}

//endregion Environment and arms

//region Comparison run

/**
 Run the comparison for one package or the root tasks.

 @param options - comparison options

 @returns per-task results and overall mismatch status
 */
export async function compareRunners(options: CompareOptions,): Promise<CompareResult> {
  /**
   sourceRoot value computed for this task.
   */
  const sourceRoot = resolvePath(options.rootDir,);
  /**
   scope value computed for this task.
   */
  const scope = options.packagePath ?? 'root';
  /**
   selectedTasks value computed for this task.
   */
  const selectedTasks = selectCompareTasks({
    rootDir: sourceRoot,
    packagePath: options.packagePath,
    only: options.only ?? [],
  },);
  /**
   workspace value computed for this task.
   */
  await using workspace = await useWorkDir({ parent: options.workDir, },);
  /**
   workDir value computed for this task.
   */
  const workDir = workspace.path;
  /**
   logDir value computed for this task.
   */
  const logDir = options.logDir ?? join(
    workDir,
    'logs',
  );
  await mkdir(
    logDir,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   results value computed for this task.
   */
  const results: CompareTaskResult[] = [];
  for (const selected of selectedTasks) {
    if (selected.plan
      .kind
      === 'unsupported') {
      results.push({
        taskName: selected.taskName,
        spec: selected.spec,
        address: selected.address,
        status: 'unsupported',
        taskRunExit: null,
        pantsExit: null,
        taskRunTimedOut: false,
        pantsTimedOut: false,
        differences: [],
        ...(selected.plan
          .reason
          === undefined ? {} : { unsupportedReason: selected.plan
            .reason, }),
      },);
      continue;
    }
    /**
     safeName value computed for this task.
     */
    const safeName = selected.address
      .replaceAll(
      /[^A-Za-z0-9_.-]/gu,
      '_',
      );
    /**
     taskRunRoot value computed for this task.
     */
    const taskRunRoot = join(
      workDir,
      `${safeName}-task-run`,
    );
    /**
     pantsRoot value computed for this task.
     */
    const pantsRoot = join(
      workDir,
      `${safeName}-pants`,
    );
    /**
     pantsSandboxRoot value computed for this task.
     */
    const pantsSandboxRoot = join(
      workDir,
      `${safeName}-pants-sandboxes`,
    );
    /**
     taskRunLog value computed for this task.
     */
    const taskRunLog = join(
      logDir,
      `${safeName}-task-run.log`,
    );
    /**
     pantsLog value computed for this task.
     */
    const pantsLog = join(
      logDir,
      `${safeName}-pants.log`,
    );
    /**
     timeoutSeconds value computed for this task.
     */
    const timeoutSeconds = selected.plan
      .watch
      ? (options.watchTimeoutSeconds ?? DEFAULT_WATCH_TIMEOUT_SECONDS)
      : (options.timeoutSeconds
        ?? selected.plan
          .timeout);
    /**
     taskRunCopy value computed for this task.
     */
    await using taskRunCopy = await useFreshCopy({
      sourceRoot,
      destRoot: taskRunRoot,
    },);
    /**
     pantsCopy value computed for this task.
     */
    await using pantsCopy = await useFreshCopy({
      sourceRoot,
      destRoot: pantsRoot,
    },);
    /**
     baseline value computed for this task.
     */
    const baseline = await snapshotTree(taskRunCopy.root,);
    /**
     taskRunRun value computed for this task.
     */
    const taskRunRun = await runTaskRunArm({
      sourceRoot,
      copyRoot: taskRunCopy.root,
      selected,
      options,
      logPath: taskRunLog,
      timeoutSeconds,
    },);
    await killProcessesUnderRoots({ roots: [taskRunCopy.root,], },);
    /**
     pantsRun value computed for this task.
     */
    const pantsRun = await runPantsArm({
      sourceRoot,
      copyRoot: pantsCopy.root,
      selected,
      options,
      logPath: pantsLog,
      timeoutSeconds,
      sandboxRoot: pantsSandboxRoot,
    },);
    await killProcessesUnderRoots({
      roots: [
        pantsCopy.root,
        pantsSandboxRoot,
      ],
    },);
    /**
     taskRunSnapshot value computed for this task.
     */
    const taskRunSnapshot = await snapshotTree(taskRunCopy.root,);
    /**
     pantsSnapshot value computed for this task.
     */
    const pantsSnapshot = await snapshotTree(pantsCopy.root,);
    /**
     differences value computed for this task.
     */
    const differences = await compareSnapshots({
      taskRunRoot: taskRunCopy.root,
      pantsRoot: pantsCopy.root,
      baseline,
      taskRunSnapshot,
      pantsSnapshot,
    },);
    results.push({
      taskName: selected.taskName,
      spec: selected.spec,
      address: selected.address,
      status: 'compared',
      taskRunExit: taskRunRun.exit,
      pantsExit: pantsRun.exit,
      taskRunTimedOut: taskRunRun.timedOut,
      pantsTimedOut: pantsRun.timedOut,
      differences,
      taskRunLog,
      pantsLog,
    },);
  }
  /**
   mismatched value computed for this task.
   */
  const mismatched = results.some(function differs(result: CompareTaskResult,): boolean {
    if (result.status === 'unsupported') {
      return false;
    }
    if ((result.taskRunExit !== result.pantsExit)
      || (result.taskRunTimedOut !== result.pantsTimedOut)) {
      return true;
    }
    return result.differences
      .some(function realDifference(difference: CompareFileDifference,): boolean {
        return difference.classification === 'real';
      },);
  },);
  return {
    scope,
    tasks: results,
    mismatched,
  };
}

//endregion Comparison run

//region Report and CLI

/**
 Format the comparison result as plain report lines.

 @param result - comparison result

 @returns report text ending in a newline
 */
export function formatCompareReport(result: CompareResult,): string {
  /**
   compared value computed for this task.
   */
  const compared = result.tasks
    .filter(function isCompared(task) {
      return task.status === 'compared';
    },);
  /**
   unsupported value computed for this task.
   */
  const unsupported = result.tasks
    .filter(function isUnsupported(task) {
      return task.status === 'unsupported';
    },);
  /**
   lines value computed for this task.
   */
  const lines: string[] = [
    `compare ${result.scope}: ${String(compared.length,)} compared, ${String(unsupported.length,)} unsupported, ${String(compared.filter(function differs(task) {
      return ((task.taskRunExit !== task.pantsExit) || (task.taskRunTimedOut !== task.pantsTimedOut))
        || task.differences
          .some(function real(difference) {
          return difference.classification === 'real';
        },);
    },)
      .length,)} mismatched`,
  ];
  for (const task of result.tasks) {
    if (task.status === 'unsupported') {
      lines.push(`unsupported ${task.spec}: ${task.unsupportedReason ?? 'no reason recorded'}`,);
      continue;
    }
    /**
     taskRunStatus value computed for this task.
     */
    const taskRunStatus = task.taskRunTimedOut
      ? `timed out (${String(task.taskRunExit,)})`
      : String(task.taskRunExit,);
    /**
     pantsStatus value computed for this task.
     */
    const pantsStatus = task.pantsTimedOut
      ? `timed out (${String(task.pantsExit,)})`
      : String(task.pantsExit,);
    lines.push(`task ${task.spec}: task-run exit ${taskRunStatus}, pants exit ${pantsStatus}, ${String(task.differences
      .length,)} differing files`,);
    for (const difference of task.differences) {
      lines.push(`  ${difference.path}: task-run ${difference.taskRun}, pants ${difference.pants}, ${difference.classification}`,);
    }
  }
  return `${lines.join('\n',)}\n`;
}

/**
 Usage text for the compare command.

 @returns usage lines
 */
export function compareUsage(): string {
  return [
    'usage: pants-build compare (--package <path> | --root-tasks) [options]',
    '  --repository <dir>        source checkout (defaults to this package repository)',
    '  --root <dir>              same as --repository when followed by a directory',
    '  --root-tasks              compare the root tasks instead of one package',
    '  --only <name-or-prefix*>  compare only matching task names; repeatable',
    '  --work-dir <dir>          parent for fresh copies (default ~/temp/agent)',
    '  --log-dir <dir>           keep per-arm logs in this directory',
    '  --timeout <seconds>       deadline for a non-watch arm',
    '  --watch-timeout <seconds> deadline for a watch arm',
    '  --task-run-command <exe>  override the task-run arm executable',
    '  --pants-command <exe>     override the Pants arm executable',
  ].join('\n',);
}

/**
 Parsed compare command line.
 */
export type ParsedCompareCli = {
  readonly options: CompareOptions;
  readonly keepWorkDir: boolean;
  readonly help: boolean;
} | {
  readonly error: string;
};

/**
 Read the argument after one compare option.

 @param args - arguments after `compare`

 @param index - index of the option word

 @returns the following word, or null when absent
 */
function nextArgument({
  args,
  index,
}: {
  readonly args: readonly string[];
  readonly index: number;
},): string | null {
  /**
   Argument word after the option, or null when absent.
   */
  const value = args[index + 1] ?? null;
  return value;
}

/**
 Parse compare subcommand arguments.

 @param args - arguments after `compare`

 @returns parsed options or an error
 */
export function parseCompareCli(args: readonly string[],): ParsedCompareCli {
  /**
   packagePath value computed for this task.
   */
  let packagePath: string | null = null;
  /**
   rootTasks value computed for this task.
   */
  let rootTasks = false;
  /**
   rootDir value computed for this task.
   */
  let rootDir = findRepositoryRoot(import.meta.dirname,);
  /**
   workDir value computed for this task.
   */
  let workDir: string | null = null;
  /**
   logDir value computed for this task.
   */
  let logDir: string | null = null;
  /**
   timeoutSeconds value computed for this task.
   */
  let timeoutSeconds: number | null = null;
  /**
   watchTimeoutSeconds value computed for this task.
   */
  let watchTimeoutSeconds: number | null = null;
  /**
   taskRunCommand value computed for this task.
   */
  let taskRunCommand: string | null = null;
  /**
   pantsCommand value computed for this task.
   */
  let pantsCommand: string | null = null;
  /**
   only value computed for this task.
   */
  const only: string[] = [];
  /**
   keepWorkDir value computed for this task.
   */
  let keepWorkDir = false;
  /**
   help value computed for this task.
   */
  let help = false;
  for (let index = 0; index < args.length; index += 1) {
    /**
     word value computed for this task.
     */
    const word = args[index] ?? '';
    if ((word === '--help') || (word === '-h')) {
      help = true;
      continue;
    }
    if (word === '--package') {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: '--package needs a package path', };
      }
      index += 1;
      if ((value === '.') || (value === '')) {
        rootTasks = true;
      }
      else {
        packagePath = value.replace(
          /\/+$/u,
          '',
        );
      }
      continue;
    }
    if (word === '--root-tasks') {
      rootTasks = true;
      continue;
    }
    if (word === '--root') {
      /**
       value value computed for this task.
       */
      const value = args[index + 1];
      if ((value === undefined) || value.startsWith('-',)) {
        rootTasks = true;
      }
      else {
        rootDir = resolvePath(value,);
        index += 1;
      }
      continue;
    }
    if (word === '--repository') {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: '--repository needs a directory', };
      }
      index += 1;
      rootDir = resolvePath(value,);
      continue;
    }
    if (word === '--only') {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: '--only needs a task name or prefix', };
      }
      index += 1;
      only.push(value,);
      continue;
    }
    if (word === '--work-dir') {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: '--work-dir needs a directory', };
      }
      index += 1;
      workDir = resolvePath(value,);
      continue;
    }
    if (word === '--log-dir') {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: '--log-dir needs a directory', };
      }
      index += 1;
      logDir = resolvePath(value,);
      continue;
    }
    if ((word === '--timeout') || (word === '--watch-timeout')) {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      /**
       number value computed for this task.
       */
      const number = value === null ? Number.NaN : Number(value,);
      if ((!Number.isFinite(number,)) || (number <= 0)) {
        return { error: `${word} needs a positive number of seconds`, };
      }
      index += 1;
      if (word === '--timeout') {
        timeoutSeconds = number;
      }
      else {
        watchTimeoutSeconds = number;
      }
      continue;
    }
    if ((word === '--task-run-command') || (word === '--pants-command')) {
      /**
       value value computed for this task.
       */
      const value = nextArgument({
        args,
        index,
      },);
      if (value === null) {
        return { error: `${word} needs an executable`, };
      }
      index += 1;
      if (word === '--task-run-command') {
        taskRunCommand = value;
      }
      else {
        pantsCommand = value;
      }
      continue;
    }
    if (word === '--keep-work-dir') {
      keepWorkDir = true;
      continue;
    }
    return { error: `unknown compare option: ${word}`, };
  }
  if (help) {
    return {
      options: {
        rootDir,
        packagePath: rootTasks ? null : packagePath,
        workDir: workDir ?? join(
          homedir(),
          'temp',
          'agent',
        ),
      },
      keepWorkDir,
      help,
    };
  }
  if (rootTasks && (packagePath !== null)) {
    return { error: 'choose either --package or --root-tasks, not both', };
  }
  if ((!rootTasks) && (packagePath === null)) {
    return { error: 'choose --package <path> or --root-tasks', };
  }
  return {
    options: {
      rootDir,
      packagePath: rootTasks ? null : packagePath,
      only,
      workDir: workDir ?? join(
        homedir(),
        'temp',
        'agent',
      ),
      ...(logDir === null ? {} : { logDir, }),
      ...(timeoutSeconds === null ? {} : { timeoutSeconds, }),
      ...(watchTimeoutSeconds === null ? {} : { watchTimeoutSeconds, }),
      ...(taskRunCommand === null ? {} : { taskRunCommand, }),
      ...(pantsCommand === null ? {} : { pantsCommand, }),
    },
    keepWorkDir,
    help,
  };
}

/**
 Run the compare command line.

 @param args - arguments after `compare`

 @returns process exit status
 */
export async function runCompareCli(args: readonly string[],): Promise<number> {
  /**
   parsed value computed for this task.
   */
  const parsed = parseCompareCli(args,);
  if ('error' in parsed) {
    console.error(parsed.error,);
    console.error(compareUsage(),);
    return 2;
  }
  if (parsed.help) {
    console.log(compareUsage(),);
    return 0;
  }
  /**
   result value computed for this task.
   */
  const result = await compareRunners(parsed.options,);
  process.stdout
    .write(formatCompareReport(result,),);
  return result.mismatched ? 1 : 0;
}

export {
  compareSnapshots,
  createFreshCopy,
  removeFreshCopy,
  snapshotTree,
};

//endregion Report and CLI
