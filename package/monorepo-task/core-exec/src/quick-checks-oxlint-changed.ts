#!/usr/bin/env node

/**
 The quick check that runs GitHub's Oxlint package check over the packages and root files the changed TypeScript files
 belong to, when the worktree's package links are ready.

 Usage:

 ```sh
 SINCE=<base commit> node package/monorepo-task/core-exec/src/quick-checks-oxlint-changed.ts
 ```

 @module
 */

import { availableParallelism, } from 'node:os';
import { join, } from 'node:path';

import { pathExists, } from './chromapm-lock-fetch.ts';
import { buildInOneCall, } from './ci-push-checks-oxlint-builds.ts';
import { oxlintChangedPackages, } from './ci-push-checks-oxlint-packages.ts';
import { capturedProgram, } from './ci-push-checks-oxlint-program.ts';
import { OXLINT_ROOT_FOLDER, } from './ci-push-checks-oxlint-root-files.ts';
import {
  changedTypeScriptFiles,
  packagesOfTypeScriptFiles,
} from './ci-push-checks-oxlint-selection.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  readTextIfPresent,
  runProgram,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';
import { NOT_JUDGED_STATUS, } from './quick-checks-running.ts';

//region The links a fresh worktree has before its check can judge

/**
 The manifest fields whose dependencies must resolve in the worktree before Oxlint judges its TypeScript.
 */
const DEPENDENCY_FIELDS: readonly string[] = [
  'dependencies',
  'devDependencies',
];

/**
 The workspace files the Oxlint configuration build and the linter need from the worktree's own links.
 */
const REQUIRED_LINKS: readonly string[] = [
  'node_modules/.bin/oxlint',
  'node_modules/.bin/rolldown',
  'node_modules/.bin/tsrs',
  'node_modules/.bin/tsrs-lint',
];

/**
 The package folder whose `package.json` dependencies the Oxlint configuration build needs.
 */
const OXLINT_CONFIG_FOLDER = 'package/config/oxlint';

/**
 Whether one parsed value is a record-like object.

 @param value - the parsed value

 @returns whether it has named fields
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  if ((typeof value) !== 'object') return false;
  if (value === null) return false;
  return !Array.isArray(value,);
}

/**
 The dependency names one package manifest declares.

 @param manifest - the parsed package manifest

 @returns the declared dependency names
 */
function dependencyNamesOf(manifest: unknown,): readonly string[] {
  if (!isRecord(manifest,)) return [];
  /**
   The names found so far.
   */
  const names = new Set<string>();
  for (const field of DEPENDENCY_FIELDS) {
    /**
     The dependencies the field holds.
     */
    const dependencies = manifest[field];
    if (!isRecord(dependencies,)) continue;
    for (const name of Object.keys(dependencies,)) names.add(name,);
  }
  return [...names,];
}

/**
 The first link in this worktree the check needs that is missing, or nothing when every link is ready.

 @param root - the worktree root

 @param folders - the package folders and `OXLINT_ROOT_FOLDER` the changed files belong to

 @returns the missing repository-relative link, or nothing
 */
async function missingLinkOf({
  root,
  folders,
}: {
  readonly root: string;
  readonly folders: readonly string[];
},): Promise<Absence<string>> {
  /**
   Whether each required tool link stands.
   */
  const linkStates = await Promise.all(REQUIRED_LINKS.map(async function linkState(link: string,) {
    return {
      link,
      exists: await pathExists(join(
        root,
        link,
      ),),
    };
  },),);
  for (const state of linkStates) {
    if (!state.exists) return present(state.link,);
  }
  /**
   The folders whose declared dependencies must resolve.
   */
  /**
   The folders whose declared dependencies must resolve, each once.
   */
  const uniqueFolders = new Set([
    OXLINT_CONFIG_FOLDER,
    ...folders,
  ],);
  /**
   The first missing dependency link of each folder, or nothing for a folder whose links all stand.
   */
  const folderStates = await Promise.all(Array.from(
    uniqueFolders,
    async function missingInFolder(folder: string,): Promise<Absence<string>> {
      /**
       The folder's absolute path.
       */
      const folderPath = folder === OXLINT_ROOT_FOLDER ? root : join(
        root,
        folder,
      );
      /**
       The folder's manifest text, empty when it has none.
       */
      const manifestText = await readTextIfPresent(join(
        folderPath,
        'package.json',
      ),);
      if (manifestText === '') return NOTHING_FOUND;
      /**
       The dependency names the manifest declares.
       */
      const dependencyNames = dependencyNamesOf(JSON.parse(manifestText,),);
      /**
       Whether each declared dependency resolves in this worktree.
       */
      const dependencyStates = await Promise.all(dependencyNames.map(async function dependencyState(name: string,) {
        if ((folder !== OXLINT_ROOT_FOLDER) && await pathExists(join(
          folderPath,
          'node_modules',
          name,
        ),)) return NOTHING_FOUND;
        if (await pathExists(join(
          root,
          'node_modules',
          name,
        ),)) return NOTHING_FOUND;
        return present(folder === OXLINT_ROOT_FOLDER ? join(
          'node_modules',
          name,
        ) : join(
          folder,
          'node_modules',
          name,
        ),);
      },),);
      for (const state of dependencyStates) {
        if (state.present) return state;
      }
      return NOTHING_FOUND;
    },
  ),);
  for (const state of folderStates) {
    if (state.present) return state;
  }
  return NOTHING_FOUND;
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

//endregion The links a fresh worktree has before its check can judge

//region The command line entry

/**
 Run GitHub's Oxlint package check in the checkout this process works in.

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
   How many packages are linted at once.
   */
  const atOnce = availableParallelism();
  process.exitCode = await oxlintChangedPackages({
    since: base,
    cwd: root,
    atOnce,
    prepare: buildOxlintConfig,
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
  },);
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
