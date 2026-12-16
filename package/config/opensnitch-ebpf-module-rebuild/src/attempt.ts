// Building the local recipe as its owner, extracting the package it made, verifying the objects name the new
// kernel, and installing them only when every check holds.

import {
  buildArguments,
  createUnameShim,
  extractPackage,
  packageFileFromListing,
  packageListArguments,
  removeTemporaryDirectory,
  runMakepkgAsUser,
} from './build.ts';
import type {
  RunCommand,
} from './command.ts';
import type {
  Account,
  InstalledConfig,
} from './config.ts';
import type {
  Found,
} from './found.ts';
import {
  createStageDirectory,
  installStagedObjects,
  missingStagedObjects,
} from './install.ts';
import {
  missingBcInOutput,
  type Paths,
} from './report.ts';

/**
 What building and installing produced: either the build's output or the plain failure to report.
 */
export type Attempt = Readonly<{
  ok: true;
  buildOutput: string;
}> | Readonly<{
  ok: false;
  message: string;
  details: string;
}>;

/**
 The recipe folder and the ordinary account that owns it, already checked.
 */
export type Recipe = Readonly<{
  config: InstalledConfig;
  account: Account;
}>;

/**
 Extracts the built package, verifies its objects name the requested kernel, and installs them.

 @param paths - where temporary folders and installed objects live

 @param release - the kernel release the objects must name

 @param packageFile - the package archive the build wrote

 @param buildOutput - what the build printed

 @param run - the command seam

 @returns the build output on success, or the failure to report
 */
async function installBuiltPackage({
  paths,
  release,
  packageFile,
  buildOutput,
  run,
}: Readonly<{
  paths: Paths;
  release: string;
  packageFile: Found<string>;
  buildOutput: string;
  run: RunCommand;
}>): Promise<Attempt> {
  if (!packageFile.found) {
    return {
      ok: false,
      message: [
        `OpenSnitch kernel program was not rebuilt for kernel ${release}.`,
        'The build finished, but the program could not find the package file it made, so the installed program was left as it was.',
        `The whole build output is in ${paths.logPath}.`,
      ].join('\n',),
      details: buildOutput,
    };
  }
  /**
   The short-lived folder the package is extracted into.
   */
  const stageDir = await createStageDirectory({
    temporaryRoot: paths.temporaryRoot,
  },);
  try {
    /**
     What `bsdtar` answered while extracting the package.
     */
    const extracted = await extractPackage({
      packageFile: packageFile.value,
      stageDir,
      run,
    },);
    /**
     The staged object names that do not carry the requested kernel's marker.
     */
    const missing = extracted.ok
      ? await missingStagedObjects({
        stageDir,
        release,
      },)
      : [];
    if ((!extracted.ok) || (missing.length > 0)) {
      /**
       The plain message naming what kept the new objects from being installed.
       */
      const message = !extracted.ok
        ? [
          `OpenSnitch kernel program was not rebuilt for kernel ${release}.`,
          'The build finished, but its package file could not be read, so the installed program was left as it was.',
          `The whole build output is in ${paths.logPath}.`,
        ].join('\n',)
        : [
          `OpenSnitch kernel program was not installed for kernel ${release}.`,
          `The build finished, but the files it produced do not name kernel ${release}, so they were not installed.`,
          'The program already installed was left as it was.',
          `The whole build output is in ${paths.logPath}.`,
        ].join('\n',);
      /**
       The technical detail for the log.
       */
      const details = !extracted.ok
        ? `${buildOutput}\n${extracted.output}`
        : `missing kernel marker in: ${missing.join(', ')}\n${buildOutput}`;
      await removeTemporaryDirectory({
        directory: stageDir,
      },);
      return {
        ok: false,
        message,
        details,
      };
    }
    await installStagedObjects({
      stageDir,
      objectDir: paths.objectDir,
    },);
    await removeTemporaryDirectory({
      directory: stageDir,
    },);
    return {
      ok: true,
      buildOutput,
    };
  }
  catch (error) {
    await removeTemporaryDirectory({
      directory: stageDir,
    },);
    throw error;
  }
}

