/**
 Guards the `./ts/*` export-map target spelling across the workspace.

 The repository standard maps `./ts/*` to `./src/*` and lets a consumer name
 the source file with its `.ts` extension, as `doc/decision/workspace-ts-source-imports.md`
 records and most package manifests already do. A manifest that appends `.ts`
 in the target makes the standard `.../ts/file.ts` spelling resolve to
 `file.ts.ts`, while the extensionless spelling resolves only there.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import { relative, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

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
 Reads the `./ts/*` export target of one manifest.

 @param manifestText - text of a package.json manifest

 @returns the target string, or undefined when the manifest declares no `./ts/*` export

 @example
 ```ts
 tsWildcardTarget('{"exports":{"./ts/*":"./src/*"}}'); // './src/*'
 ```
 */
function tsWildcardTarget(manifestText: string,): string | undefined {
  /**
   Decoded JSON of the manifest.
   */
  const manifest: unknown = JSON.parse(manifestText,);
  if (!isRecord(manifest,))
    return undefined;
  /**
   Export map field of the manifest.
   */
  const exportField = manifest['exports'];
  if (!isRecord(exportField,))
    return undefined;
  /**
   Target the wildcard key maps to.
   */
  const target = exportField[sourceWildcardKey];
  return (typeof target) === 'string' ? target : undefined;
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
   Differing manifest entries gathered so far.
   */
  const violations: string[] = [];
  for await (const manifestPath of glob('package/**/package.json', {
    cwd: repositoryRoot,
    exclude: function isNodeModulesName(name,) {
      return name.includes('node_modules',);
    },
  },)) {
    /**
     Text of the manifest being checked.
     */
    const manifestText = await readFile(`${repositoryRoot}/${manifestPath}`, 'utf8',);
    /**
     Target the manifest names for `./ts/*`.
     */
    const target = tsWildcardTarget(manifestText,);
    if ((target !== undefined) && (target !== standardSourceWildcardTarget)) {
      violations.push(`${relative(repositoryRoot, `${repositoryRoot}/${manifestPath}`,)}: ${target}`,);
    }
  }
  return violations.toSorted();
}

await describe({
  name: '',
  children: [
    it({
      name: 'maps every ./ts/* export target to ./src/*',
      fn: async () => {
        expect(await nonstandardWildcardTargets(),).toEqual([],);
      },
    },),
  ],
},);
