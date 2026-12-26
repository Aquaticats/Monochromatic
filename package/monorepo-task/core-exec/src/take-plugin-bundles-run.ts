/**
 Resolving, downloading and checking the run whose built plugin bundles the command takes.

 Every refusal prints one line and returns nothing to the caller, so the caller writes no file when any check fails.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { parseArgs, } from 'node:util';

import {
  committedPluginBundlesOf,
  type CommittedPluginBundle,
} from './ci-push-checks-plugin-bundles-discovery.ts';
import { pathsOfNullSeparatedListing, } from './ci-push-checks-plugin-bundles-git.ts';
import {
  bundleFilePathWithinFolders,
  PLUGIN_BUNDLES_ARTIFACT_NAME,
} from './plugin-bundles-built-artifact.ts';
import {
  gitAnswerOf,
  isRunIdentifier,
  newestFailedRunOf,
  PUSH_CHECKS_WORKFLOW,
  runMetadataOf,
  type TakePluginBundlesProgramRunner,
} from './take-plugin-bundles-programs.ts';

//region Constants

/**
 Prefix of the temporary download folder inside the agent scratch folder.
 */
const TEMP_FOLDER_PREFIX = 'take-plugin-bundles-';

//endregion Constants

//region Types

/**
 The parsed command line's run selection, or a refusal already printed.
 */
export type NamedRun =
  | {
    readonly kind: 'named';
    readonly runIdentifier: string;
    readonly allowAnotherCommit: boolean;
  }
  | {
    readonly kind: 'newest';
    readonly allowAnotherCommit: boolean;
  }
  | { readonly kind: 'refused' };

/**
 The run resolved for this invocation: its number and head commit.
 */
export type ResolvedRun = {
  readonly runIdentifier: string;
  readonly headSha: string;
};

//endregion Types

//region Command line

/**
 Resolves the command line's optional run number and another-commit option.

 @param argv - command-line arguments after the program name

 @param printError - prints a refusal line

 @returns the named run, the newest-run request, or a refusal

 @example
 ```ts
 namedRunOf({ argv: ['123'], printError });
 ```
 */
export function namedRunOf({
  argv,
  printError,
}: {
  readonly argv: readonly string[];
  readonly printError: (line: string,) => void;
},): NamedRun {
  /**
   The parsed command line.
   */
  let parsed: {
    readonly values: {
      readonly 'allow-another-commit'?: boolean;
      readonly run?: string;
    };
    readonly positionals: readonly string[];
  };
  try {
    parsed = parseArgs({
      args: [...argv,],
      options: {
        'allow-another-commit': { type: 'boolean', },
        run: { type: 'string', },
      },
      allowPositionals: true,
      strict: true,
    },);
  }
  catch (error) {
    printError(`::error::take-plugin-bundles: ${String(error,)}`,);
    return { kind: 'refused', };
  }
  /**
   Whether a run of another commit may be taken.
   */
  const allowAnotherCommit = parsed.values['allow-another-commit'] === true;
  /**
   The run number named on the command line, when it was.
   */
  const namedRun = parsed.positionals[0] ?? parsed.values.run ?? '';
  if ((parsed.positionals.length > 1) || ((parsed.positionals[0] !== undefined) && (parsed.values.run !== undefined))) {
    printError('::error::take-plugin-bundles: give at most one run number, either as an argument or as --run.',);
    return { kind: 'refused', };
  }
  if ((namedRun !== '') && (!isRunIdentifier(namedRun,))) {
    printError(`::error::take-plugin-bundles: run number must be decimal digits, not "${namedRun}".`,);
    return { kind: 'refused', };
  }
  return namedRun === ''
    ? { kind: 'newest', allowAnotherCommit, }
    : {
      kind: 'named',
      runIdentifier: namedRun,
      allowAnotherCommit,
    };
}

//endregion Command line

//region Resolving and downloading one run

/**
 Resolves which run to take, from its number or from the checked out branch's newest failed run.

 @param cwd - checkout root

 @param run - program runner

 @param named - the command line's run selection

 @param printError - prints a refusal line

 @returns the resolved run, or `undefined` when a refusal was printed

 @example
 ```ts
 await resolvedRunOf({ cwd, run, named: { kind: 'newest', allowAnotherCommit: false }, printError });
 ```
 */
