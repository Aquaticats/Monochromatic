/**
 The x86-64 microarchitecture level a CachyOS image is built for, read from the
 host's glibc dynamic loader.

 Both the container base image resolver
 (`package/test-harness/core-matrix/src/cachyos-image.ts`) and mvm's plain
 CachyOS Server Edition guest take their level here, so one detector decides
 what both call `v4`, `v3` and `plain`.

 The level comes from the glibc loader's own report, the method the CachyOS
 `cachyos-repo.sh` installer uses: a level counts when its line ends in
 `(supported, searched)`, and `x86-64-v4` wins over `x86-64-v3`.

 @module
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 `execFile` with a promise result, which never goes through a shell.
 */
const execFileAsync = promisifyExecFile(execFile,);

//region Constants

/**
 CPU level of a CachyOS image: `v4` and `v3` name the x86-64 microarchitecture
 levels, `plain` the baseline.
 */
export type CachyosLevel = 'v4' | 'v3' | 'plain';

/**
 Smallest logger interface {@link readLoaderOutput} writes to.
 */
export type CachyosLevelLogger = {
  /**
   Write one debug line.
   */
  readonly debug?: (message: string,) => void;
};

/**
 Loader locations, in order of preference. `/lib64` is the path on Fedora,
 Ubuntu, Debian and Arch (where it links to `/usr/lib`); `/lib` is the path the
 CachyOS installer script reads.
 */
const LOADER_PATHS: readonly string[] = [
  '/lib64/ld-linux-x86-64.so.2',
  '/lib/ld-linux-x86-64.so.2',
] as const;

/**
 Wall-clock cap for one loader run, in milliseconds. `--help` returns at once.
 */
const LOADER_TIMEOUT_MS = 10_000;

/**
 Output cap for one loader run, in bytes. `--help` prints about a kilobyte.
 */
const LOADER_MAX_BUFFER_BYTES = 1_048_576;

/**
 Suffix the loader prints after a level it supports and searches for libraries.
 */
const SUPPORTED_SUFFIX = ' (supported, searched)';

/**
 Prefix of every level line the loader prints.
 */
const LEVEL_LINE_PREFIX = 'x86-64-v';

//endregion Constants

//region Errors

/**
 No glibc loader at a known path produced a level report (a non-glibc host such
 as Alpine, a missing file, or a failed run).
 */
export class LoaderUnavailableError extends Error {
  /**
   @param detail - What was tried and why each attempt failed
   */
  constructor(detail: string,) {
    super(`No glibc loader produced an x86-64 level report: ${detail}`,);
    this.name = 'LoaderUnavailableError';
  }
}

//endregion Errors

//region CPU level detection

/**
 Reads the x86-64 level report of the host's glibc dynamic loader.

 @param l - Logger written to at debug level; absent for no logging

 @returns the loader's `--help` output

 @throws LoaderUnavailableError when no loader at a known path ran successfully

 @example
 ```ts
 const report = await readLoaderOutput();
 ```
 */
export async function readLoaderOutput({ l, }: {
  readonly l?: CachyosLevelLogger;
} = {},): Promise<string> {
  /**
   Why each loader path failed, for the thrown error.
   */
  const failures: string[] = [];

  for (const loaderPath of LOADER_PATHS) {
    try {
      /* oxlint-disable no-await-in-loop -- the second path is only tried after the first fails */
      /**
       Loader run; rejects when the file is missing, exits non-zero or times out.
       */
      const run = await execFileAsync(
        loaderPath,
        ['--help',],
        {
          encoding: 'utf8',
          timeout: LOADER_TIMEOUT_MS,
          maxBuffer: LOADER_MAX_BUFFER_BYTES,
        },
      );
      /* oxlint-enable no-await-in-loop */
      l?.debug?.(`read the level report of ${loaderPath}`,);
      return run.stdout;
    }
    catch (error) {
      /**
       Failure text for the log line and the thrown error.
       */
      const failure = `${loaderPath}: ${String(error,)}`;
      l?.debug?.(`loader did not run: ${failure}`,);
      failures.push(failure,);
    }
  }

  throw new LoaderUnavailableError(failures.join('; ',),);
}

/**
 Result of reading the loader's level report.
 */
export type LevelDetection = {
  /**
   Highest CachyOS level the report supports.
   */
  readonly level: CachyosLevel;
  /**
   Why that level was chosen.
   */
  readonly reason: string;
};

/**
 Picks the highest CachyOS image level the loader reports as supported.

 Matches the CachyOS installer: a level counts when its line ends in
 `(supported, searched)`. `x86-64-v4` wins over `x86-64-v3`; a report with level
 lines but neither, or with no level lines at all, picks `plain`, with a reason
 that tells the two apart.

 @param loaderOutput - Text printed by `ld-linux-x86-64.so.2 --help`

 @returns the level and the reason it was chosen

 @example
 ```ts
 detectCachyosLevel('  x86-64-v3 (supported, searched)').level; // 'v3'
 ```
 */
export function detectCachyosLevel(loaderOutput: string,): LevelDetection {
  /**
   Trimmed lines naming an `x86-64-vN` level, supported or not.
   */
  const levelLines = loaderOutput
    .split('\n',)
    .map(function trimLine(line: string,): string {
      return line.trim();
    },)
    .filter(function isLevelLine(line: string,): boolean {
      return line.startsWith(LEVEL_LINE_PREFIX,);
    },);
  /**
   Level names the loader reports as supported and searched, such as `x86-64-v4`.
   */
  const supported: ReadonlySet<string> = new Set(
    levelLines
      .filter(function isSupported(line: string,): boolean {
        return line.endsWith(SUPPORTED_SUFFIX,);
      },)
      .map(function levelName(line: string,): string {
        return line.slice(
          0,
          line.length - SUPPORTED_SUFFIX.length,
        );
      },),
  );

  if (supported.has('x86-64-v4',)) {
    return {
      level: 'v4',
      reason: 'the loader reports x86-64-v4 (supported, searched)',
    };
  }

  if (supported.has('x86-64-v3',)) {
    return {
      level: 'v3',
      reason: 'the loader reports x86-64-v3 (supported, searched) and not x86-64-v4',
    };
  }

  if (levelLines.length > 0) {
    return {
      level: 'plain',
      reason: 'the loader lists x86-64 levels but reports neither v4 nor v3 as supported and searched',
    };
  }

  return {
    level: 'plain',
    reason: 'the loader printed no x86-64 level lines',
  };
}

//endregion CPU level detection
