/**
 Controls for the check that an excuse of a crate a released Mac program reaches for the Mac still holds.

 Most cases hand in the manifests, the release registry and the excuse list, so they need no Cargo and no checkout.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { execFileSync, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  EXCUSE_LIST,
  RELEASE_REGISTRY_PATH,
  excuseKeepsMacReach,
  releasedMacClosureOfManifests,
  releasedMacRefusalsOf,
  releasedProgramFoldersOf,
  type ManifestText,
} from '../dist/final/node/package-test-kinds-testing.mjs';

//region Fixtures

/**
 The released Mac program's folder.
 */
const PROGRAM = 'package/prog/cli';

/**
 The crate the program depends on.
 */
const LIBRARY = 'package/lib/a';

/**
 The crate the library depends on.
 */
const DEEP = 'package/lib/b';

/**
 The folder of a crate only Linux releases name.
 */
const LINUX = 'package/linux/cli';

/**
 A release registry with one program released for the Mac and one only for Linux.
 */
const REGISTRY = JSON.stringify({
  'mac-program': {
    crateDir: PROGRAM,
    githubRelease: { builds: { 'aarch64-apple-darwin': 'mac-runner', }, },
  },
  'linux-program': {
    crateDir: LINUX,
    githubRelease: { builds: { 'x86_64-unknown-linux-gnu': 'linux-runner', }, },
  },
},);

/**
 One manifest's text, with the dependency lines under one table.

 @param table - the Cargo table header

 @param lines - its dependency lines

 @returns the manifest text

 @example
 ```ts
 manifestOf('[dependencies]', ['a = { path = "../a" }']);
 ```
 */
function manifestOf(table: string, lines: readonly string[],): string {
  return `${table}\n${lines.join('\n',)}\n`;
}

/**
 The excuse list's text with one macOS Clippy excuse per folder.

 @param whyByFolder - each folder's excuse words

 @returns the excuse list text

 @example
 ```ts
 excusesOf({ 'package/a/b': 'compiles C' });
 ```
 */
function excusesOf(whyByFolder: Readonly<Record<string, string>>,): string {
  return JSON.stringify(Object.fromEntries(
    Object.entries(whyByFolder,)
      .map(function entryOf([folder, why,],) {
        return [folder, { 'rust-macos-clippy': why, },];
      },),
  ),);
}

/**
 The path from one fixture folder to another.

 @param from - the depending folder

 @param to - the dependency folder

 @returns the relative path Cargo writes

 @example
 ```ts
 relativePathOf('package/prog/cli', 'package/lib/a');
 ```
 */
function relativePathOf(from: string, to: string,): string {
  return posix.relative(from, to,);
}

/**
 A manifest whose one dependency is a path to another fixture crate.

 @param from - the depending folder

 @param to - the dependency folder

 @param table - the Cargo table header

 @param extra - extra fields of the dependency entry, after its path

 @returns the manifest text

 @example
 ```ts
 manifestTo(PROGRAM, LIBRARY, '[dependencies]', '');
 ```
 */
function manifestTo(from: string, to: string, table: string, extra = '',): string {
  return manifestOf(
    table,
    [`dep = { path = "${relativePathOf(from, to,)}"${extra} }`,],
  );
}

/**
 The three manifests a chain from the program through the library to the deep crate needs.

 @param program - the released program's manifest text

 @param library - the library's manifest text

 @returns the fixture manifests

 @example
 ```ts
 chainOf(manifestTo(PROGRAM, LIBRARY, '[dependencies]'), manifestTo(LIBRARY, DEEP, '[dependencies]'));
 ```
 */