export async function resolvedRunOf({
  cwd,
  run,
  named,
  printError,
}: {
  readonly cwd: string;
  readonly run: TakePluginBundlesProgramRunner;
  readonly named: NamedRun;
  readonly printError: (line: string,) => void;
},): Promise<ResolvedRun | undefined> {
  if (named.kind === 'refused') return undefined;
  if (named.kind === 'named') {
    /**
     What GitHub answered for the named run.
     */
    const metadata = await runMetadataOf({
      run,
      cwd,
      runIdentifier: named.runIdentifier,
    },);
    if (metadata === undefined) {
      printError(`::error::take-plugin-bundles: gh run view could not read run ${named.runIdentifier}.`,);
      return undefined;
    }
    return metadata;
  }
  /**
   What `git branch --show-current` answered.
   */
  const branchAnswer = await gitAnswerOf({
    cwd,
    run,
    args: ['branch', '--show-current',],
  },);
  if (branchAnswer === undefined) {
    printError('::error::take-plugin-bundles: git branch --show-current failed, so the checked out branch is unknown.',);
    return undefined;
  }
  /**
   The checked out branch name, empty for a detached checkout.
   */
  const branch = branchAnswer.stdout.trim();
  if (branch === '') {
    printError('::error::take-plugin-bundles: no branch is checked out; give the run number to take.',);
    return undefined;
  }
  /**
   The newest failed run of this branch.
   */
  const lookup = await newestFailedRunOf({
    run,
    cwd,
    branch,
  },);
  if (lookup.kind === 'failed') {
    printError(`::error::take-plugin-bundles: ${lookup.reason}; give the run number to take.`,);
    return undefined;
  }
  if (lookup.kind === 'none') {
    printError(
      `::error::take-plugin-bundles: no failed ${PUSH_CHECKS_WORKFLOW} run was found on branch ${branch}; give the run number to take.`,
    );
    return undefined;
  }
  return {
    runIdentifier: lookup.runIdentifier,
    headSha: lookup.headSha,
  };
}

/**
 Downloads one run's artifact into a temporary folder under the agent scratch folder.

 The scratch folder follows rule `ATH`: `gh`'s AppArmor profile on this machine refuses to open a destination folder
 inside the checkout, and allows the account's `temp/agent` folder.

 @param cwd - checkout root

 @param temporaryRoot - folder that receives the temporary download folder

 @param run - program runner

 @param runIdentifier - the run's number

 @param printError - prints a refusal line

 @returns the folder the artifact was extracted into, or `undefined` when GitHub had no artifact to give

 @example
 ```ts
 await downloadArtifactOf({ cwd, temporaryRoot, run, runIdentifier: '123', printError });
 ```
 */
export async function downloadArtifactOf({
  cwd,
  temporaryRoot,
  run,
  runIdentifier,
  printError,
}: {
  readonly cwd: string;
  readonly temporaryRoot: string;
  readonly run: TakePluginBundlesProgramRunner;
  readonly runIdentifier: string;
  readonly printError: (line: string,) => void;
},): Promise<string | undefined> {
  await mkdir(
    temporaryRoot,
    { recursive: true, mode: 0o700, },
  );
  /**
   The temporary folder `gh run download` extracts the artifact into.
   */
  const downloadFolder = await mkdtemp(join(
    temporaryRoot,
    TEMP_FOLDER_PREFIX,
  ),);
  /**
   What `gh run download` answered.
   */
  const downloaded = await run({
    file: 'gh',
    args: [
      'run',
      'download',
      runIdentifier,
      '--name',
      PLUGIN_BUNDLES_ARTIFACT_NAME,
      '--dir',
      downloadFolder,
    ],
    cwd,
  },);
  if (downloaded.status !== 0) {
    /**
     GitHub's own last words, when it wrote any.
     */
    const reason = downloaded.stderr.trim();
    printError(
      `::error::take-plugin-bundles: run ${runIdentifier} has no ${PLUGIN_BUNDLES_ARTIFACT_NAME} artifact to take `
        + `(gh run download ended with status ${String(downloaded.status,)}${reason === '' ? '' : `: ${reason}`}).`,
    );
    await rm(
      downloadFolder,
      {
        force: true,
        recursive: true,
      },
    );
    return undefined;
  }
  return downloadFolder;
}

//endregion Resolving and downloading one run

//region Validating artifact paths

/**
 Validates every artifact path against the checkout's committed bundle folders.

 @param cwd - checkout root

 @param run - program runner

 @param files - artifact files, from its root

 @param printError - prints a refusal line

 @returns whether every file may be written

 @example
 ```ts
 await bundleFoldersAccept({ cwd, run, files, printError });
 ```
 */
export async function bundleFoldersAccept({
  cwd,
  run,
  files,
  printError,
}: {
  readonly cwd: string;
  readonly run: TakePluginBundlesProgramRunner;
  readonly files: readonly string[];
  readonly printError: (line: string,) => void;
},): Promise<boolean> {
  /**
   What `git ls-files` answered in the checkout.
   */
  const listing = await gitAnswerOf({
    cwd,
    run,
    args: ['ls-files', '-z',],
  },);
  if (listing === undefined) {
    printError('::error::take-plugin-bundles: git ls-files failed, so the committed bundle folders are unknown.',);
    return false;
  }
  /**
   Every committed bundle folder in the checkout.
   */
  const bundleFolders = committedPluginBundlesOf({
    trackedPaths: pathsOfNullSeparatedListing({ text: listing.stdout, },),
  },).map(function folderOf(bundle: CommittedPluginBundle,): string {
    return bundle.folder;
  },);
  for (const path of files) {
    /**
     Whether the path stays inside one committed bundle folder.
     */
    const inside = bundleFilePathWithinFolders({
      bundleFolders,
      path,
    },);
    if (!inside.present) {
      printError(
        `::error::take-plugin-bundles: artifact path ${path} is outside the committed plugin bundle folders; nothing was written.`,
      );
      return false;
    }
  }
  return true;
}

//endregion Validating artifact paths
