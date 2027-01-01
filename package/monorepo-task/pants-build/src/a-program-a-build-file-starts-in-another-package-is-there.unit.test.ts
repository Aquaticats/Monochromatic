/**
 Keeps a task from naming a program that another package does not have.

 Many tasks start a program of another package by its package folder and its name (`runWorkspaceNode('package/a/b',
 'name', …)`). When such a program goes, nothing notices until the task runs: on 2027-01-01 the lint tasks of 256 packages
 stopped calling one and it was deleted, while a package that still called it stayed behind.

 Packages that are paused or deprecated are left out, because Pants does not see them. One that becomes active again is
 judged from then on.

 @module
 */

import { execFileSync, } from 'node:child_process';
import { readFile, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  foldersHiddenFromPants,
  isHiddenFromPants,
} from './lists-that-hold-what-a-step-writes-fixture.ts';

//region Reading what a BUILD file starts

/**
 The repository root, which a test does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 How a task's command begins to name a program of another package.
 */
const STARTS_A_PROGRAM = 'runWorkspaceNode(\'';

/**
 The programs of other packages that the tasks of one BUILD file start.

 @param text - the BUILD file's text

 @returns the source file of each, from the repository root
 */
function programsStartedBy(text: string,): readonly string[] {
  return text.split(STARTS_A_PROGRAM,)
    .slice(1,)
    .map(function sourceOf(rest,): string {
      const [folder = '', , name = '',] = rest.split('\'',);
      return `${folder}/src/${name}.ts`;
    },);
}

//endregion Reading what a BUILD file starts

await describe({
  name: 'a program a BUILD file starts in another package',
  children: [
    it({
      name: 'is read with its package folder and its name',
      fn: async () => {
        /**
         A command as a BUILD file holds it: its own function first, then two programs it starts.
         */
        const command = [
          'const runWorkspaceNode = (packagePath, entryName) => {}',
          'runWorkspaceNode(\'package/a/b\', \'one\', [])',
          'runWorkspaceNode(\'package/c/d\', \'two\', [\'--fix\'])',
        ].join(String.raw`\n`,);
        expect(programsStartedBy(command,),).toStrictEqual(['package/a/b/src/one.ts', 'package/c/d/src/two.ts',],);
      },
    },),
    it({
      name: 'is there',
      fn: async () => {
        /**
         Every file the repository tracks.
         */
        const tracked = new Set(execFileSync(
          'git',
          ['ls-files',],
          {
            cwd: REPOSITORY_ROOT,
            encoding: 'utf8',
            maxBuffer: Number.MAX_SAFE_INTEGER,
          },
        ).split('\n',),);
        /**
         The folders Pants does not see.
         */
        const hidden = await foldersHiddenFromPants(REPOSITORY_ROOT,);
        /**
         The BUILD files Pants reads in this checkout. A job of the push checks leaves `package/game/` out of it.
         */
        const files = [...tracked,].filter(function isReadByPants(path,): boolean {
          return ((path === 'BUILD') || path.endsWith('/BUILD',))
            && (!path.startsWith('package/game/',))
            && (!isHiddenFromPants({
              path,
              hidden,
            },));
        },);
        /**
         Each program that is missing, with the file that starts it.
         */
        const missing = (await Promise.all(files.map(async function missingOf(path,): Promise<readonly string[]> {
          const text = await readFile(
            new URL(path, new URL('../../../../', import.meta.url,),),
            'utf8',
          );
          return programsStartedBy(text,)
            .filter(function isMissing(program,): boolean {
              return !tracked.has(program,);
            },)
            .map(function withItsFile(program,): string {
              return `${path} starts ${program}, which does not exist`;
            },);
        },),)).flat();
        expect(files.length,).toBeGreaterThan(0,);
        expect([...new Set(missing,),],).toStrictEqual([],);
      },
    },),
  ],
},);
