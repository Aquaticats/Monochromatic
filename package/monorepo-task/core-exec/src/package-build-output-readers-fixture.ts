/**
 Finds the unit test files of one package whose import graph reaches the package's own build output.

 A reader is a file that imports a relative path inside the package's `dist/` or a manifest shipping folder, imports
 the package's own name whose exports map answers a built file, or holds a string path resolving into that output (a
 test that spawns the built bin). Relative local imports are followed so a helper module that reads the build makes its
 caller a reader too.

 @module
 */

import { existsSync, statSync, } from 'node:fs';
import { glob, readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  exportTargetFor,
  isSourceTarget,
  type ManifestFacts,
} from './package-manifest-shipping-targets-fixture.ts';
import { tokenise, } from './unit-test-module-specifiers-fixture.ts';

//region Constants

/**
 Repository root, because a test file runs with its package folder as the working directory.
 */
export const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Folders a unit test scan never descends into: dependencies and build products.
 */
const SKIPPED_FOLDERS = ['**/node_modules/**', '**/dist/**', '**/bundle/**',] as const;

/**
 Build output root that always counts as a package's own artifact.
 */
const ARTIFACT_PREFIX = 'dist';

/**
 Subpath that serves a package's TypeScript source, which is not its built copy.
 */
const SOURCE_SUBPATH = '/ts';

//endregion

//region Resolving paths

/**
 Resolves a relative specifier against the file that holds it.

 @param options - the importing file and the relative specifier

 @returns the repository-relative path the specifier names

 @example
 ```ts
 resolveRelative({ file: 'package/a/b/src/x.ts', specifier: '../dist/y.mjs' });
 ```
 */
function resolveRelative({
  file,
  specifier,
}: {
  readonly file: string;
  readonly specifier: string;
},): string {
  const segments = file.split('/',).slice(0, -1,);
  for (const part of specifier.split('/',)) {
    if ((part === '') || (part === '.')) continue;
    if (part === '..') segments.pop();
    else segments.push(part,);
  }
  return segments.join('/',);
}

/**
 Whether a path sits inside a folder.

 @param options - the path and the folder that holds it

 @returns true when path equals folder or is below it

 @example
 ```ts
 isUnder({ path: 'a/b/c', folder: 'a/b' }); // true
 ```
 */
function isUnder({ path, folder, }: { readonly path: string; readonly folder: string; },): boolean {
  return (path === folder) || path.startsWith(`${folder}/`,);
}

/**
 Whether a repository-relative path is a package's own build output.

 @param options - the package folder, the resolved path and the manifest facts

 @returns true when target is under the package's `dist` or a shipping folder

 @example
 ```ts
 isArtifactPath({ packagePath: 'package/a/b', target: 'package/a/b/dist/x.mjs', facts });
 ```
 */
function isArtifactPath({
  packagePath,
  target,
  facts,
}: {
  readonly packagePath: string;
  readonly target: string;
  readonly facts: ManifestFacts;
},): boolean {
  if (!target.startsWith(`${packagePath}/`,)) return false;
  const rest = target.slice(packagePath.length + 1,);
  if ((rest === ARTIFACT_PREFIX) || rest.startsWith(`${ARTIFACT_PREFIX}/`,)) return true;
  return facts.artifactDirs.some(function isInArtifactDir(dir,) {
    return isUnder({ path: rest, folder: dir, },);
  },);
}

/**
 The existing local TypeScript module a relative import names, when there is one.

 @param repositoryRelativePath - path derived from the specifier

 @returns the resolved repository-relative file, or undefined

 @example
 ```ts
 localFileOf('package/a/b/src/helper');
 ```
 */
function localFileOf(repositoryRelativePath: string,): string | undefined {
  const candidates = [
    repositoryRelativePath,
    `${repositoryRelativePath}.ts`,
    `${repositoryRelativePath}.mjs`,
    `${repositoryRelativePath}/index.ts`,
    `${repositoryRelativePath}/index.mjs`,
  ];
  for (const candidate of candidates) {
    const absolute = join(REPOSITORY_ROOT, candidate,);
    if (existsSync(absolute,) && statSync(absolute,).isFile()) return candidate;
  }
  return undefined;
}

