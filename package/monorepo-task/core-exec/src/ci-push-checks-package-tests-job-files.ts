/**
 The files the package tests job itself runs: the programs its steps and its checks start, and everything they import. A
 change to one selects every package; the rest of the package that holds most of them is tested like any package.

 They are read from the commit under test, so no list of files is kept: the programs the job's steps and its composite
 actions start, the programs the `BUILD` targets the job runs start, the program the link on the job's search path
 points to, and the import closure of all of those.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import {
  addressOf,
  targetsIn,
  targetsReachedFrom,
  type BuildTarget,
  type TargetAddress,
} from './ci-push-checks-build-targets.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import { judgingStepTextsOf, } from './ci-push-checks-job-steps.ts';
import { importSpecifiersOf, } from './ci-push-checks-oxlint-import-specifiers.ts';
import type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';
import {
  GUARD_FOLDER_NAME,
  PANTS_PROGRAM_NAME,
} from './pants-program-on-search-path.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

//region Finding the programs the job starts

/**
 The workflow file the job stands in.
 */
export const JOB_WORKFLOW_PATH = '.github/workflows/push-checks.yml';

/**
 The link continuous integration puts first on the search path under the name `pants`. No command names the program it
 points to, so it is read from the link itself.
 */
const PANTS_LINK_PATH = `package/monorepo-task/core-exec/src/${GUARD_FOLDER_NAME}/${PANTS_PROGRAM_NAME}`;

/**
 The root target the job runs before its packages, which installs and generates what they read.
 */
const PREPARE_TARGET = 'prepare.pnpm';

/**
 The lines of one job of a workflow, from the line that names it to the next job's.

 @param workflowText - the workflow file's text

 @param job - the job's id

 @returns the job's text

 @throws {@link SelectionError} when the workflow holds no such job, so a renamed job can never narrow the selection

 @example
 ```ts
 jobTextOf({ workflowText: 'jobs:\n  a:\n    needs: b\n', job: 'a' }); // '  a:\n    needs: b\n'
 ```
 */
export function jobTextOf({
  workflowText,
  job,
}: {
  readonly workflowText: string;
  readonly job: string;
},): string {
  /**
   The workflow's lines.
   */
  const lines = workflowText.split('\n',);
  /**
   Where the job is named.
   */
  const startAt = lines.indexOf(`  ${job}:`,);
  if (startAt === (-1)) throw new SelectionError(`${JOB_WORKFLOW_PATH} holds no job ${job}, so the plan cannot tell which files that job runs`,);
  /**
   Where the next job is named: the next line indented as far as this one's name that is not a comment.
   */
  const endAt = lines.findIndex(function namesNextJob(
    line: string,
    at: number,
  ): boolean {
    return (at > startAt) && line.startsWith('  ',)
      && (!line.startsWith('   ',))
      && (!line.startsWith('  #',));
  },);
  return lines.slice(
    startAt,
    endAt === (-1) ? lines.length : endAt,
  )
    .join('\n',);
}

/**
 The word at the start of a text, ending before a quote, a blank, a line break or a backslash.

 @param text - the text

 @returns the word

 @example
 ```ts
 firstWordOf("a/b.ts' more"); // 'a/b.ts'
 ```
 */
function firstWordOf(text: string,): string {
  /**
   Where each ending character first stands.
   */
  const ends = [
    '\'',
    '"',
    ' ',
    '\n',
    '\\',
  ].map(function placeOf(ending: string,): number {
    return text.indexOf(ending,);
  },)
    .filter(function stands(at: number,): boolean {
      return at >= 0;
    },);
  return text.slice(
    0,
    Math.min(
      text.length,
      ...ends,
    ),
  );
}

/**
 The programs one text starts: the `node package/...` commands of a step, and the workspace programs a `BUILD` target's
 inline script runs by package and name.

 @param text - a job's, an action's or a target's text

 @returns each program's repository-relative path

 @example
 ```ts
 programsStartedBy('run: node package/a/b/src/c.ts'); // ['package/a/b/src/c.ts']
 ```
 */
export function programsStartedBy(text: string,): readonly string[] {
  /**
   The paths a `node` command names.
   */
  const commanded = text.split('node package/',)
    .slice(1,)
    .map(function programOfCommand(rest: string,): string {
      return `package/${firstWordOf(rest,)}`;
    },)
    .filter(function isSource(path: string,): boolean {
      return path.endsWith('.ts',);
    },);
  /**
   The programs an inline script runs by package folder and name.
   */
  const named = text.split('runWorkspaceNode(\'',)
    .slice(1,)
    .flatMap(function programOfCall(rest: string,): readonly string[] {
      /**
       The call's two quoted words, the folder and the name.
       */
      const [folder, , name,] = rest.split('\'',);
      return (folder === undefined) || (name === undefined) ? [] : [`${folder}/src/${name}.ts`,];
    },);
  return [
    ...commanded,
    ...named,
  ];
}

