/**
 Writes the committed bundle files a red GitHub run built into the checkout.

 Given a run's number, or with none the newest failed `push-checks` run of the checked out branch, the command downloads
 the run's `plugin-bundles-built` artifact, validates every path against the checkout's committed bundle folders and
 writes only those files. It refuses a run of another commit unless `--allow-another-commit` is given, says each path it
 wrote, and commits nothing.

 The program runs no shell: every argument, the run's number included, reaches `gh` and `git` as one argv element.

 @module
 */

import {
  copyFile,
  mkdir,
  rm,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  artifactFilesOf,
  artifactRootOf,
  PLUGIN_BUNDLES_ARTIFACT_NAME,
} from './plugin-bundles-built-artifact.ts';
import { gitAnswerOf, type TakePluginBundlesProgramRunner, } from './take-plugin-bundles-programs.ts';
import {
  bundleFoldersAccept,
  downloadArtifactOf,
  namedRunOf,
  resolvedRunOf,
} from './take-plugin-bundles-run.ts';

export type {
  TakePluginBundlesProgramAnswer,
  TakePluginBundlesProgramRequest,
  TakePluginBundlesProgramRunner,
} from './take-plugin-bundles-programs.ts';

//region Taking the bundles

/**
 What the command reads, prints, and runs programs through.
 */
export type TakePluginBundlesOptions = {
  /**
   The checkout root every file and program reads.
   */
  readonly cwd: string;
  /**
   Command-line arguments after the program name.
   */
  readonly argv: readonly string[];
  /**
   Agent scratch folder that receives the temporary artifact download.
   */
  readonly temporaryRoot: string;
  /**
   Runs Git and GitHub's command-line program.
   */
  readonly run: TakePluginBundlesProgramRunner;
  /**
   Prints a line of the command's report.
   */
  readonly print: (line: string,) => void;
  /**
   Prints a refusal line.
   */
  readonly printError: (line: string,) => void;
};

/**
 Writes the built bundle files a red run kept into the checkout.

 @param options - checkout, arguments, runners and output sinks

 @returns 0 when every artifact file was written, and 1 on a refusal or failure

 @example
 ```ts
 const status = await takePluginBundles({ cwd, argv: [], run, print, printError });
 ```
 */
export async function takePluginBundles({
  cwd,
  argv,
  temporaryRoot,
  run,
  print,
  printError,
}: TakePluginBundlesOptions,): Promise<number> {
  /**
   The command line's run selection.
   */
  const named = namedRunOf({
    argv,
    printError,
  },);
  if (named.kind === 'refused') return 1;
  /**
   What `git rev-parse --show-toplevel` answered, so a Pants run from a package folder still writes paths from the
   repository root.
   */
  const rootAnswer = await gitAnswerOf({
    cwd,
    run,
    args: ['rev-parse', '--show-toplevel',],
  },);
  if (rootAnswer === undefined) {
    printError('::error::take-plugin-bundles: git rev-parse --show-toplevel failed, so the checkout root is unknown.',);
    return 1;
  }
  /**
   The checkout root every path is written relative to.
   */
  const root = rootAnswer.stdout.trim();
  if (root === '') {
    printError('::error::take-plugin-bundles: git rev-parse --show-toplevel printed no checkout root.',);
    return 1;
  }
  /**
   What `git rev-parse HEAD` answered in the checkout.
   */
  const headAnswer = await gitAnswerOf({
    cwd: root,
    run,
    args: ['rev-parse', 'HEAD',],
  },);
  if (headAnswer === undefined) {
    printError('::error::take-plugin-bundles: git rev-parse HEAD failed, so the checked out commit is unknown.',);
    return 1;
  }
  /**
   The checked out commit.
   */
  const head = headAnswer.stdout.trim();
  /**
   The run to take.
   */
  const metadata = await resolvedRunOf({
    cwd: root,
    run,
    named,
    printError,
  },);
  if (metadata === undefined) return 1;
  if ((metadata.headSha !== head) && (!named.allowAnotherCommit)) {
    printError(
      `::error::take-plugin-bundles: run ${metadata.runIdentifier} ran commit ${metadata.headSha}, but this checkout is `
        + `at ${head}; pass --allow-another-commit to take its bundles anyway.`,
    );
    return 1;
  }
  /**
   The folder the artifact was extracted into.
   */
  const downloadFolder = await downloadArtifactOf({
    cwd: root,
    temporaryRoot,
    run,
    runIdentifier: metadata.runIdentifier,
    printError,
  },);
  if (downloadFolder === undefined) return 1;
  try {
    /**
     The extracted artifact root.
     */
    const artifactRoot = await artifactRootOf({ downloadFolder, },);
    /**
     The artifact's files and any paths that were not regular files.
     */
    const artifact = await artifactFilesOf({ root: artifactRoot, },);
    if (artifact.refused.length > 0) {
      for (const path of artifact.refused) {
        printError(`::error::take-plugin-bundles: artifact path ${path} is not a regular file; nothing was written.`,);
      }
      return 1;
    }
    if (artifact.files.length === 0) {
      printError(
        `::error::take-plugin-bundles: run ${metadata.runIdentifier}'s ${PLUGIN_BUNDLES_ARTIFACT_NAME} artifact holds no files; nothing was written.`,
      );
      return 1;
    }
    if (!await bundleFoldersAccept({
      cwd: root,
      run,
      files: artifact.files,
      printError,
    },)) return 1;
    for (const path of artifact.files) {
      /**
       Destination of this artifact file in the checkout.
       */
      const destination = join(
        root,
        path,
      );
      await mkdir(
        dirname(destination,),
        { recursive: true, },
      );
      await copyFile(
        join(
          artifactRoot,
          path,
        ),
        destination,
      );
      print(`Wrote ${path}`,);
    }
    return 0;
  }
  finally {
    await rm(
      downloadFolder,
      {
        force: true,
        recursive: true,
      },
    );
  }
}

//endregion Taking the bundles
