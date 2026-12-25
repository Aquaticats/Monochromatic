/**
 Every active-tree `*.expensive.unit.test.ts` file has an owner that names it: a package Pants target or the package
 README's documented command. Without one, the default unit runner skips the file and nothing in the repository runs it
 (TRV).

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { listFilesWithGit, } from '@monochromatic-dev/test-harness-core/ts/list-files-with-git.ts';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 One Pants target block of a package's `BUILD`: its name and the block text.
 */
type TaskBlock = {
  /**
   Target name without its address prefix.
   */
  readonly name: string;
  /**
   The target block's lines.
   */
  readonly body: string;
};

/**
 One active-tree expensive test file and the places that name it.
 */
type ExpensiveTestOwner = {
  /**
   Repository-relative path of the test file.
   */
  readonly path: string;
  /**
   Target names whose blocks name the file.
   */
  readonly taskNames: readonly string[];
  /**
   Whether the package README documents a command naming the file.
   */
  readonly documentedInReadme: boolean;
};

/**
 The repository root, where the package task files and test files live.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Splits a `BUILD` file into its `adhoc_tool` target blocks.

 @param source - the `BUILD` text

 @returns every target name and block body in file order
 */
function taskSectionsOf(source: string,): TaskBlock[] {
  const sections: TaskBlock[] = [];
  const openMarker = 'adhoc_tool(';
  const closeMarker = '\n)';
  let from = 0;
  while (from < source.length) {
    const open = source.indexOf(openMarker, from,);
    if (open === (-1)) break;
    const close = source.indexOf(closeMarker, open + openMarker.length,);
    if (close === (-1)) break;
    const body = source.slice(open, close + closeMarker.length,);
    const nameLine = body.split('\n',)
      .map(function trimLine(line,) {
        return line.trim();
      },)
      .find(function isName(line,) {
        return line.startsWith('name="',);
      },);
    if (nameLine !== undefined) {
      sections.push({
        name: nameLine.slice('name="'.length, -2,),
        body,
      },);
    }
    from = close + closeMarker.length;
  }
  return sections;
}

/**
 Reads the active-tree expensive test files and whether a package target or README names each one.
 */
const owners: readonly ExpensiveTestOwner[] = await Promise.all(
  // Asked of Git: a walk would list every folder of every package's sources for a handful of files.
  (await listFilesWithGit({
    repositoryRoot,
    filesAskedFor: 'tracked',
    pathspecs: [':(glob)package/*/*/src/**/*.expensive.unit.test.ts',],
  },))
    .map(async (path,) => {
      const segments = path.split('/',);
      const packagePath = segments.slice(0, 3,)
        .join('/',);
      const relativeInPackage = segments.slice(3,)
        .join('/',);
      const [buildText, readmeText] = await Promise.all([
        readFile(join(repositoryRoot, packagePath, 'BUILD',), 'utf8',),
        readFile(join(repositoryRoot, packagePath, 'README.md',), 'utf8',),
      ],);
      const taskNames = taskSectionsOf(buildText,)
        .filter((section,) => section.body.includes(relativeInPackage,),)
        .map((section,) => section.name,);
      return {
        path,
        taskNames,
        documentedInReadme: readmeText.includes(relativeInPackage,),
      };
    },),
);

await describe({
  name: 'expensive unit test owners',
  children: [
    it({
      name: 'finds active-tree expensive unit test files, so this guard is not vacuous',
      fn: async () => {
        expect(owners.length,).toBeGreaterThan(0,);
      },
    },),
    ...owners.map(function mapOwner(owner,) {
      return it({
        name: `${owner.path} has a package task or README command naming it`,
        fn: async () => {
          expect({
            condition: (owner.taskNames.length > 0) || owner.documentedInReadme,
            message: `${owner.path} is skipped by the default runner and no package target (${owner.taskNames.join(', ',) || 'none'}) or README command names it`,
          },).toHaveProperty('condition', true,);
        },
      },);
    },),
  ],
},);