/**
 The local composite actions one job's text uses.

 @param jobText - the job's text

 @returns each action's `action.yml` path

 @example
 ```ts
 actionFilesUsedBy('uses: ./.github/actions/pants-setup'); // ['.github/actions/pants-setup/action.yml']
 ```
 */
export function actionFilesUsedBy(jobText: string,): readonly string[] {
  return jobText.split('uses: ./',)
    .slice(1,)
    .map(function actionOfUse(rest: string,): string {
      return `${firstWordOf(rest,)}/action.yml`;
    },);
}

/**
 The programs the targets the job runs start: the type check and unit test tasks of every package, the root preparation,
 and everything those run after or start.

 @param tasks - the task references the job runs for its packages

 @param targetsOf - reads the targets of one folder's `BUILD` file, the root's under the empty folder

 @returns each program's path

 @example
 ```ts
 programsOfRunTargets({ tasks: ['//package/a/b:test:unit'], targetsOf });
 ```
 */
export function programsOfRunTargets({
  tasks,
  targetsOf,
}: {
  readonly tasks: Iterable<string>;
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
},): readonly string[] {
  /**
   The targets the job starts.
   */
  const starts: TargetAddress[] = targetsOf('',)
    .has(PREPARE_TARGET,)
    ? [
      {
        folder: '',
        name: PREPARE_TARGET,
      },
    ]
    : [];
  for (const task of tasks) {
    starts.push(addressOf({
      from: '',
      address: pantsTargetAddressOf({ task, },),
    },),);
  }
  return [
    ...new Set(targetsReachedFrom({
      starts,
      targetsOf,
      followsInvoked: true,
    },)
      .flatMap(function programsOfTarget({ target, },): readonly string[] {
        return programsStartedBy(target.text,);
      },),),
  ];
}

//endregion Finding the programs the job starts

//region Following what the programs import

/**
 What following one file's imports found.
 */
type Imports = {
  /**
   The files its relative imports name.
   */
  readonly files: readonly string[];
  /**
   The workspace packages its other imports name.
   */
  readonly packages: readonly string[];
};

/**
 The files and workspace packages one program imports.

 @param path - the program's repository-relative path

 @param text - its text

 @returns the files its relative imports name and the packages its scoped ones do

 @example
 ```ts
 importsOf({ path: 'package/a/b/src/c.ts', text: "import './d.ts';" }); // { files: ['package/a/b/src/d.ts'], packages: [] }
 ```
 */
