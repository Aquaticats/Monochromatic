/**
 Prepares the five Rust package folders whose closure check needs more than the Ubuntu packages the repository's table
 names, and leaves every other folder alone with a sentence saying so.

 - `package/ide/app`: writes the placeholder runtime and crate-license artifacts its `build.rs` embeds for `cargo check`
   on a GitHub Actions runner only.
 - `package/terminal/app`: checks the locked Zig is on `PATH`, fetches the package's Cargo dependencies, then runs the
   package's Ghostty offline-input fetch task. The fetch reads `cargo metadata --locked --offline`, which fails with
   status 101 on an empty Cargo cache, so the fetch runs after `cargo fetch --locked`.
 - `package/windows-firewall/*`: adds the package's Rust target from its prerequisite manifest to the locked toolchain.

 The behavior of a folder is chosen from its `monochromatic-lint.prerequisites.jsonc`, not from a list of package names.

 @module
 */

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
   Search path passed to the commands that run Zig.
   */
  readonly PATH?: string;
  /**
   Whether this is a GitHub Actions runner, the only place the IDE placeholders may be written.
   */
  readonly GITHUB_ACTIONS?: string;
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
   Environment read for `PATH`, defaulting to this process's environment.
   */
  readonly environment?: PreparationEnvironment;
  /**
   Runs every external command, defaulting to the real program runner.
   */
  readonly run?: PreparationCommandRunner;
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
    ...(current.GITHUB_ACTIONS === undefined ? {} : { GITHUB_ACTIONS: current.GITHUB_ACTIONS, }),
  };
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

 @param environment - Environment read for `PATH` and `GITHUB_ACTIONS`

 @param run - Runs every external command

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
  environment = defaultEnvironment(),
  run = runPreparationCommand,
  now = defaultNow,
  say = defaultSay,
}: PreparePackagesOptions,): Promise<readonly FolderPreparationResult[]> {
  /**
   Results collected in argument order.
   */
  const results: FolderPreparationResult[] = [];
  /**
   Current `PATH` value the preparation passes to the commands that run Zig.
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
        githubActions: environment.GITHUB_ACTIONS === 'true',
      },),);
    }
    if (needs.ghosttyOfflineInputs) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one folder finishes before the next starts, keeping the log ordered
      actions.push(await prepareGhosttyOfflineInputs({
        folder,
        packageFolder,
        repoRoot,
        pathValue,
        run,
      },),);
    }
    if (needs.rustTarget !== undefined) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one folder finishes before the next starts, keeping the log ordered
      actions.push(await prepareRustTarget({
        folder,
        target: needs.rustTarget,
        repoRoot,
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
