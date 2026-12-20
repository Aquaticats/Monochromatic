/**
 Runs one package check with a time bound: the check's first error is found as its output streams past, wherever in
 that output it stands, its bounded output tail is kept for the report and issue, and the whole process group is stopped
 when the bound passes.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { access, } from 'node:fs/promises';
import { join, } from 'node:path';
import type { Readable, } from 'node:stream';

import {
  endOf,
  OUTPUT_TAIL_CHARACTERS,
  SIGNAL_EXIT_CODE,
  stopGroupAfter,
} from './daily-update-command.ts';
import { stripAnsi, } from './oxlint-augment.ts';
import {
  type FirstErrorScan,
  firstErrorScan,
  NO_ERROR_IN_OUTPUT,
} from './daily-update-first-error.ts';
import {
  reproduceBuildCommand,
  reproduceCombinedCommand,
  reproduceCommand,
} from './daily-update-package-check-discovery.ts';
import type {
  CheckBuild,
  CheckOutcome,
  PackageCheck,
} from './daily-update-package-check-types.ts';

/**
 Characters of one output line kept while it arrives. A longer line is read up to this many and the rest of it is
 dropped, so a stream that never ends a line cannot grow what a check holds; it also bounds one excerpt line.

 The longest line of the output recorded from the run that opened issue 6284 was 902 characters; this is nine times
 that, and far above the longest line a compiler diagnostic makes.
 */
export const MAXIMUM_LINE_CHARACTERS = 8_192;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Tenths of a second in one second, for rounding durations to one decimal.
 */
const TENTHS_PER_SECOND = 10;

/**
 Reads a child's output streams line by line into a scan, so the first error is found wherever it stands.

 The streams are read whole: a check whose start holds megabytes of warnings naming the pnpm link farm (cargo prints
 one for every symlink loop its walk meets) still hands the report the error at its end. The returned promise resolves
 once every stream can deliver nothing more, so the scan then holds all the check printed.

 @param streams - the child's output streams, either of which may be absent

 @param scan - where the lines are read

 @throws Error when a stream fails and can carry nothing more

 @example
 ```ts
 await keepFirstError({ streams: [child.stdout, child.stderr,], scan, },);
 ```
 */
export async function keepFirstError({
  streams,
  scan,
}: {
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors the `node:child_process` stdio streams this reads, which are typed `Readable | null` because a stream is absent when the child was given no pipe for it
  readonly streams: readonly (Readable | null)[];
  readonly scan: FirstErrorScan;
},): Promise<void> {
  /**
   Reads one line, keeping only its start when it is longer than the bound.

   @param line - the line
   */
  function readLine(line: string,): void {
    scan.pushLine(line.length > MAXIMUM_LINE_CHARACTERS ? line.slice(
      0,
      MAXIMUM_LINE_CHARACTERS,
    ) : line,);
  }
  /**
   Reads the line a stream left open, for a check whose last line ends without a newline.

   @param reading - the line the stream read so far
   */
  function readOpenLine(reading: { text: string; },): void {
    if (reading.text === '')
      return;
    readLine(reading.text,);
    reading.text = '';
  }
  /**
   One promise per stream, resolved when that stream can deliver nothing more.
   */
  const ended: Promise<unknown>[] = [];
  /**
   The line each stream has read so far, read once every stream can deliver nothing more.
   */
  const readings: { text: string; }[] = [];
  for (const stream of streams) {
    if (stream === null)
      continue;
    // The stream decodes its own bytes, so a character split across two chunks arrives whole instead of as a stand-in.
    stream.setEncoding('utf8',);
    /**
     The line this stream has read so far; it is cut at the bound once it passes it.
     */
    const reading = { text: '', };
    readings.push(reading,);
    stream.on(
      'data',
      function readText(chunk: string,) {
        /**
         The lines this chunk completes, and the start of the line it leaves open.
         */
        const lines = `${reading.text}${chunk}`.split('\n',);
        /**
         The start of the line the chunk leaves open; every other piece is a line of its own.
         */
        const open = lines.pop() ?? '';
        for (const line of lines) {
          readLine(line,);
        }
        // A line that never ends is kept only up to the bound, so a stream that prints one cannot grow what a check holds.
        reading.text = open.length > MAXIMUM_LINE_CHARACTERS ? open.slice(
          0,
          MAXIMUM_LINE_CHARACTERS,
        ) : open;
      },
    );
    // A pipe closes after its last byte and also when the child is stopped, so its close is what ends the read of it.
    ended.push(once(
      stream,
      'close',
    ),);
  }
  await Promise.all(ended,);
  for (const reading of readings) {
    readOpenLine(reading,);
  }
}

/**
 Whether a file path can be read.

 @param path - absolute path to check

 @returns true when the file exists and the process can use it

 @example
 ```ts
 await pathIsReadable('/r/package/environment/launcher/src/bin/launcher.ts',);
 ```
 */
