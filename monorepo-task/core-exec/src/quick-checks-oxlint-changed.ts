#!/usr/bin/env node

/**
 The quick check that runs the Oxlint package check over the changed TypeScript files only, when the worktree's package
 links are ready.

 Usage:

 ```sh
 SINCE=<base commit> node package/monorepo-task/core-exec/src/quick-checks-oxlint-changed.ts
 ```

 @module
 */

import { availableParallelism, } from 'node:os';
import {
  join,
  relative,
} from 'node:path';

import {
  buildForTheLint,
  buildInOneCall,
  missingBuildOf,
} from './ci-push-checks-oxlint-builds.ts';
import { isCleanOxlintRun, } from './ci-push-checks-oxlint-packages.ts';
import {
  buildDependencyFolders,
  capturedProgram,
  hasBuildTask,
  hasOxlintTask,
  runBuildTask,
  runOxlintTask,
} from './ci-push-checks-oxlint-program.ts';
import { folderOfPath, } from './ci-push-checks-paths.ts';
import {
  isRootLintFilePath,
  OXLINT_ROOT_FOLDER,
  rootFolderLabelOf,
} from './ci-push-checks-oxlint-root-files.ts';
import {
  changedTypeScriptFiles,
  packagesOfTypeScriptFiles,
} from './ci-push-checks-oxlint-selection.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import { runProgram, } from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import { NOT_JUDGED_STATUS, } from './quick-checks-running.ts';
import { missingLinkOf, } from './quick-checks-worktree-links.ts';
import { runInBoundedPool, } from './run-in-a-bounded-pool.ts';

//region The files and folders the check reads

/**
 The package folder or root mark one changed TypeScript file belongs to.

 @param file - repository-relative path

 @returns the folder, or nothing when no linted folder owns the file
 */
function folderOfFile(file: string,): Absence<string> {
  /**
   The package folder that holds the file, when one does.
   */
  const found = folderOfPath(file,);
  if (found.present) return found;
  return isRootLintFilePath(file,) ? present(OXLINT_ROOT_FOLDER,) : NOTHING_FOUND;
}

/**
 Builds the Oxlint configuration once before the selected packages are linted.

 @param cwd - the checkout root
 */
async function buildOxlintConfig({ cwd, }: { readonly cwd: string; },): Promise<void> {
  /**
   What building the shared Oxlint configuration ended with.
   */
  const outcome = await runProgram({
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: '//package/config/oxlint:build:js:node', },),
    cwd,
  },);
  if (outcome.status !== 0) {
    throw new Error(`building the Oxlint config ended with status ${String(outcome.status,)}`,);
  }
}

//endregion The files and folders the check reads

//region The command line entry

/**
 Run the Oxlint check over the changed TypeScript files in the checkout this process works in.

 @example
 ```ts
 await main();
 ```
 */