//endregion

//region Finding readers

/**
 Every unit test file of one package, excluding dependencies and build products.

 @param packagePath - repository-relative package folder

 @returns package-relative unit test file paths

 @example
 ```ts
 const files = await unitTestFiles('package/logger/core');
 ```
 */
export async function unitTestFiles(packagePath: string,): Promise<readonly string[]> {
  return Array.fromAsync(glob('**/*.unit.test.ts', {
    cwd: join(REPOSITORY_ROOT, packagePath,),
    exclude: [...SKIPPED_FOLDERS,],
  },),);
}

/**
 The unit test files of one package whose import graph reaches the package's own build output.

 @param options - the package folder and its manifest facts

 @returns repository-relative reader files, sorted

 @example
 ```ts
 const readers = await readerFilesOf({ packagePath: 'package/config/pnpr', facts });
 ```
 */
export async function readerFilesOf({
  packagePath,
  facts,
}: {
  readonly packagePath: string;
  readonly facts: ManifestFacts;
},): Promise<readonly string[]> {
  const pending = [...await unitTestFiles(packagePath,),];
  const seen = new Set(pending,);
  const readers = new Set<string>();
  while (pending.length > 0) {
    const relativeFile = pending.pop() ?? '';
    const file = `${packagePath}/${relativeFile}`;
    const text = await readFile(join(REPOSITORY_ROOT, file,), 'utf8',);
    const parsed = tokenise(text,);
    let readsBuild = false;
    for (const value of parsed.strings) {
      if ((value === '') || value.includes('\n',)) continue;
      if (value.startsWith('./',) || value.startsWith('../',)) {
        const resolved = resolveRelative({ file, specifier: value, },);
        if (isArtifactPath({ packagePath, target: resolved, facts, },)) readsBuild = true;
      } else if (value.startsWith(`${packagePath}/`,)) {
        if (isArtifactPath({ packagePath, target: value, facts, },)) readsBuild = true;
      }
    }
    for (const specifier of parsed.specifiers) {
      if (specifier.startsWith('./',) || specifier.startsWith('../',)) {
        const resolved = resolveRelative({ file, specifier, },);
        if (isArtifactPath({ packagePath, target: resolved, facts, },)) readsBuild = true;
        else {
          const local = localFileOf(resolved,);
          if ((local !== undefined) && local.endsWith('.ts',) && !seen.has(local,)) {
            seen.add(local,);
            pending.push(local.slice(packagePath.length + 1,),);
          }
        }
        continue;
      }
      if ((facts.name !== '') && ((specifier === facts.name) || specifier.startsWith(`${facts.name}/`,))) {
        const subpath = specifier === facts.name ? '.' : `.${specifier.slice(facts.name.length,)}`;
        if ((subpath === SOURCE_SUBPATH) || subpath.startsWith(`${SOURCE_SUBPATH}/`,)) {
          const rest = specifier.slice(facts.name.length + SOURCE_SUBPATH.length + 1,);
          const local = localFileOf(`${packagePath}/src/${rest === '' ? 'index' : rest}`,);
          if ((local !== undefined) && !seen.has(local,)) {
            seen.add(local,);
            pending.push(local.slice(packagePath.length + 1,),);
          }
        } else {
          const target = exportTargetFor({ exportsField: facts.exports, subpath, },)
            ?? (subpath === '.' ? facts.main : undefined);
          if (isSourceTarget(target,)) {
            if (target !== undefined) {
              const local = localFileOf(`${packagePath}/${target.startsWith('./',) ? target.slice(2,) : target}`,);
              if ((local !== undefined) && !seen.has(local,)) {
                seen.add(local,);
                pending.push(local.slice(packagePath.length + 1,),);
              }
            }
          } else {
            readsBuild = true;
          }
        }
      }
    }
    if (readsBuild) readers.add(file,);
  }
  return [...readers,].toSorted();
}

//endregion
