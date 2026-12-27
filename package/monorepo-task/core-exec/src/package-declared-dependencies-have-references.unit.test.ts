/**
 Every dependency a package declares is named somewhere in that package's tracked files.

 A declaration no tracked file mentions is a leftover: pnpm installs and links it,
 adding install and supply-chain surface, while the dependency graph says the
 package needs something its code never uses. `@types/` packages are left out
 because they type a module under its own name, and a peer dependency is a host
 contract rather than an import, so neither it nor a development declaration
 mirroring the same peer counts as a leftover. DSH host plugins mirror the
 harness's peer set in development dependencies the same way.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  trackedPackageFileSets,
  type PackageManifest,
} from '../dist/final/node/testing.mjs';

//region Scan

/**
 Absolute path of the worktree root; this file sits four folders below it.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Dependency fields a package installs from its manifest.
 */
const installedDependencyFields = [
  'dependencies',
  'devDependencies',
  'optionalDependencies',
] as const;

/**
 Fields whose declarations may be host contracts rather than imports.
 */
const hostContractFields = [
  'peerDependencies',
] as const;

/**
 Folders whose host plugin manifests mirror their harness's peer set.
 */
const hostPluginDirectories = [
  'package/dsh-plugin/',
  'package/advisor/dsh-plugin',
] as const;

/**
 Result of one repository scan.
 */
type ReferencedDependencyScan = {
  /**
   Number of dependency names the scan checked, so a scan that read nothing is visible.
   */
  readonly checkedDependencyCount: number;
  /**
   One `directory section name` entry per declared dependency no tracked file names.
   */
  readonly unreferenced: readonly string[];
};

/**
 Every name one manifest declares in the given fields.

 @param manifest - manifest fields of one package

 @param fields - dependency fields to read

 @returns declared names

 @example
 ```ts
 namesInFields({ manifest, fields: ['peerDependencies'] });
 ```
 */
function namesInFields({
  manifest,
  fields,
}: {
  readonly manifest: PackageManifest;
  readonly fields: readonly ('dependencies' | 'devDependencies' | 'peerDependencies' | 'optionalDependencies')[];
},): ReadonlySet<string> {
  /** Declared names gathered so far. */
  const names = new Set<string>();
  for (const field of fields) {
    for (const name of Object.keys(manifest[field],))
      names.add(name,);
  }
  return names;
}

/**
 Find every declared dependency that appears in no tracked file of its owning package.

 @returns checked count and unreferenced declarations

 @example
 ```ts
 await unreferencedDependencies();
 ```
 */
async function unreferencedDependencies(): Promise<ReferencedDependencyScan> {
  /** Unreferenced declaration entries gathered so far. */
  const unreferenced: string[] = [];
  /** Number of dependency names the scan has checked, so a scan that read nothing is visible. */
  const checkedCounter = { count: 0, };
  for (const { directory, manifest, files, } of await trackedPackageFileSets({ repositoryRoot, },)) {
    if (directory.startsWith('package/test-fixture/',))
      continue;
    if (hostPluginDirectories.some(function isHostPlugin(prefix,) {
      return directory.startsWith(prefix,);
    },))
      continue;
    /** Peer dependency names this manifest declares as host contracts. */
    const peerNames = namesInFields({ manifest, fields: hostContractFields, },);
    /** Texts of every tracked file this manifest owns. */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each file of one package is read in parallel inside the outer package loop.
    const fileTexts = await Promise.all(files.map(async function textOf(file,): Promise<string> {
      return await readFile(
        `${repositoryRoot}/${file}`,
        'utf8',
      );
    },),);
    for (const field of installedDependencyFields) {
      for (const name of Object.keys(manifest[field],)) {
        if (name.startsWith('@types/',))
          continue;
        if (peerNames.has(name,))
          continue;
        checkedCounter.count += 1;
        if (fileTexts.some(function namesDependency(text,) {
          return text.includes(name,);
        },))
          continue;
        unreferenced.push(`${directory} ${field} ${name}`,);
      }
    }
  }
  return {
    checkedDependencyCount: checkedCounter.count,
    unreferenced,
  };
}

//endregion

//region Tests

await describe({
  name: '',
  children: [
    describe({
      name: 'workspace package manifests',
      children: [
        it({
          name: 'declare no dependency their tracked files never mention',
          fn: async () => {
            /** Result of scanning the repository's tracked manifests. */
            const scan = await unreferencedDependencies();
            expect(scan.checkedDependencyCount,)
              .toBeGreaterThan(0,);
            expect(scan.unreferenced,)
              .toEqual([],);
          },
        },),
      ],
    },),
  ],
},);

//endregion