async function main(): Promise<void> {
  /**
   The base commit the quick-checks command gave the check.
   */
  const { SINCE: base, } = process.env;
  if ((base === undefined) || (base === '')) {
    throw new Error('SINCE must name the base commit to compare with',);
  }
  /**
   The repository root the command runs in.
   */
  const root = process.cwd();
  /**
   The changed TypeScript files of the range.
   */
  const files = await changedTypeScriptFiles({
    since: base,
    cwd: root,
    run: capturedProgram,
  },);
  /**
   Each changed file's folder, with its files in the order Git listed them.
   */
  const filesByFolder = new Map<string, string[]>();
  for (const file of files) {
    /**
     The folder that owns the file.
     */
    const folder = folderOfFile(file,);
    if (!folder.present) continue;
    /**
     The files already listed for that folder.
     */
    const listed = filesByFolder.get(folder.value,) ?? [];
    listed.push(file,);
    filesByFolder.set(
      folder.value,
      listed,
    );
  }
  /**
   The folders of those files.
   */
  const folders = packagesOfTypeScriptFiles({ files, },);
  if (folders.length === 0) return;
  /**
   The link that keeps the linter from judging the changed files, when one is missing.
   */
  const missing = await missingLinkOf({
    root,
    folders,
  },);
  if (missing.present) {
    console.log(`Oxlint did not judge the changed TypeScript files because ${missing.value} is missing in this worktree, and GitHub's check still looks.`,);
    process.exitCode = NOT_JUDGED_STATUS;
    return;
  }
  /**
   Whether each folder declares an Oxlint task.
   */
  const declared = await Promise.all(folders.map(async function declaresTask(folder: string,): Promise<{
    readonly folder: string;
    readonly declared: boolean;
  }> {
    return {
      folder,
      declared: await hasOxlintTask({
        folder,
        cwd: root,
      },),
    };
  },),);
  /**
   The folders that declare an Oxlint task.
   */
  const lintedFolders = declared
    .filter(function hasTask(entry,): boolean {
      return entry.declared;
    },)
    .map(function folderOfEntry(entry,): string {
      return entry.folder;
    },);
  if (lintedFolders.length === 0) {
    console.log('No changed TypeScript package has an Oxlint task',);
    return;
  }
  await buildOxlintConfig({ cwd: root, },);
  /**
   How many packages are linted at once.
   */
  const atOnce = availableParallelism();
  /**
   What was built for the lint, by the same decision the GitHub check uses.
   */
  const builds = await buildForTheLint({
    packages: lintedFolders,
    cwd: root,
    atOnce,
    hasBuild: hasBuildTask,
    dependencyFoldersOf: buildDependencyFolders,
    buildTogether: async function buildAllOfThem({
      folders: buildFolders,
      cwd,
    },) {
      return await buildInOneCall({
        folders: buildFolders,
        cwd,
        atOnce,
      },);
    },
    runBuild: runBuildTask,
  },);
  /**
   Each failed package and the lines that say why.
   */
  const failures: {
    readonly folder: string;
    readonly text: string;
  }[] = [];
  await runInBoundedPool({
    items: lintedFolders,
    atOnce,
    run: async function lintOne(folder: string,): Promise<void> {
      /**
       The first build this package needs and does not have.
       */
      const missingBuild = missingBuildOf({
        folder,
        builds,
      },);
      if (missingBuild.present) {
        /**
         The folder whose build is missing and what its build left.
         */
        const {
          folder: buildFolder,
          answer,
        } = missingBuild.value;
        failures.push({
          folder,
          text: answer.unavailable !== undefined
            ? `::error::${folder} was not looked at: its build cannot run on this runner (${answer.unavailable})`
            : buildFolder === folder
              ? `::error::${folder} failed its build before Oxlint with exit status ${String(answer.status,)}`
              : `::error::${folder} failed before Oxlint: its imported dependency ${buildFolder} failed its build with exit status ${String(answer.status,)}`,
        },);
        return;
      }
      /**
       The package folder the linter runs in.
       */
      const packageFolder = folder === OXLINT_ROOT_FOLDER ? root : join(
        root,
        folder,
      );
      /**
       The changed files of the package, relative to its folder.
       */
      const paths = (filesByFolder.get(folder,) ?? [])
        .map(function relativeToPackage(file: string,): string {
          return relative(
            packageFolder,
            join(
              root,
              file,
            ),
          );
        },);
      /**
       What the linter wrote to standard error.
       */
      const errors: string[] = [];
      /**
       What running this package's Oxlint task left.
       */
      const answer = await runOxlintTask({
        folder,
        cwd: root,
        paths,
        passOnErrors: function collect(text: string,): void {
          errors.push(text,);
        },
      },);
      if (isCleanOxlintRun({ answer, },)) return;
      failures.push({
        folder,
        text: [
          `::error::${rootFolderLabelOf(folder,)} failed Oxlint (exit status ${String(answer.status,)})`,
          answer.stdout
            .trimEnd(),
          ...errors.map(function letterOf(text: string,): string {
            return text.trimEnd();
          },),
        ]
          .filter(function hasText(line: string,): boolean {
            return line !== '';
          },)
          .join('\n',),
      },);
    },
  },);
  for (const failure of failures.toSorted(function byFolder(
    left,
    right,
  ): number {
    return left.folder
      .localeCompare(right.folder,);
  },)) {
    console.error(failure.text,);
  }
  if (failures.length > 0) process.exitCode = 1;
}

//endregion The command line entry

if (import.meta.main) {
  try {
    await main();
  }
  catch (error) {
    console.error(`quick check oxlint: ${String(error,)}`,);
    process.exitCode = 1;
  }
}
