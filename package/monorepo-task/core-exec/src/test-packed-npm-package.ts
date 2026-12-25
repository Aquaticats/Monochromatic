#!/usr/bin/env node

/**
 The test step of `.github/workflows/npm-publish.yml`'s pack job: runs every test of the chosen package against the
 files of the tarball that publishes, before anything is uploaded.

 Reads `NPM_PACKAGE` (the package's folder under `package/`, such as `logger/core`), `NPM_PACK_DIR` (the folder
 `pnpm pack` wrote its one tarball into) and `RUNNER_TEMP` (where the tarball is unpacked).

 The tests of a package with a `build` target load its built files from `dist/` in its folder, so the program first
 replaces those with the ones the tarball holds, and after every task compares them again: a task that rebuilds the
 package is allowed only to write the same bytes. A package with no `build` target publishes its sources as they are, so
 every file of its tarball has to be the folder's before the first task and after every one. What runs comes from
 `npm-package-test-runs.ts`: every test target Pants lists for the folder and its sidecars, and the browser and
 end-to-end test files of those folders. A package with no test target fails.

 The tarball's manifest is not put in place, because it drops the `./ts` entries the repository's own imports use; the
 pack job's tarball inspection and smoke test check the packed manifest.

 @example
 ```bash
 NPM_PACKAGE=logger/core NPM_PACK_DIR=/tmp/npm-pack node package/monorepo-task/core-exec/src/test-packed-npm-package.ts
 ```
 */

