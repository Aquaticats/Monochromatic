// One rebuild attempt: read the target release, check the tree and the local recipe, skip when the installed
// program already names that kernel, otherwise build as the recipe's owner, verify and install the result.

import {
  runCommand,
  type RunCommand,
} from './command.ts';
import {
  ABSENT,
  found,
  type Found,
} from './found.ts';
import {
  installedBuiltFor,
  verifiedHeadersTree,
} from './kernel.ts';
import {
  buildAndInstall,
} from './attempt.ts';
import {
  readRecipeUser,
  resolveRelease,
} from './recipe.ts';
import {
  appendLog,
  DEFAULT_PATHS,
  localTimestamp,
  type Outcome,
  type Paths,
  recordFailure,
} from './report.ts';
import {
  EXIT_OK,
  PROGRAM_NAME,
} from './limit.ts';

/**
 The options one rebuild call takes, including the seams a unit test stands in for.
 */
export type RebuildOptions = Readonly<{
  release?: string;
  targets?: string;
  manual?: boolean;
  /**
   The paths this call reads and writes.
   */
  paths?: Paths;
  run?: RunCommand;
  say?: (line: string,) => void;
  now?: () => string;
}>;

/**
 Writes one plain line to standard output, where pacman shows hook output.

 @param line - the line
 */
function writeToStandardOutput(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Reports a failure to write the log on standard error, where pacman shows hook output.

 @param error - the caught failure
 */
function reportsLogFailure(error: unknown,): void {
  process.stderr
    .write(`${PROGRAM_NAME}: could not write the log: ${String(error,)}\n`,);
}

/**
 Reads and checks every input of one rebuild attempt and builds, skips or fails.

 @param options - the target, paths and seams

 @returns what happened, its message and the exit status

 @example
 ```ts
 await rebuild({ targets: 'usr/lib/modules/7.3.9-1-cachyos/build/Makefile\n', },);
 ```
 */
export async function rebuild(options: RebuildOptions = {},): Promise<Outcome> {
  // Planted processor cost for the start speed test's red control; removed in the next commit.
  const plantedUntil = performance.now() + 300;
  while (performance.now() < plantedUntil) {
    // The loop spends processor time so the speed test sees the cost.
  }
  /**
   The paths this call reads and writes.
   */
  const paths = options.paths ?? DEFAULT_PATHS;
  /**
   The command seam, real by default.
   */
  const run = options.run ?? runCommand;
  /**
   Where the person-facing message goes.
   */
  const say = options.say ?? writeToStandardOutput;
  /**
   The timestamp function used in the log.
   */
  const now = options.now ?? localTimestamp;
  /**
   Whether a failure exits non-zero for a person running the program by hand.
   */
  const manual = options.manual ?? false;
  /**
   The release the failure message and log headline name, once it is known.
   */
  const observed = {
    release: '',
  };
  try {
    /**
     The explicit release, or the absence when the hook's standard input carries it.
     */
    const named: Found<string> = options.release === undefined
      ? ABSENT
      : found(options.release,);
    /**
     The release this call was asked to rebuild for, or the absence when none was named.
     */
    const resolved = resolveRelease({
      named,
      targets: options.targets ?? '',
    },);
    if (!resolved.found) {
      return {
        kind: 'nothing-targeted',
        message: '',
        exitCode: EXIT_OK,
      };
    }
    /**
     The kernel release to build for.
     */
    const release = resolved.value;
    observed.release = release;
    /**
     The headers tree of the new kernel.
     */
    const treeDir = await verifiedHeadersTree({
      release,
      modulesDir: paths.modulesDir,
    },);
    /**
     Whether every installed object already names this kernel.
     */
    const already = await installedBuiltFor({
      objectDir: paths.objectDir,
      release,
    },);
    if (already) {
      /**
       The message a second run with nothing new prints.
       */
      const message = `OpenSnitch kernel program is already built for kernel ${release}; nothing was built.`;
      say(message,);
      try {
        await appendLog({
          paths,
          timestamp: now(),
          headline: `already built for kernel ${release}`,
          lines: [message,],
        },);
      }
      catch (error) {
        reportsLogFailure(error,);
      }
      return {
        kind: 'already-built',
        message,
        exitCode: EXIT_OK,
      };
    }
    /**
     The checked recipe folder and its owning account.
     */
    const recipe = await readRecipeUser({
      paths,
    },);
    /**
     What building and installing produced.
     */
    const attempt = await buildAndInstall({
      recipe,
      paths,
      release,
      treeDir,
      run,
    },);
    if (!attempt.ok) {
      return await recordFailure({
        paths,
        say,
        now,
        headline: `rebuild for kernel ${release} failed`,
        message: attempt.message,
        details: attempt.details,
        manual,
      },);
    }
    /**
     The message a successful rebuild prints.
     */
    const message = `OpenSnitch kernel program was rebuilt against the headers of kernel ${release} and installed.`;
    say(message,);
    try {
      await appendLog({
        paths,
        timestamp: now(),
        headline: `rebuilt for kernel ${release}`,
        lines: [message,],
        details: attempt.buildOutput,
      },);
    }
    catch (error) {
      reportsLogFailure(error,);
    }
    return {
      kind: 'built',
      message,
      exitCode: EXIT_OK,
    };
  }
  catch (error) {
    /**
     The plain sentence for the failure.
     */
    const plain = Error.isError(error,) && ('plain' in error)
      && ((typeof error.plain) === 'string')
      ? error.plain
      : 'The rebuild stopped because of an unexpected error.';
    /**
     The technical detail for the log.
     */
    const details = Error.isError(error,)
      ? `${error.name}: ${error.message}\n${error.stack ?? ''}`
      : String(error,);
    /**
     The plain message shown in pacman's output.
     */
    const message = [
      observed.release === ''
        ? 'OpenSnitch kernel program was not rebuilt.'
        : `OpenSnitch kernel program was not rebuilt for kernel ${observed.release}.`,
      plain,
      'The program already installed was left as it was.',
      `Read ${paths.logPath} for the details.`,
    ].join('\n',);
    return await recordFailure({
      paths,
      say,
      now,
      headline: observed.release === '' ? 'rebuild failed' : `rebuild for kernel ${observed.release} failed`,
      message,
      details,
      manual,
    },);
  }
}
