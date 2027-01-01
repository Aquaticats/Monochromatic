/**
 The package and tool links a worktree needs before the quick Oxlint check can judge its changed TypeScript files.

 @module
 */

import { join, } from 'node:path';

import { pathExists, } from './chromapm-lock-fetch.ts';
import { OXLINT_ROOT_FOLDER, } from './ci-push-checks-oxlint-root-files.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import { readTextIfPresent, } from './github-actions-step-support.ts';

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

 @example
 ```ts
 await missingLinkOf({ root: process.cwd(), folders: ['package/array-at/core'], });
 ```
 */
export async function missingLinkOf({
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

//endregion The links a fresh worktree has before its check can judge
