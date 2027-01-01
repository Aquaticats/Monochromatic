/**
 Keeps Pants from starting its builds again because one of them made a folder.

 Pants ends every build it is running when something it watches changes, and starts them all again. When a folder is made
 it asks its ignore rules about that name as if it were a file, so a rule that ends in `/`, which speaks of folders only,
 misses it, and the folder it was made in counts as changed
 (`doc/troubleshooting/pants-starts-its-builds-again-when-an-ignored-folder-is-made.md`).

 @module
 */

import {
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
  matchesGlob,
} from 'node:path';

import { buildBesideAndMoveIn, } from '@monochromatic-dev/config-rolldown/build-beside-and-move-in.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region The rules

/**
 How the setting's line begins.
 */
const LEAD = 'pants_ignore = ';

/**
 The rules that may end in `/`, because no build makes the folders they are about.
 */
const ABOUT_FOLDERS_NO_BUILD_MAKES: ReadonlySet<string> = new Set([
  // Hidden files such as `.gitignore` are inputs of many tasks, so the rule has to speak of folders only.
  '.*/',
  '.pants.d/',
  '**/uses/',
  'package-deprecated/',
  'package-paused/',
],);

/**
 The rules of the repository.

 @returns them as `pants.toml` writes them
 */
async function rulesOfThisRepository(): Promise<readonly string[]> {
  /**
   The settings' text.
   */
  const text = await readFile(
    new URL('../../../../pants.toml', import.meta.url,),
    'utf8',
  );
  /**
   The setting's value, which is a list of strings on one line.
   */
  const value = text.split('\n',)
    .find(function setsIt(line,): boolean {
      return line.startsWith(LEAD,);
    },)
    ?.slice(LEAD.length,);
  return JSON.parse(value ?? '[]',) as readonly string[];
}

/**
 Whether Pants leaves a name out also when it takes it for a file, as it does when the folder is made.

 @param name - the folder's own name

 @param rules - the ignore rules

 @returns whether a rule covers it then
 */
function isIgnoredWhenMade({
  name,
  rules,
}: {
  readonly name: string;
  readonly rules: readonly string[];
},): boolean {
  return rules.some(function covers(rule,): boolean {
    return (!rule.includes('/',)) && matchesGlob(
      name,
      rule,
    );
  },);
}

/**
 The name of the folder a build of several steps collects in, read from a build.

 @returns the folder's own name
 */
async function nameOfABuildsOwnFolder(): Promise<string> {
  await using directory = await mkdtempDisposable(join(
    scratchRoot(),
    'folder-of-a-build-',
  ),);
  /**
   The names the build was given, one.
   */
  const names: string[] = [];
  await buildBesideAndMoveIn({
    finalFolder: join(
      directory.path,
      'dist',
    ),
    build: async function writeOneFile(folder,): Promise<void> {
      names.push(basename(folder,),);
      await writeFile(
        join(
          folder,
          'index.html',
        ),
        'built',
      );
    },
  },);
  return names.join('',);
}

//endregion The rules

/**
 The rules the cases are about.
 */
const rules = await rulesOfThisRepository();

await describe({
  name: 'a folder a build makes while Pants runs',
  children: [
    ...[
      'dist',
      'node_modules',
      'target',
      await nameOfABuildsOwnFolder(),
    ].map(function caseOf(name,) {
      return it({
        name: `is ignored already when it is made: ${name.split('-',)[0] ?? ''}`,
        fn: async () => {
          expect(isIgnoredWhenMade({
            name,
            rules,
          },),).toBe(true,);
        },
      },);
    },),
    it({
      name: 'is not ignored then by a rule that ends in a slash, so the cases beside this one can fail',
      fn: async () => {
        expect(isIgnoredWhenMade({
          name: 'dist',
          rules: [
            'dist/',
            '.*/',
          ],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'has no rule that ends in a slash, unless no build makes the folder',
      fn: async () => {
        expect(rules.filter(function missesTheMaking(rule,): boolean {
          return rule.endsWith('/',)
            && (!rule.startsWith('!',))
            && (!ABOUT_FOLDERS_NO_BUILD_MAKES.has(rule,));
        },),).toStrictEqual([],);
      },
    },),
  ],
},);