/**
 Runs `makepkg` as the recipe's owner, asks where the package is, and installs it after verification.

 @param recipe - the recipe folder and its owning account

 @param paths - where temporary folders and installed objects live

 @param release - the kernel release the objects must name

 @param treeDir - the new headers tree

 @param run - the command seam

 @returns the build output on success, or the failure to report

 @example
 ```ts
 await buildAndInstall({ recipe, paths: DEFAULT_PATHS, release: '7.3.9-1-cachyos', treeDir, run: runCommand, },);
 ```
 */
export async function buildAndInstall({
  recipe,
  paths,
  release,
  treeDir,
  run,
}: Readonly<{
  recipe: Recipe;
  paths: Paths;
  release: string;
  treeDir: string;
  run: RunCommand;
}>): Promise<Attempt> {
  /**
   The short-lived folder holding the `uname` shim that names the new tree.
   */
  const shimDir = await createUnameShim({
    release,
    temporaryRoot: paths.temporaryRoot,
  },);
  try {
    /**
     What `makepkg` answered while building the recipe.
     */
    const buildResult = await runMakepkgAsUser({
      buildUser: recipe.config
        .buildUser,
      home: recipe.account
        .home,
      recipeDir: recipe.config
        .recipeDir,
      treeDir,
      shimDir,
      args: buildArguments(),
      run,
    },);
    if (!buildResult.ok) {
      /**
       Whether the build stopped because `makepkg` found `bc` missing.
       */
      const missingBc = missingBcInOutput({
        output: buildResult.output,
      },);
      await removeTemporaryDirectory({
        directory: shimDir,
      },);
      return {
        ok: false,
        message: missingBc
          ? [
            `OpenSnitch kernel program was not rebuilt for kernel ${release}.`,
            'The build stopped because the program bc is missing. Install it with "sudo pacman --sync --needed --asexplicit bc" and run the rebuild again.',
            'The program already installed was left as it was.',
            `The whole build output is in ${paths.logPath}.`,
          ].join('\n',)
          : [
            `OpenSnitch kernel program was not rebuilt for kernel ${release}.`,
            'The build failed, so the program already installed was left as it was.',
            `The whole build output is in ${paths.logPath}.`,
          ].join('\n',),
        details: buildResult.output,
      };
    }
    /**
     What `makepkg --packagelist` answered after the build.
     */
    const listed = await runMakepkgAsUser({
      buildUser: recipe.config
        .buildUser,
      home: recipe.account
        .home,
      recipeDir: recipe.config
        .recipeDir,
      treeDir,
      shimDir,
      args: packageListArguments(),
      run,
    },);
    /**
     The package file path, or the absence when `makepkg` named none.
     */
    const packageFile: Found<string> = listed.ok
      ? packageFileFromListing({
        output: listed.output,
        recipeDir: recipe.config
          .recipeDir,
      },)
      : {
        found: false,
      };
    /**
     The failure to report when no package file was named.
     */
    const missingPackage: Attempt = {
      ok: false,
      message: [
        `OpenSnitch kernel program was not rebuilt for kernel ${release}.`,
        'The build finished, but the program could not find the package file it made, so the installed program was left as it was.',
        `The whole build output is in ${paths.logPath}.`,
      ].join('\n',),
      details: `${buildResult.output}\n${listed.output}`,
    };
    /**
     The attempt's answer, either the missing package or the installation result.
     */
    const attempt = !listed.ok
      ? missingPackage
      : await installBuiltPackage({
        paths,
        release,
        packageFile,
        buildOutput: buildResult.output,
        run,
      },);
    await removeTemporaryDirectory({
      directory: shimDir,
    },);
    return attempt;
  }
  catch (error) {
    await removeTemporaryDirectory({
      directory: shimDir,
    },);
    throw error;
  }
}
