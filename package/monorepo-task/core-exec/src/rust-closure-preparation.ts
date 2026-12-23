/**
 Prepares the five Rust package folders whose closure check needs more than the Ubuntu packages the repository's table
 names, and leaves every other folder alone with a sentence saying so.

 - `package/ide/app`: writes the placeholder runtime and crate-license artifacts its `build.rs` embeds for `cargo check`.
 - `package/terminal/app`: installs the locked Zig, fetches the package's Cargo dependencies, then runs the package's
   Ghostty offline-input fetch task. The fetch reads `cargo metadata --locked --offline`, which fails with status 101 on
   an empty Cargo cache, so the fetch runs after `cargo fetch --locked`.
 - `package/windows-firewall/*`: adds the package's Rust target from its prerequisite manifest to the locked toolchain.

 The behavior of a folder is chosen from its `monochromatic-lint.prerequisites.jsonc`, not from a list of package names.

 @module
 */

import { homedir, } from 'node:os';
import {
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  PreparationCommandError,
  runPreparationCommand,
  type PreparationCommandRunner,
} from './rust-closure-preparation-command.ts';
import { prepareIdeRuntimeArtifacts, } from './rust-closure-preparation-ide-runtime.ts';
import {
  prepareGhosttyOfflineInputs,
  prepareRustTarget,
} from './rust-closure-preparation-packages.ts';
import {
  readPreparationNeeds,
  type PreparationNeeds,
} from './rust-closure-preparation-repository.ts';

export { PreparationCommandError, } from './rust-closure-preparation-command.ts';
export {
  readPreparationNeeds,
  readRepositoryPins,
} from './rust-closure-preparation-repository.ts';
export type {
  PreparationCommand,
  PreparationCommandAnswer,
  PreparationCommandRunner,
} from './rust-closure-preparation-command.ts';

//region Shared names and options

/**
 Environment variables a preparation run reads.
 */
export type PreparationEnvironment = {
  /**
   Search path used to find `zig` and to choose where its link goes.
   */
  readonly PATH?: string;
  /**
   Runner file that later workflow steps read `PATH` additions from.
   */
  readonly GITHUB_PATH?: string;
};

/**
 Options shared by the preparation program and its injected test seams.

 @example
 ```ts
 const result = await prepareRustClosurePackages({ folders: ['package/ide/app',], });
 ```
 */
export type PreparePackagesOptions = {
  /**
   Package folders passed on the command line, relative to the repository root or absolute.
   */
  readonly folders: readonly string[];
  /**
   Repository root, defaulting to the current working directory.
   */
  readonly repoRoot?: string;
  /**
   User's home directory that receives installed tools, defaulting to the OS home directory.
   */
  readonly home?: string;
  /**
   Environment read for `PATH` and the lock platform, defaulting to this process's environment.
   */
  readonly environment?: PreparationEnvironment;
  /**
   Lock platform id, overridden only by a test.
   */
  readonly platformId?: string;
  /**
   Runs every external command, defaulting to the real program runner.
   */
  readonly run?: PreparationCommandRunner;
  /**
   Downloads the Zig archive, defaulting to Node's `fetch`.
   */
  readonly download?: (url: string,) => Promise<Uint8Array>;
  /**
   Returns the current time in milliseconds, used to report each folder's preparation seconds.
   */
  readonly now?: () => number;
  /**
   Writes one progress line, defaulting to standard output.
   */
  readonly say?: (line: string,) => void;
};

/**
 Options for the program entry, which also prints its error line to standard error.
 */
export type RunPreparationProgramOptions = PreparePackagesOptions & {
  /**
   Writes the failure line, defaulting to standard error.
   */
  readonly sayError?: (line: string,) => void;
};

/**
 One package folder's finished preparation.

 @example
 ```ts
 const result: FolderPreparationResult = { folder: 'package/ide/app', summary: '...', seconds: 0.42, };
 ```
 */
export type FolderPreparationResult = {
  /**
   Package folder relative to the repository root with forward slashes.
   */
  readonly folder: string;
  /**
   What the preparation did, or that there was nothing to prepare.
   */
  readonly summary: string;
  /**
   Elapsed preparation seconds.
   */
  readonly seconds: number;
};