async function pathIsReadable(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Runs one command line in the repository, bounded in time, and reports how it ended.

 @param repository - absolute repository path, the working directory

 @param command - the command line

 @param environment - extra environment for the command

 @param timeoutMs - longest the command may run

 @returns how it ended

 @example
 ```ts
 const outcome = await runOneCommandBounded({ repository: '/r', command: 'pants --no-pantsd export-codegen //package/a/b:build', environment: {}, timeoutMs: 600_000, },);
 ```
 */
export async function runOneCommandBounded({
  repository,
  command,
  environment,
  timeoutMs,
}: {
  readonly repository: string;
  readonly command: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly timeoutMs: number;
},): Promise<CheckOutcome> {
  /**
   When the command started.
   */
  const startedAt = Date.now();
  /**
   Program and arguments, the package's own Pants target command.
   */
  const [program = 'pants', ...args] = command.split(' ',);
  /**
   The repository's environment launcher, which runs the target command with the computed environment when present.
   */
  const launcher = join(
    repository,
    'package',
    'environment',
    'launcher',
    'src',
    'bin',
    'launcher.ts',
  );
  /**
   Whether the repository ships the environment launcher.
   */
  const hasLauncher = await pathIsReadable(launcher,);
  /**
   The command in its own process group, so one signal reaches everything it started.
   */
  const child = spawn(
    hasLauncher ? process.execPath : program,
    hasLauncher
      ? [
        launcher,
        'exec',
        '--',
        program,
        ...args,
      ]
      : args,
    {
      cwd: repository,
      detached: true,
      env: {
        ...process.env,
        ...environment,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Where the command's first error is read as its output arrives.
   */
  const scan = firstErrorScan();
  /**
   The reading of the command's output, resolved once both streams ended.
   */
  const reading = keepFirstError({
    streams: [
      child.stdout,
      child.stderr,
    ],
    scan,
  },);
  /**
   The bounded last lines of the command's output, kept so a failure without a recognised error line still carries its
   own text into the report and the issue.
   */
  const tail = { text: '', };
  /**
   Keeps one chunk of the command's output in the bounded tail.

   @param chunk - the bytes or decoded text the command wrote
   */
  function keepTail(chunk: Buffer | string,): void {
    /**
     The chunk as text.
     */
    const text = (typeof chunk) === 'string' ? chunk : chunk.toString('utf8',);
    tail.text = `${tail.text}${text}`.slice(-OUTPUT_TAIL_CHARACTERS,);
  }
  child.stdout
    ?.on(
    'data',
    keepTail,
    );
  child.stderr
    ?.on(
    'data',
    keepTail,
    );
  /**
   The pending stop of the command's process group, cancelled when this function ends.
   */
  using stopper = stopGroupAfter({
    pid: child.pid ?? 0,
    timeoutMs,
  },);
  /**
   How the command ended, read together with its output because neither waits for the other.
   */
  const [end,] = await Promise.all([
    endOf(child,),
    reading,
  ],);
  /**
   The first error the command printed, or nothing when no line of its output starts one.
   */
  const found = scan.error();
  /**
   The command's output without terminal color escapes.
   */
  const withoutAnsi = stripAnsi(tail.text,);
  /**
   The first tooling or store failure line the command printed, empty when none was read.
   */
  const toolFailure = scan.toolFailure();
  return {
    exitCode: end.exitCode,
    timedOut: stopper.fired(),
    seconds: Math.round(((Date.now() - startedAt) / MILLISECONDS_PER_SECOND) * TENTHS_PER_SECOND,) / TENTHS_PER_SECOND,
    printedOutput: scan.printedOutput(),
    ...(found === NO_ERROR_IN_OUTPUT ? {} : { firstError: found, }),
    outputTail: withoutAnsi.trimEnd(),
    ...(toolFailure === '' ? {} : { toolFailure, }),
  };
}

/**
 Runs one command line of a check: the seam a control replaces, so a build and a check are shown in order with no build
 run and no wall-clock wait.

 @param repository - absolute repository path, the working directory

 @param command - the command line

 @param environment - extra environment for the command

 @param timeoutMs - longest the command may run

 @returns how the command ended

 @example
 ```ts
 const runner: CommandRunner = async function records({ command, }) { return { exitCode: 0, timedOut: false, seconds: 1, }; };
 ```
 */
export type CommandRunner = (request: {
  readonly repository: string;
  readonly command: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly timeoutMs: number;
},) => Promise<CheckOutcome>;

/**
 Seconds since a start, rounded to one decimal.

 @param startedAt - clock time the run started

 @returns the seconds

 @example
 ```ts
 const startedAt = Date.now();
 const seconds = roundedSeconds(startedAt,);
 ```
 */
function roundedSeconds(startedAt: number,): number {
  return Math.round(((Date.now() - startedAt) / MILLISECONDS_PER_SECOND) * TENTHS_PER_SECOND,) / TENTHS_PER_SECOND;
}

/**
 Runs the build a check runs before itself.

 @param repository - absolute repository path

 @param check - the check, which names the package and the bound

 @param environment - extra environment

 @param runCommand - how one command line is run

 @returns how the build went

 @example
 ```ts
 const built = await runBuildBounded({ repository: '/r', check, environment: {}, runCommand, },);
 ```
 */
async function runBuildBounded({
  repository,
  check,
  environment,
  runCommand,
}: {
  readonly repository: string;
  readonly check: PackageCheck;
  readonly environment: Readonly<Record<string, string>>;
  readonly runCommand: CommandRunner;
},): Promise<CheckBuild> {
  /**
   The command that builds what the check reads.
   */
  const command = reproduceBuildCommand(check,);
  /**
   How it ended, bounded by the check's own bound.
   */
  const outcome = await runCommand({
    repository,
    command,
    environment,
    timeoutMs: check.timeoutMs,
  },);
  return {
    command,
    outcome: outcome.timedOut ? 'timed-out' : outcome.exitCode === 0 ? 'built' : 'failed',
    seconds: outcome.seconds,
    ...(outcome.firstError === undefined ? {} : { firstError: outcome.firstError, }),
    ...(outcome.toolFailure === undefined ? {} : { toolFailure: outcome.toolFailure, }),
  };
}

/**
 Runs one package check in the repository, after the build it needs.

 A check whose package's type check reads a file only a build writes runs that build first, inside the same bound: a
 build that fails, or that runs past the bound, is reported as what it did, and the check does not run behind it, so a
 stale or missing built file can never read as a type error of the package. A build that used the whole bound leaves none
 for the check, which is then reported as stopped at the bound without starting.

 A package that declares the combined task runs that task instead, as one command inside the same bound: what it builds
 before its type check is then the package's own statement, which can be another package's build, and a nonzero exit of
 that one command says that its build or its type check failed, never which one.

 @param repository - absolute repository path, the working directory

 @param check - the check

 @param environment - extra environment for the check

 @param runCommand - how one command line is run, which a control replaces

 @returns how it ended

 @example
 ```ts
 const outcome = await runCheckBounded({ repository: '/r', check, environment: {}, },);
 ```
 */
export async function runCheckBounded({
  repository,
  check,
  environment,
  runCommand = runOneCommandBounded,
}: {
  readonly repository: string;
  readonly check: PackageCheck;
  readonly environment: Readonly<Record<string, string>>;
  readonly runCommand?: CommandRunner;
},): Promise<CheckOutcome> {
  /**
   When the check started, which its build's time counts against.
   */
  const startedAt = Date.now();
  /**
   The build this check runs first, absent when it reads no file its package builds.
   */
  const { build, } = check;
  // The package's own combined task builds and then checks, so the update runs it as one command and reads its exit
  // status as the whole of what it did.
  if (build?.combinedTask !== undefined) {
    /**
     How that one command ended, bounded by the check's own bound.
     */
    const combinedOutcome = await runCommand({
      repository,
      command: reproduceCombinedCommand(check,),
      environment,
      timeoutMs: check.timeoutMs,
    },);
    return {
      ...combinedOutcome,
      seconds: roundedSeconds(startedAt,),
    };
  }
  // The build and the check share one outcome, so a tooling failure of either reaches the verdict.
  /**
   How the build went, absent when the check runs none.
   */
  const built = build === undefined ? undefined : await runBuildBounded({
    repository,
    check,
    environment,
    runCommand,
  },);
  if ((built !== undefined) && (built.outcome !== 'built')) {
    return {
      exitCode: built.outcome === 'timed-out' ? SIGNAL_EXIT_CODE : 1,
      timedOut: built.outcome === 'timed-out',
      seconds: roundedSeconds(startedAt,),
      build: built,
      ...(built.firstError === undefined ? {} : { firstError: built.firstError, }),
      ...(built.toolFailure === undefined ? {} : { toolFailure: built.toolFailure, }),
    };
  }
  /**
   Milliseconds of the check's bound its build left.
   */
  const remaining = check.timeoutMs - (Date.now() - startedAt);
  if (remaining <= 0) {
    return {
      exitCode: SIGNAL_EXIT_CODE,
      timedOut: true,
      seconds: roundedSeconds(startedAt,),
      ...(built === undefined ? {} : { build: built, }),
    };
  }
  /**
   How the check ended.
   */
  const outcome = await runCommand({
    repository,
    command: reproduceCommand(check,),
    environment,
    timeoutMs: remaining,
  },);
  return {
    ...outcome,
    seconds: roundedSeconds(startedAt,),
    ...(built === undefined ? {} : { build: built, }),
  };
}