import {
  mkdtemp,
  readdir,
  rm,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import { runTasks, } from './ci-push-checks-task-list-logic.ts';
import {
  failWith,
  jsonAt,
  pathFacts,
  readJsonFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import {
  type ListedTarget,
  testRunsOf,
} from './npm-package-test-runs.ts';
import {
  chosenPackageFolderOf,
  declaresBuild,
  listedTargetsOf,
} from './npm-publish-chosen-package.ts';
import {
  builtDifferences,
  builtEntries,
  filesUnder,
  onlyTarball,
  placeBuiltFiles,
  sourceDifferences,
} from './packed-npm-package.ts';
import {
  PANTS_PROGRAM,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';

//region The package and its folders

/**
 Folders of a package whose test files are not the package's own.
 */
const SKIPPED_FOLDERS: readonly string[] = [
  'node_modules',
  'dist',
];

/**
 The sidecar folders beside a package: `<name>.<kind>` in the same category, with a `BUILD`.

 @param folder - The package folder

 @returns Their paths from the repository root, sorted

 @example
 ```ts
 await sidecarFoldersOf('package/logger/core'); // ['package/logger/core.fuzz']
 ```
 */
async function sidecarFoldersOf(folder: string,): Promise<readonly string[]> {
  /**
   The category folder.
   */
  const category = join(
    folder,
    '..',
  );
  /**
   What a sidecar's folder name starts with.
   */
  const prefix = `${basename(folder,)}.`;
  /**
   Candidate folders beside the package.
   */
  const candidates = (await readdir(category,))
    .filter(function isSidecarName(name: string,): boolean {
      return name.startsWith(prefix,);
    },)
    .map(function underCategory(name: string,): string {
      return join(
        category,
        name,
      );
    },);
  /**
   Which of them holds a `BUILD`.
   */
  const declares = await Promise.all(candidates.map(async function hasBuild(candidate: string,): Promise<boolean> {
    return (await pathFacts(join(
      candidate,
      'BUILD',
    ),)).isFile;
  },),);
  return candidates
    .filter(function isDeclared(
      _candidate: string,
      index: number,
    ): boolean {
      return declares[index] === true;
    },)
    .toSorted();
}

/**
 Stops the step unless the tarball is of the package in the folder: the same name and version.

 @param unpacked - The unpacked `package` folder

 @param folder - The package folder

 @throws StepExitError When the two manifests name different releases

 @example
 ```ts
 await checkSameRelease({ unpacked, folder, },);
 ```
 */
async function checkSameRelease(
  {
    unpacked,
    folder,
  }: {
    readonly unpacked: string;
    readonly folder: string;
  },
): Promise<void> {
  /**
   Name and version of each manifest.
   */
  const [packed, own,] = await Promise.all([
    unpacked,
    folder,
  ].map(async function releaseOf(where: string,): Promise<string> {
    /**
     The manifest.
     */
    const manifest = await readJsonFile(join(
      where,
      'package.json',
    ),);
    return [
      'name',
      'version',
    ]
      .map(function field(key: string,): string {
        return String(jsonAt({
          value: manifest,
          keys: [key,],
        },),);
      },)
      .join('@',);
  },),);
  if (packed !== own)
    failWith({
      message: `::error::The tarball holds ${String(packed,)} and ${folder} is ${String(own,)}. Pack the package named in NPM_PACKAGE before testing it.`,
      status: 1,
    },);
}

//endregion The package and its folders

//region What Pants and the folders declare

/**
 The test files of the folders that end in one suffix, from the repository root.

 @param folders - Package folders

 @param suffix - Such as `.browser.test.ts`

 @returns Paths, sorted within each folder

 @example
 ```ts
 await testFilesOf({ folders: ['package/logger/core',], suffix: '.browser.test.ts', },);
 ```
 */
async function testFilesOf(
  {
    folders,
    suffix,
  }: {
    readonly folders: readonly string[];
    readonly suffix: string;
  },
): Promise<readonly string[]> {
  /**
   The files of each folder.
   */
  const perFolder = await Promise.all(folders.map(async function filesOf(folder: string,): Promise<readonly string[]> {
    return (await filesUnder({
      folder,
      skipped: SKIPPED_FOLDERS,
    },))
      .filter(function ends(file: string,): boolean {
        return file.endsWith(suffix,);
      },)
      .map(function fromRoot(file: string,): string {
        return join(
          folder,
          file,
        );
      },);
  },),);
  return perFolder.flat();
}

//endregion What Pants and the folders declare

//region What publishes

/**
 What publishes, as the step holds the folder to it.
 */
type PublishedFiles = {
  /**
   How a line names them.
   */
  readonly named: 'built files' | 'packed files';

  /**
   Which of them the folder no longer holds as the tarball does.
   */
  readonly differences: () => Promise<readonly string[]>;
};

/**
 The built files of a package with a build, put where its tests load them.

 @param unpacked - The unpacked `package` folder

 @param folder - The package folder

 @returns How to compare them again

 @throws Error When the tarball holds no built files

 @example
 ```ts
 const published = await placedBuiltFiles({ unpacked, folder, },);
 ```
 */
async function placedBuiltFiles(
  {
    unpacked,
    folder,
  }: {
    readonly unpacked: string;
    readonly folder: string;
  },
): Promise<PublishedFiles> {
  /**
   What the tarball holds under `dist/`.
   */
  const entries = await builtEntries(unpacked,);
  await placeBuiltFiles({
    unpacked,
    folder,
    entries,
  },);
  return {
    named: 'built files',
    differences: async function ofTheBuild(): Promise<readonly string[]> {
      return await builtDifferences({
        unpacked,
        folder,
        entries,
      },);
    },
  };
}

/**
 The sources of a package without a build, which have to be what the folder holds before anything is tested.

 @param unpacked - The unpacked `package` folder

 @param folder - The package folder

 @returns How to compare them again

 @throws StepExitError With status 1 when a packed file is not the folder's

 @example
 ```ts
 const published = await sourcesAsPacked({ unpacked, folder, },);
 ```
 */
async function sourcesAsPacked(
  {
    unpacked,
    folder,
  }: {
    readonly unpacked: string;
    readonly folder: string;
  },
): Promise<PublishedFiles> {
  /**
   Which of the folder's files the tarball does not hold as they are.

   @returns one line per such file
   */
  async function differences(): Promise<readonly string[]> {
    return await sourceDifferences({
      unpacked,
      folder,
    },);
  }
  /**
   What differs before any task ran.
   */
  const before = await differences();
  for (const difference of before)
    sayOnStandardError(`::error::Before any task, ${folder}/${difference}, so what would be tested is not what publishes.`,);
  if (before.length > 0)
    failWith({
      message: `::error::${folder} is not what the tarball holds, so nothing is tested and nothing is published.`,
      status: 1,
    },);
  return {
    named: 'packed files',
    differences,
  };
}

//endregion What publishes

//region The step

/**
 Tests the packed package.

 @throws StepExitError With status 1 when a task failed or left other files than the packed ones

 @example
 ```ts
 await testPackedPackage();
 ```
 */
async function testPackedPackage(): Promise<void> {
  /**
   The package's folder.
   */
  const folder = await chosenPackageFolderOf(requiredEnvironment('NPM_PACKAGE',),);
  /**
   The one tarball, which the publish job uploads.
   */
  const tarball = await onlyTarball(requiredEnvironment('NPM_PACK_DIR',),);
  /**
   Where the tarball is unpacked.
   */
  const unpackRoot = await mkdtemp(join(
    requiredEnvironment('RUNNER_TEMP',),
    'packed-npm-package-',
  ),);
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      tarball,
      '--directory',
      unpackRoot,
    ],
    cwd: process.cwd(),
  },);
  /**
   The unpacked package, which a tarball of `pnpm pack` keeps under `package/`.
   */
  const unpacked = join(
    unpackRoot,
    'package',
  );
  await checkSameRelease({
    unpacked,
    folder,
  },);
  /**
   The package's folder and its sidecars'.
   */
  const folders = [
    folder,
    ...await sidecarFoldersOf(folder,),
  ];
  /**
   The targets those folders declare.
   */
  const targets = await listedTargetsOf(folders,);
  /**
   What publishes, which every task has to leave as the tarball holds it.
   */
  const published = declaresBuild({
    folder,
    targets,
  },)
    ? await placedBuiltFiles({
      unpacked,
      folder,
    },)
    : await sourcesAsPacked({
      unpacked,
      folder,
    },);
  /**
   Their browser and end-to-end test files.
   */
  const [browserFiles, e2eFiles,] = await Promise.all([
    '.browser.test.ts',
    '.e2e.test.ts',
  ].map(async function filesEnding(suffix: string,): Promise<readonly string[]> {
    return await testFilesOf({
      folders,
      suffix,
    },);
  },),);
  /**
   One word list per task, in the order they run.
   */
  const runs = testRunsOf({
    folder,
    targets,
    browserFiles: browserFiles ?? [],
    e2eFiles: e2eFiles ?? [],
  },);
  say(`Testing the ${published.named} of ${basename(tarball,)} with ${String(runs.length,)} tasks of ${folders.join(', ',)}.`,);

  /**
   How each task ended.
   */
  const statuses = await runTasks({
    tasks: runs,
    cwd: process.cwd(),
    runOneTask: async function runAgainstThePackedFiles(
      {
        words,
        cwd,
      }: {
        readonly words: readonly string[];
        readonly cwd: string;
      },
    ): Promise<number> {
      /**
       The task line as the log names it.
       */
      const line = words.join(' ',);
      /**
       The Pants arguments and environment the task line needs.
       */
      const invocation = pantsTaskInvocationOf({ words, },);
      /**
       The declared target the line names, when the package declares it.
       */
      const target = targets.find(function isNamed({ address, }: ListedTarget,): boolean {
        return words[0] === `//${address}`;
      },);
      // `export-codegen` on a `run_shell_command` target runs nothing and exits 0.
      if ((target?.target_type === 'run_shell_command') && (!invocation.args
        .includes('run',))) {
        sayOnStandardError(`::error::${line} is a run_shell_command target that the arguments chosen for it would not run.`,);
        return 1;
      }
      say(`Running: ${line}`,);
      /**
       How the task ended.
       */
      const { status, } = await runProgram({
        file: PANTS_PROGRAM,
        args: invocation.args,
        cwd,
        env: invocation.env,
      },);
      /**
       Files that are no longer the packed ones.
       */
      const differences = await published.differences();
      for (const difference of differences)
        sayOnStandardError(`::error::After ${line}, ${folder}/${difference}, so what was tested is not what publishes.`,);
      return differences.length === 0 ? status : status || 1;
    },
  },);
  await rm(
    unpackRoot,
    {
      recursive: true,
      force: true,
    },
  );
  /**
   How many tasks failed.
   */
  const failed = statuses
    .filter(function isFailed(status: number,): boolean {
      return status !== 0;
    },)
    .length;
  if (failed > 0)
    failWith({
      message: `::error::${String(failed,)} of ${String(statuses.length,)} tasks failed; ${basename(tarball,)} is not published.`,
      status: 1,
    },);
  say(`All ${String(statuses.length,)} tasks passed against the ${published.named} of ${basename(tarball,)}.`,);
}

//endregion The step

await runStep(testPackedPackage,);