/**
 Milliseconds in a second, for dividing a clock difference into seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Fraction digits printed for each preparation's seconds.
 */
const SECONDS_FRACTION_DIGITS = 2;

/**
 Prefix of the program's own lines.
 */
const PROGRAM_LABEL = 'prepare-rust-closure-packages';

/**
 Timeout for downloading a locked large archive, in milliseconds.

 Measured 2026-12-23 on a rented Google Cloud Ubuntu machine: ziglang.org sent 1,048,576 bytes in 7.69 seconds
 (136,346 bytes per second), so the 57,411,036-byte Zig archive takes about 421 seconds; 1,800,000 milliseconds leaves
 room for a slower link than that measurement.
 */
const ARCHIVE_DOWNLOAD_TIMEOUT_MS = 1_800_000;

//endregion Shared names and options

//region Package folder paths and printer defaults

/**
 Writes one line to standard output.

 @param line - text without a line break
 */
function defaultSay(line: string,): void {
  process.stdout
    .write(`${line}\n`,);
}

/**
 Writes one line to standard error.

 @param line - text without a line break
 */
function defaultSayError(line: string,): void {
  process.stderr
    .write(`${line}\n`,);
}

/**
 Returns the current clock reading in milliseconds.

 @returns The clock reading
 */
function defaultNow(): number {
  return performance.now();
}

/**
 Reads the environment variables this program uses from this process's environment.

 @returns The environment subset the preparation reads
 */
function defaultEnvironment(): PreparationEnvironment {
  /**
   This process's environment.
   */
  const current = process.env;
  return {
    ...(current.PATH === undefined ? {} : { PATH: current.PATH, }),
    ...(current.GITHUB_PATH === undefined ? {} : { GITHUB_PATH: current.GITHUB_PATH, }),
  };
}

/**
 Downloads a locked archive address into bytes, with a timeout sized for a large archive on a slow link.

 @param url - Archive address

 @returns The archive bytes

 @throws When the request fails or the response is not successful
 */
async function downloadLockedArchive(url: string,): Promise<Uint8Array> {
  /**
   HTTP response for the archive address.
   */
  const response = await fetch(
    url,
    {
      redirect: 'follow',
      signal: AbortSignal.timeout(ARCHIVE_DOWNLOAD_TIMEOUT_MS,),
    },
  );
  if (!response.ok) {
    throw new Error(`downloading ${url} answered HTTP ${String(response.status,)}`,);
  }
  return new Uint8Array(await response.arrayBuffer(),);
}

/**
 Normalizes a command-line folder argument to a repository-relative forward-slash folder.

 @param repoRoot - Repository root

 @param argument - Folder argument as typed on the command line

 @returns Folder relative to the root
 */
function folderFromArgument({
  repoRoot,
  argument,
}: {
  readonly repoRoot: string;
  readonly argument: string;
}): string {
  return relative(
    repoRoot,
    resolve(
      repoRoot,
      argument,
    ),
  )
    .split(sep,)
    .join('/',);
}

/**
 Reads the preparation needs of one folder, treating a folder outside the repository as having none.

 @param folder - Repository-relative folder

 @param packageFolder - Absolute package folder

 @returns The folder's preparation needs
 */
async function preparationNeedsOf({
  folder,
  packageFolder,
}: {
  readonly folder: string;
  readonly packageFolder: string;
}): Promise<PreparationNeeds> {
  /**
   Whether the folder argument pointed outside the repository.
   */
  const outsideRepository = (folder === '')
    || (folder === '..')
    || folder.startsWith('../',);
  if (outsideRepository) {
    return {
      ideRuntimeArtifacts: false,
      ghosttyOfflineInputs: false,
    };
  }
  return await readPreparationNeeds(packageFolder,);
}

//endregion Package folder paths and printer defaults

//region Preparing folders and reporting each one