function chainOf(program: string, library: string,): readonly ManifestText[] {
  return [
    { path: `${PROGRAM}/Cargo.toml`, text: program, },
    { path: `${LIBRARY}/Cargo.toml`, text: library, },
    { path: `${DEEP}/Cargo.toml`, text: '[package]\nname = "deep"\n', },
  ];
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: releasedProgramFoldersOf.name,
      children: [
        it({
          name: 'names only the programs the registry releases for the Mac',
          fn: async () => {
            expect(releasedProgramFoldersOf({ text: REGISTRY, },),).toStrictEqual([PROGRAM,],);
          },
        },),
      ],
    },),
    describe({
      name: releasedMacClosureOfManifests.name,
      children: [
        it({
          name: 'follows runtime and build dependencies active for the Mac',
          fn: async () => {
            const manifests = chainOf(
              manifestTo(PROGRAM, LIBRARY, '[dependencies]',),
              manifestTo(LIBRARY, DEEP, '[target.\'cfg(unix)\'.build-dependencies]',),
            );
            const reach = releasedMacClosureOfManifests({ registryText: REGISTRY, manifests, },);
            expect(reach.get(DEEP,),).toStrictEqual({
              program: PROGRAM,
              way: [PROGRAM, LIBRARY, DEEP,],
            },);
            expect(reach.get(PROGRAM,),).toStrictEqual({
              program: PROGRAM,
              way: [PROGRAM,],
            },);
          },
        },),
        it({
          name: 'leaves out a dependency only tests use',
          fn: async () => {
            const manifests = chainOf(
              manifestTo(PROGRAM, LIBRARY, '[dev-dependencies]',),
              manifestTo(LIBRARY, DEEP, '[dependencies]',),
            );
            const reach = releasedMacClosureOfManifests({ registryText: REGISTRY, manifests, },);
            expect(reach.has(LIBRARY,),).toBe(false,);
            expect(reach.has(DEEP,),).toBe(false,);
          },
        },),
        it({
          name: 'leaves out an optional dependency',
          fn: async () => {
            const manifests = chainOf(
              manifestTo(PROGRAM, LIBRARY, '[dependencies]', ', optional = true',),
              manifestTo(LIBRARY, DEEP, '[dependencies]',),
            );
            const reach = releasedMacClosureOfManifests({ registryText: REGISTRY, manifests, },);
            expect(reach.has(LIBRARY,),).toBe(false,);
          },
        },),
        it({
          name: 'leaves out a dependency only Linux uses',
          fn: async () => {
            const manifests = chainOf(
              manifestTo(PROGRAM, LIBRARY, '[target.\'cfg(target_os = "linux")\'.dependencies]',),
              manifestTo(LIBRARY, DEEP, '[dependencies]',),
            );
            const reach = releasedMacClosureOfManifests({ registryText: REGISTRY, manifests, },);
            expect(reach.has(LIBRARY,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: releasedMacRefusalsOf.name,
      children: [
        it({
          name: 'keeps an excuse that a C library cannot be built here, also on the released program itself',
          fn: async () => {
            const why = 'aws-lc-sys compiles C with Apple\'s compiler, so Clippy for macOS takes a macOS runner';
            expect(excuseKeepsMacReach({ why, },),).toBe(true,);
            expect(releasedMacRefusalsOf({
              registryText: REGISTRY,
              excuseListText: excusesOf({
                [PROGRAM]: why,
                [LIBRARY]: why,
              },),
              manifests: chainOf(
                manifestTo(PROGRAM, LIBRARY, '[dependencies]',),
                manifestTo(LIBRARY, DEEP, '[dependencies]',),
              ),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses any other excuse, naming the program, the way and both ways out',
          fn: async () => {
            const why = 'no program for macOS uses it';
            expect(excuseKeepsMacReach({ why, },),).toBe(false,);
            const refusals = releasedMacRefusalsOf({
              registryText: REGISTRY,
              excuseListText: excusesOf({ [LIBRARY]: why, },),
              manifests: chainOf(
                manifestTo(PROGRAM, LIBRARY, '[dependencies]',),
                manifestTo(LIBRARY, DEEP, '[dependencies]',),
              ),
            },);
            expect(refusals,).toHaveLength(1,);
            expect(refusals[0],).toContain(LIBRARY,);
            expect(refusals[0],).toContain(PROGRAM,);
            expect(refusals[0],).toContain(`${PROGRAM} -> ${LIBRARY}`,);
            expect(refusals[0],).toContain('[target.\'cfg(target_os = "linux")\'.dependencies]',);
            expect(refusals[0],).toContain('make the crate compile for the Mac',);
          },
        },),
      ],
    },),
    describe({
      name: 'this checkout',
      children: [
        it({
          name: 'holds no excuse a released Mac program reaches for the Mac that is not a C library',
          fn: async () => {
            const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);
            // The push checks leave `package/game/` out of their checkout, and no game is released for the Mac.
            const paths = execFileSync('git', ['ls-files', '--', 'package/**/Cargo.toml', ':(exclude)package/game/'], {
              cwd: repositoryRoot,
              encoding: 'utf8',
            },)
              .split('\n',)
              .filter(function hasText(path: string,): boolean {
                return path !== '';
              },)
              .toSorted();
            const [registryText, excuseListText,] = await Promise.all([
              readFile(join(repositoryRoot, RELEASE_REGISTRY_PATH,), 'utf8',),
              readFile(join(repositoryRoot, EXCUSE_LIST,), 'utf8',),
            ],);
            const manifests = await Promise.all(paths.map(async function manifestOfPath(path: string,): Promise<ManifestText> {
              return {
                path,
                text: await readFile(join(repositoryRoot, path,), 'utf8',),
              };
            },),);
            expect(releasedMacRefusalsOf({
              registryText,
              excuseListText,
              manifests,
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
