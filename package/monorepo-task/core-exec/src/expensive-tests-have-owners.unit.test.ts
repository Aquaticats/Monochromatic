/**
 Every active-tree `*.expensive.unit.test.ts` file has an owner that names it: a package task body or the package README's
 documented command. Without one, the default unit runner skips the file and nothing in the repository runs it (TRV).

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 One task table of a package's `mise.toml`: its name and the lines beneath it.
 */
type TaskSection = {
  /**
   Task name without the table prefix or quotes.
   */
  readonly name: string;
  /**
   Lines under the task header, up to the next table.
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
   Task names whose bodies name the file.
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
 Sentinel for no task table being open while parsing.
 */
const OUTSIDE_TASK_TABLE: unique symbol = Symbol('scanner is outside every task table',);

/**
 Splits a `mise.toml` into its top-level task tables.

 @param source - the `mise.toml` text

 @returns every task header and its body lines
 */
function taskSectionsOf(source: string,): TaskSection[] {
  const sections: TaskSection[] = [];
  let currentName: string | typeof OUTSIDE_TASK_TABLE = OUTSIDE_TASK_TABLE;
  let currentLines: string[] = [];
  const closeSection = (): void => {
    if (currentName !== OUTSIDE_TASK_TABLE)
      sections.push({ name: currentName, body: currentLines.join('\n',), },);
    currentName = OUTSIDE_TASK_TABLE;
    currentLines = [];
  };
  for (const line of source.split('\n',)) {
    if (line.startsWith('[',) && line.endsWith(']',) && (line.includes('"',) || line.startsWith('[tasks.',))) {
      closeSection();
      if (line.startsWith('[tasks.',)) {
        currentName = line.slice('[tasks.'.length, (-1),)
          .replaceAll('"', '');
      }
      continue;
    }
    if ((currentName !== OUTSIDE_TASK_TABLE) && (!line.trimStart().startsWith('#',)))
      currentLines.push(line,);
  }
  closeSection();
  return sections;
}

/**
 Reads the active-tree expensive test files and whether a package task or README names each one.
 */
const owners: readonly ExpensiveTestOwner[] = await Promise.all(
  (await Array.fromAsync(glob(
    'package/*/*/src/**/*.expensive.unit.test.ts',
    { cwd: repositoryRoot, },
  ),)).toSorted()
    .map(async (path,) => {
      const segments = path.split('/',);
      const packagePath = segments.slice(0, 3,)
        .join('/',);
      const relativeInPackage = segments.slice(3,)
        .join('/',);
      const [miseText, readmeText] = await Promise.all([
        readFile(join(repositoryRoot, packagePath, 'mise.toml',), 'utf8',),
        readFile(join(repositoryRoot, packagePath, 'README.md',), 'utf8',),
      ],);
      const taskNames = taskSectionsOf(miseText,)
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
            message: `${owner.path} is skipped by the default runner and no package task (${owner.taskNames.join(', ',) || 'none'}) or README command names it`,
          },).toHaveProperty('condition', true,);
        },
      },);
    },),
  ],
},);