function importsOf({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): Imports {
  /**
   Every specifier the program imports.
   */
  const specifiers = importSpecifiersOf({ text, },);
  return {
    files: specifiers.filter(function isRelative(specifier: string,): boolean {
      return specifier.startsWith('.',);
    },)
      .map(function fileOf(specifier: string,): string {
        return posix.join(
          posix.dirname(path,),
          specifier,
        );
      },),
    packages: specifiers.filter(function isScoped(specifier: string,): boolean {
      return specifier.startsWith('@',);
    },)
      .map(function packageOf(specifier: string,): string {
        return specifier.split('/',)
          .slice(
          0,
          2,
          )
          .join('/',);
      },),
  };
}

/**
 The programs some entries start and everything they import, as paths of this repository: a file for each relative import,
 and the source folder of each workspace package imported by name.

 @param entries - the programs started

 @param textsOf - reads the files of the commit under test, leaving out what it does not hold

 @param folderOfName - the folder of each workspace package by name

 @returns each file, and each imported package's source folder with a closing `/`

 @example
 ```ts
 await importClosureOf({ entries: ['package/a/b/src/c.ts'], textsOf, folderOfName });
 ```
 */
export async function importClosureOf({
  entries,
  textsOf,
  folderOfName,
}: {
  readonly entries: readonly string[];
  readonly textsOf: (paths: readonly string[],) => Promise<ReadonlyMap<string, string>>;
  readonly folderOfName: ReadonlyMap<string, string>;
},): Promise<readonly string[]> {
  /**
   The files found so far.
   */
  const files = new Set<string>();
  /**
   The package source folders found so far.
   */
  const folders = new Set<string>();
  /**
   The files still to read, one wave of imports at a time.
   */
  const wave = { paths: [...new Set(entries,),], };
  /* oxlint-disable eslint/no-await-in-loop -- each wave of files is named by the one before it. */
  while (wave.paths
    .length
    > 0) {
    /**
     This wave's texts.
     */
    const texts = await textsOf(wave.paths,);
    for (const path of texts.keys()) files.add(path,);
    /**
     What this wave imports.
     */
    const imported = [...texts.keys(),].map(function importsOfFile(path: string,): Imports {
      return importsOf({
        path,
        text: texts.get(path,) ?? '',
      },);
    },);
    for (const found of imported) {
      for (const name of found.packages) {
        /**
         The folder of a package of this workspace, or nothing for one from a registry.
         */
        const folder = folderOfName.get(name,);
        if (folder !== undefined) folders.add(`${folder}/src/`,);
      }
    }
    wave.paths = [
      ...new Set(imported.flatMap(function filesOfImports(found: Imports,): readonly string[] {
        return found.files;
      },),),
    ].filter(function isUnread(path: string,): boolean {
      return !files.has(path,);
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return [
    ...files,
    ...folders,
  ];
}

//endregion Following what the programs import

//region The job's files

/**
 The files one job of the workflow runs: the programs its steps, its composite actions and the targets it runs start, the
 program the link on its search path points to, and everything they import.

 @param job - the job's id, which is the check's

 @param runTasks - the task references the job runs through Pants beside its preparation, left out for a job that runs no
   target

 @param buildTextOf - the text of one folder's `BUILD` file, the root's under the empty folder, empty for none

 @param textsOf - reads the files of the commit under test, leaving out what it does not hold

 @param folderOfName - the folder of each workspace package by name

 @returns each file, and each imported package's source folder, or nothing for a commit without the workflow

 @throws {@link SelectionError} when the workflow holds no such job

 @example
 ```ts
 await jobProgramFilesOf({ job: 'closure-rust', buildTextOf, textsOf, folderOfName });
 ```
 */
export async function jobProgramFilesOf({
  job,
  runTasks,
  buildTextOf,
  textsOf,
  folderOfName,
}: {
  readonly job: string;
  readonly runTasks?: readonly string[];
  readonly buildTextOf: (folder: string,) => string;
  readonly textsOf: (paths: readonly string[],) => Promise<ReadonlyMap<string, string>>;
  readonly folderOfName: ReadonlyMap<string, string>;
},): Promise<readonly string[]> {
  /**
   The workflow that holds the job.
   */
  const workflowText = (await textsOf([JOB_WORKFLOW_PATH,],)).get(JOB_WORKFLOW_PATH,) ?? '';
  if (workflowText === '') return [];
  /**
   The job's own lines.
   */
  const jobText = jobTextOf({
    workflowText,
    job,
  },);
  /**
   The lines of the steps whose programs can change what a package's check says.
   */
  const judgedText = judgingStepTextsOf({
    job,
    jobText,
  },);
  /**
   The text of every composite action the job's judging steps use.
   */
  const actions = await textsOf(actionFilesUsedBy(judgedText,),);
  /**
   Each `BUILD` file's targets, read once.
   */
  const parsed = new Map<string, ReadonlyMap<string, BuildTarget>>();
  /**
   What the link on the search path holds in the commit's tree: the path of the program it points to, from its folder.
   */
  const linkTarget = (await textsOf([PANTS_LINK_PATH,],)).get(PANTS_LINK_PATH,);
  return await importClosureOf({
    entries: [
      ...(linkTarget === undefined
        ? []
        : [
          posix.join(
            posix.dirname(PANTS_LINK_PATH,),
            linkTarget,
          ),
        ]),
      ...[
        judgedText,
        ...actions.values(),
      ].flatMap(function programsOfStep(text: string,): readonly string[] {
        return programsStartedBy(text,);
      },),
      ...(runTasks === undefined ? [] : programsOfRunTargets({
        tasks: runTasks,
        targetsOf: function targetsOf(folder: string,): ReadonlyMap<string, BuildTarget> {
          /**
           The targets an earlier read of this folder gave.
           */
          const held = parsed.get(folder,);
          if (held !== undefined) return held;
          /**
           This folder's targets.
           */
          const targets = targetsIn(buildTextOf(folder,),);
          parsed.set(
            folder,
            targets,
          );
          return targets;
        },
      },)),
    ],
    textsOf,
    folderOfName,
  },);
}

/**
 The files the package tests job runs, which runs the type check and the unit tests of every package it can test.

 @param job - the job's id, which is the check's

 @param testable - what the check can test, whose tasks the job runs

 @param buildTextOf - the text of one folder's `BUILD` file, the root's under the empty folder, empty for none

 @param textsOf - reads the files of the commit under test, leaving out what it does not hold

 @param folderOfName - the folder of each workspace package by name

 @returns each file, and each imported package's source folder

 @example
 ```ts
 await jobFilesOf({ job: 'package-tests', testable, buildTextOf, textsOf, folderOfName });
 ```
 */
export async function jobFilesOf({
  job,
  testable,
  buildTextOf,
  textsOf,
  folderOfName,
}: {
  readonly job: string;
  readonly testable: TestablePackages;
  readonly buildTextOf: (folder: string,) => string;
  readonly textsOf: (paths: readonly string[],) => Promise<ReadonlyMap<string, string>>;
  readonly folderOfName: ReadonlyMap<string, string>;
},): Promise<readonly string[]> {
  return await jobProgramFilesOf({
    job,
    runTasks: [...testable.tested
      .values(),].flatMap(function tasksOfPackage(target,): readonly string[] {
        return [
          target.typeCheckTask,
          target.unitTestTask,
        ].filter(function isRun(task: string,): boolean {
          return task !== '';
        },);
      },),
    buildTextOf,
    textsOf,
    folderOfName,
  },);
}

//endregion The job's files
