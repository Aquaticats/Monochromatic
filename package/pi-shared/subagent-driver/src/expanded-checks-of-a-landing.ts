/**
 Which checks a landing runs: each task the settings name, the build a package needs before its first check, and the root
 `check:files` task, in the order the scratch script built them.

 @module
 */

import {
  access,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Says whether a file is there.

 @param path - the path to look for

 @returns whether the path exists

 @example
 ```ts
 const there = await pathIsThere('/repo/package/x/mise.toml',);
 ```
 */
async function pathIsThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return false;
    }
    throw error;
  }
}

/**
 Reads a package's `mise.toml`, answering an empty object when it is not there.

 @param path - the file's path

 @returns an object holding its text when the file is there

 @example
 ```ts
 const manifest = await manifestOrEmpty('/repo/package/x/mise.toml',);
 ```
 */
async function manifestOrEmpty(path: string,): Promise<{ readonly text?: string }> {
  try {
    return { text: await readFile(
      path,
      { encoding: 'utf8', },
    ), };
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return {};
    }
    throw error;
  }
}

/**
 Says whether a manifest declares a build task.

 @param text - the manifest's text

 @returns whether a line declares `[tasks.build]` or `[tasks."build"]`

 @example
 ```ts
 const hasBuild = manifestDeclaresBuild('[tasks.build]\n',);
 ```
 */
function manifestDeclaresBuild(text: string,): boolean {
  return text.split('\n',)
    .some(function declares(line,) {
      /**
       The line without carriage return or surrounding space.
       */
      const trimmed = line.trim();
      return (trimmed === '[tasks.build]') || (trimmed === '[tasks."build"]');
    },);
}

/**
 Says whether a package check reads what its package built and needs that build first.

 @param packageName - the package check, all settings checks and the manifest's text
 
 @param checks - one of the fields the request names.

 @returns whether the settings already name a build or native task for this package

 @example
 ```ts
 const hasBuild = settingsNameBuildOrNative({ packageName: 'pkg', checks: ['pkg:test:unit',], });
 ```
 */
function settingsNameBuildOrNative({
  packageName,
  checks,
}: {
  readonly packageName: string;
  readonly checks: readonly string[];
},): boolean {
  return checks.some(function namesABuild(candidate,) {
    return candidate.startsWith(`${packageName}:build`,) || candidate.startsWith(`${packageName}:native`,);
  },);
}

/**
 Adds the build a package's first check needs, and the root `check:files` task, in the order the scratch script built them.

 A package check reads what its package built, and a merge does not rebuild it; so a package whose `mise.toml` declares a build
 gets that build before its first check unless the settings already name a build or native task for it.

 @param checks - the settings' check texts and the main checkout the packages lie in
 
 @param checkoutFolder - one of the fields the request names.

 @returns the checks to run, in order

 @example
 ```ts
 const checks = await expandedChecksOf({ checks: ['pkg:test:unit',], checkoutFolder: '/repo', },);
 ```
 */
export async function expandedChecksOf({
  checks,
  checkoutFolder,
}: {
  readonly checks: readonly string[];
  readonly checkoutFolder: string;
},): Promise<readonly string[]> {
  /**
   The tasks to run, built in check order.
   */
  const first: string[] = [];
  /**
   The package names whose first check was already seen.
   */
  const seen = new Set<string>();
  /* oxlint-disable eslint/no-await-in-loop -- the checks are read in the settings' order so a build is inserted before its
     package's first check, and reading one package's manifest waits only on that small file. See doc/lint/sequential-awaits.md. */
  for (const what of checks) {
    /**
     The package name a check starts with, before its first colon.
     */
    const packageName = what.split(':',)[0] ?? '';
    if ((packageName !== '') && (!seen.has(packageName,))
      && (!settingsNameBuildOrNative({
        packageName,
        checks,
      },))
      && (await pathIsThere(join(
        checkoutFolder,
        'package',
        packageName,
        'mise.toml',
      ),))) {
      /**
       The package's manifest, when it could be read.
       */
      const manifest = await manifestOrEmpty(join(
        checkoutFolder,
        'package',
        packageName,
        'mise.toml',
      ),);
      if ((manifest.text !== undefined) && manifestDeclaresBuild(manifest.text,)) {
        first.push(`${packageName}:build`,);
      }
    }
    seen.add(packageName,);
    first.push(what,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (!first.includes('//:check:files',)) {
    first.push('//:check:files',);
  }
  return first;
}
