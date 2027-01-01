/**
 Keeps the source folders of a TypeScript package from using each other in a loop, as the lint of our crates does for theirs.

 Folders in a loop cannot be read, changed, tested or moved one without the other. `package/mvm/cli` grew one through nearly
 all its folders, where a change reached 72 other files on average, and nothing said so when the third folder began to use
 the first. The loops that stood on 2027-01-01 are listed with their size; each may only shrink.

 Files directly in `src` are left out, because an `index.ts` there uses every folder.

 @module
 */

import { execFileSync, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { importSpecifiersOf, } from '../dist/final/node/ci-push-checks-testing.mjs';

//region Folders and what they use

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 How many source folders of a package use each other in a loop, for the packages that have one.
 */
const KNOWN_LOOPS: Readonly<Record<string, number>> = {
  'package/done/app': 3,
  'package/mutation-test/cli': 2,
  'package/mvm/cli': 21,
  'package/ssg/aquati.cat': 9,
};

/**
 The source folders each source folder uses.
 */
type FolderUses = ReadonlyMap<string, ReadonlySet<string>>;

/**
 What the files of some packages import, by source folder.

 @param texts - text of each source file, by repository-relative path

 @returns used folders of each folder, without itself
 */
function folderUsesOf(texts: ReadonlyMap<string, string>,): FolderUses {
  const uses = new Map<string, Set<string>>();
  for (const [path, text,] of texts) {
    const folder = posix.dirname(path,);
    const used = uses.get(folder,) ?? new Set<string>();
    uses.set(folder, used,);
    for (const specifier of importSpecifiersOf({ text, },)) {
      const target = posix.join(folder, specifier,);
      if (specifier.startsWith('.',) && texts.has(target,) && (posix.dirname(target,) !== folder)) used.add(posix.dirname(target,),);
    }
  }
  return uses;
}

/**
 The folders that reach themselves through another folder.

 @param uses - used folders of each folder

 @returns each folder that stands in a loop
 */
function foldersInALoop(uses: FolderUses,): readonly string[] {
  return [...uses.keys(),].filter(function reachesItself(start,): boolean {
    const reached = new Set<string>();
    const waiting = [...(uses.get(start,) ?? []),];
    for (let next = waiting.pop(); next !== undefined; next = waiting.pop()) {
      if (next === start) return true;
      if (reached.has(next,)) continue;
      reached.add(next,);
      waiting.push(...(uses.get(next,) ?? []),);
    }
    return false;
  },);
}

/**
 The package a source file belongs to.

 @param path - repository-relative path below a package's `src`

 @returns package folder
 */
function packageOf(path: string,): string {
  return path.slice(0, path.indexOf('/src/',),);
}

//endregion Folders and what they use

await describe({
  name: 'the source folders of a package',
  children: [
    it({
      name: 'stand in a loop when one reaches itself through another, and not when they only share one',
      fn: async () => {
        const shared = ['package/a/b/src/shared/x.ts', 'export const x = 1;\n',] as const;
        const sharing = new Map([
          shared,
          ['package/a/b/src/one/a.ts', 'import { x, } from \'../shared/x.ts\';\n',],
          ['package/a/b/src/two/b.ts', 'import { x, } from \'../shared/x.ts\';\n',],
        ],);
        const looping = new Map([
          ['package/a/b/src/one/a.ts', 'import { b, } from \'../two/b.ts\';\n',],
          ['package/a/b/src/two/b.ts', 'import { c, } from \'../three/c.ts\';\n',],
          ['package/a/b/src/three/c.ts', 'import { a, } from \'../one/a.ts\';\n',],
        ],);
        const loopedWhenSharing = foldersInALoop(folderUsesOf(sharing,),);
        const loopedWhenLooping = foldersInALoop(folderUsesOf(looping,),);
        expect(loopedWhenSharing,).toStrictEqual([],);
        expect(loopedWhenLooping,).toHaveLength(looping.size,);
      },
    },),
    it({
      name: 'use each other in no new loop',
      fn: async () => {
        // A file directly in `src` has no folder between, so `*/` keeps it out.
        const paths = execFileSync('git', ['ls-files', '--', ':(glob)package/*/*/src/*/**/*.ts', ':(exclude)package/game/',], {
          cwd: REPOSITORY_ROOT,
          encoding: 'utf8',
          maxBuffer: Number.MAX_SAFE_INTEGER,
        },)
          .split('\n',)
          .filter(function isCode(path,): boolean {
            return (path !== '') && (!path.endsWith('.d.ts',)) && (!path.includes('.test.',));
          },);
        // A package with one source folder has no second one to use, so its files need no reading.
        const folders = new Set(paths.map(function folderOf(path,): string {
          return posix.dirname(path,);
        },),);
        const foldersOf = Map.groupBy(folders, packageOf,);
        const readTexts = await Promise.all(paths
          .filter(function hasSeveralFolders(path,): boolean {
            return (foldersOf.get(packageOf(path,),)?.length ?? 0) > 1;
          },)
          .map(async function withText(path,): Promise<readonly [string, string]> {
            return [path, await readFile(join(REPOSITORY_ROOT, path,), 'utf8',),];
          },),);
        const texts = new Map(readTexts,);
        const found = Object.fromEntries([...Map.groupBy(foldersInALoop(folderUsesOf(texts,),), packageOf,),]
          .map(function sizeOf([folder, looped,],): readonly [string, number] {
            return [folder, looped.length,];
          },),);
        expect(texts.size,).toBeGreaterThan(0,);
        expect(Object.entries(found,).filter(function isNewOrLarger([folder, size,],): boolean {
          return size > (KNOWN_LOOPS[folder] ?? 0);
        },),).toStrictEqual([],);
        expect(Object.keys(KNOWN_LOOPS,).filter(function isGone(folder,): boolean {
          return !(folder in found);
        },),).toStrictEqual([],);
      },
    },),
  ],
},);
