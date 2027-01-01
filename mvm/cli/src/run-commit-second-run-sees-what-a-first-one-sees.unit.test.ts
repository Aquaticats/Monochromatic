/**
 Controls for what a later `run-commit` finds in a kept checkout: the files of
 the pushed commit and the folders their own tool checks, and nothing else an
 earlier run left there.

 The cases run the guest script with this computer's own shell and Git, in a
 folder of the case's own.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  access,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  runCommitScriptOf,
  runCommitSetupScriptOf,
} from '../dist/final/node/index.mjs';
import { installGuestSyncStandIn, } from './fixture.guest-sync-stand-in.ts';
import { gitFixture, } from './fixture.pushed-commit.ts';
import { it, } from './fixture.test-limits.ts';

/**
 Logger of these cases.
 */
const l = tagged({ tag: 'secondRunCases', },);

/**
 What the pushed commit tells Git to ignore.
 */
const IGNORED = [
  'dist/',
  'node_modules/',
  'target/',
  '.pants.d/',
  '.gradle/',
  '.kotlin/',
  'build/',
  '*.local.txt',
  '',
].join('\n',);

/**
 Files an earlier run left that a test could take for the build of this commit.
 */
const GOES: readonly string[] = [
  'dist/index.mjs',
  'package/a/dist/final/node/index.mjs',
  'package/a/build/made.js',
  'package/a/notes.local.txt',
  "package/b/dist/a name with 'quotes' and spaces.js",
  '-dist.local.txt',
];

/**
 Files that stay, each below a folder its own tool checks, with names inside that Git ignores on their own.
 */
const STAYS: readonly string[] = [
  'node_modules/.bin/tool',
  'node_modules/dependency/dist/index.js',
  'package/a/node_modules/other/dist/index.js',
  'package/a/target/debug/build/out',
  '.pants.d/dist/state',
  'package/android/.gradle/state',
  'package/android/.kotlin/state',
  'package/android/build/outputs/app',
];

/**
 Which of the named files stand below a folder.

 @param below - folder they are looked for in

 @param names - files looked for

 @returns the names that stand there
 */
async function standing({
  below,
  names,
}: {
  readonly below: string;
  readonly names: readonly string[];
},): Promise<readonly string[]> {
  /**
   Each name, or nothing for one that is gone.
   */
  const looked = await Promise.all(names.map(async function look(name,): Promise<readonly string[]> {
    try {
      await access(join(
        below,
        name,
      ),);
      return [name,];
    }
    catch (error: unknown) {
      l.debug(`${name} is gone: ${caughtValueText(error,)}`,);
      return [];
    }
  },),);
  return looked.flat();
}

await describe({
  name: 'what a later run-commit finds in a kept checkout',
  children: [
    runCommitSetupScriptOf,
    runCommitScriptOf,
  ].map(function caseOf(scriptOf,) {
    return it({
      name: `${scriptOf.name}: leaves the folders their tool checks whole and removes every other ignored file`,
      fn: async () => {
        const fixture = await gitFixture({ files: {
          '.gitignore': IGNORED,
          'package/a/index.ts': '',
          'package/android/build.gradle.kts': '',
          'package/b/index.ts': '',
        }, },);
        /**
         Folder that stands for the machine's checkout.
         */
        /**
         Stand-in `sync` under the fixture home.
         */
        const standIn = await installGuestSyncStandIn({ home: fixture.root, });
        /**
         Folder that stands for the machine's checkout.
         */
        const repository = join(
          fixture.root,
          'machine',
          'repository',
        );
        /**
         Script of one run, for the setup alone or for the whole of it.
         */
        const script = (scriptOf === runCommitSetupScriptOf)
          ? runCommitSetupScriptOf({
            gitConfigPath: join(
              fixture.root,
              'machine',
              'gitconfig',
            ),
            home: fixture.root,
            repositoryDir: repository,
            source: {
              commit: fixture.commit,
              remoteUrl: fixture.bare,
            },
          },)
          : runCommitScriptOf({
            home: fixture.root,
            repositoryDir: repository,
            source: {
              commit: fixture.commit,
              remoteUrl: fixture.bare,
            },
            words: ['true',],
          },);
        /**
         Runs the script once, as one run of the name does.
         */
        function runOnce(): void {
          const ran = spawnSync(
            'sh',
            ['-c', script,],
            {
              encoding: 'utf8',
              env: {
                ...fixtureGitEnvironment(),
                HOME: fixture.root,
                // A rented machine has the plain Git, and a wrapper first on this PATH writes lines of its own.
                PATH: `${standIn.directory}:/usr/bin:${process.env.PATH ?? ''}`,
              },
            },
          );
          expect(ran.stderr,).toBe('',);
          expect(ran.status,).toBe(0,);
        }
        runOnce();
        await Promise.all([
          ...GOES,
          ...STAYS,
        ].map(async function leave(name,): Promise<void> {
          const path = join(
            repository,
            name,
          );
          await mkdir(
            dirname(path,),
            { recursive: true, },
          );
          await writeFile(
            path,
            'left by an earlier run\n',
          );
        },),);
        expect(await standing({ below: repository, names: [...GOES, ...STAYS,], },),).toEqual([...GOES, ...STAYS,],);
        runOnce();
        expect(await standing({ below: repository, names: GOES, },),).toEqual([],);
        expect(await standing({ below: repository, names: STAYS, },),).toEqual(STAYS,);
      },
    },);
  },),
},);