/**
 Prepares every given package folder and prints one line per folder with its elapsed seconds.

 @param folders - Package folders passed on the command line

 @param repoRoot - Repository root, defaulting to the current working directory

 @param home - User's home directory, defaulting to the OS home directory

 @param environment - Environment read for `PATH` and the runner path file

 @param platformId - Lock platform id, overridden only by a test

 @param run - Runs every external command

 @param download - Downloads the Zig archive

 @param now - Returns the current time in milliseconds

 @param say - Writes one progress line

 @returns One result per folder, in argument order

 @throws {@link PreparationCommandError} When a command fails, with its own exit status; other errors also end the
   run red

 @example
 ```ts
 const results = await prepareRustClosurePackages({ folders: ['package/terminal/app', 'package/other/cli',], });
 ```
 */
export async function prepareRustClosurePackages({
  folders,
  repoRoot = process.cwd(),
  home = homedir(),
  environment = defaultEnvironment(),
  platformId,
  run = runPreparationCommand,
  download = downloadLockedArchive,
  now = defaultNow,
  say = defaultSay,
}: PreparePackagesOptions,): Promise<readonly FolderPreparationResult[]> {
  /**
   Results collected in argument order.
   */
  const results: FolderPreparationResult[] = [];
  /**
   Current `PATH` value the preparation reads and extends for Zig.
   */
  const pathValue = environment.PATH ?? '';
  for (const argument of folders) {
    /**
     Normalized folder relative to the repository root.
     */
    const folder = folderFromArgument({
      repoRoot,
      argument,
    },);
    /**
     Clock reading before this folder's preparation.
     */
    const started = now();
    /**
     Absolute package folder inside the repository.
     */
    const packageFolder = join(
      repoRoot,
      folder,
    );
    /**
     The prerequisites this folder's manifest names.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- folders are prepared one at a time in argument order
    const needs = await preparationNeedsOf({
      folder,
      packageFolder,
    },);
    /**
     Sentences describing what this folder's preparation did.
     */
    const actions: string[] = [];
    if (needs.ideRuntimeArtifacts) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- folders share the target tree and output order; one folder finishes before the next starts
      actions.push(await prepareIdeRuntimeArtifacts({
        folder,
        packageFolder,
        run,
      },),);
    }
    if (needs.ghosttyOfflineInputs) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- Zig must be installed before the fetch script runs, and one folder finishes before the next starts
      actions.push(await prepareGhosttyOfflineInputs({
        folder,
        packageFolder,
        repoRoot,
        home,
        pathValue,
        ...(platformId === undefined ? {} : { platformId, }),
        run,
        download,
        environment,
      },),);
    }
    if (needs.rustTarget !== undefined) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one folder finishes before the next starts, keeping the log ordered
      actions.push(await prepareRustTarget({
        folder,
        target: needs.rustTarget,
        repoRoot,
        ...(platformId === undefined ? {} : { platformId, }),
        run,
      },),);
    }
    /**
     Sentence printed for this folder.
     */
    const summary = actions.length === 0
      ? `nothing to prepare for ${folder}`
      : actions.join('; ',);
    /**
     Elapsed preparation seconds for this folder.
     */
    const seconds = (now() - started) / MILLISECONDS_PER_SECOND;
    say(`${PROGRAM_LABEL}: ${folder}: ${summary} (${seconds.toFixed(SECONDS_FRACTION_DIGITS,)} s)`,);
    results.push({
      folder,
      summary,
      seconds,
    },);
  }
  return results;
}

/**
 Runs the preparation program, printing its failure line and returning the process exit status.

 @param options - Package folders, repository context and injected seams

 @returns Zero on success, a failed command's own status, or one for any other failure

 @example
 ```ts
 process.exitCode = await runPreparationProgram({ folders: process.argv.slice(2), });
 ```
 */
export async function runPreparationProgram(
  options: RunPreparationProgramOptions,
): Promise<number> {
  /**
   Writes the failure line.
   */
  const sayError = options.sayError ?? defaultSayError;
  try {
    await prepareRustClosurePackages(options,);
    return 0;
  }
  catch (error) {
    /**
     The caught error rendered as text.
     */
    const message = String(error,);
    sayError(`${PROGRAM_LABEL}: ${message}`,);
    if (error instanceof PreparationCommandError) return error.status;
    return 1;
  }
}

//endregion Preparing folders and reporting each one
