/**
 Guards the `./ts/*` export-map target spelling across the workspace.

 The repository standard maps `./ts/*` to `./src/*` and lets a consumer name
 the source file with its `.ts` extension, as `doc/decision/workspace-ts-source-imports.md`
 records and most package manifests already do. A manifest that appends `.ts`
 in the target makes the standard `.../ts/file.ts` spelling resolve to
 `file.ts.ts`, while the extensionless spelling resolves only there.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { relative, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { listFilesWithGit, } from '@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts';

/**
 Repository root, four folders above this test file.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Export-map key naming a package's source files.
 */
const sourceWildcardKey = './ts/*';

/**
 The target every `./ts/*` export map shares.
 */
const standardSourceWildcardTarget = './src/*';

/**
 Whether a decoded JSON value is a record with named members.

 @param value - decoded JSON value

 @returns whether member lookup is safe on the value

 @example
 ```ts
 isRecord({ './ts/*': './src/*' }); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Manifests whose `./ts/*` target differs from the repository standard.

 @returns one `path: target` entry per differing manifest

 @example
 ```ts
 await nonstandardWildcardTargets();
 ```
 */
async function nonstandardWildcardTargets(): Promise<readonly string[]> {
  /**
   Manifests of the packages, asked of Git: a walk below `package/` lists every
   source folder and every build output there. A manifest counts once Git tracks it.
   */
  const manifestPaths = await listFilesWithGit({
    repositoryRoot,
    filesAskedFor: 'tracked',
    pathspecs: [':(glob)package/**/package.json',],
  },);
  /**
   Differing entry of each manifest, none for a manifest that has no other target.
   */
  const violations = await Promise.all(manifestPaths.map(async function violationOf(
    manifestPath: string,
  ): Promise<readonly string[]> {
    /**
     Text of the manifest being checked.
     */
    const manifestText = await readFile(`${repositoryRoot}/${manifestPath}`, 'utf8',);
    /**
     Decoded JSON of the manifest.
     */
    const manifest: unknown = JSON.parse(manifestText,);
    if (!isRecord(manifest,))
      return [];
    /**
     Export map field of the manifest.
     */
    const exportField = manifest.exports;
    if (!isRecord(exportField,))
      return [];
    /**
     Target the manifest names for `./ts/*`.
     */
    const target = exportField[sourceWildcardKey];
    if (((typeof target) !== 'string') || (target === standardSourceWildcardTarget))
      return [];
    return [`${relative(repositoryRoot, `${repositoryRoot}/${manifestPath}`,)}: ${target}`,];
  },),);
  return violations
    .flat()
    .toSorted();
}

await describe({
  name: '',
  children: [
    describe({
      name: 'ts export map',
      children: [
        it({
          name: 'maps every ./ts/* export target to ./src/*',
          fn: async () => {
            expect(await nonstandardWildcardTargets(),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
