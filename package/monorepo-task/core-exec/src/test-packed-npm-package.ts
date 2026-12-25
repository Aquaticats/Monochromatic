#!/usr/bin/env node

/**
 The test step of `.github/workflows/npm-publish.yml`'s pack job: runs every test of the chosen package against the
 files of the tarball that publishes, before anything is uploaded.

 Reads `NPM_PACKAGE` (the package's folder under `package/`, such as `logger/core`), `NPM_PACK_DIR` (the folder
 `pnpm pack` wrote its one tarball into) and `RUNNER_TEMP` (where the tarball is unpacked).

 The tests load the package's built files from `dist/` in its folder, so the program first replaces those with the ones
 the tarball holds, and after every task compares them again: a task that rebuilds the package is allowed only to write
 the same bytes. What runs comes from `npm-package-test-runs.ts`: every test target Pants lists for the folder and its
 sidecars, and the browser and end-to-end test files of those folders. A package with no test target fails.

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
  StepExitError,
} from './github-actions-step-support.ts';
import {
  type ListedTarget,
  testRunsOf,
} from './npm-package-test-runs.ts';
import {
  builtDifferences,
  builtEntries,
  filesUnder,
  onlyTarball,
  placeBuiltFiles,
} from './packed-npm-package.ts';
import {
  PANTS_PROGRAM,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';

//region The package and its folders

/**
 Parts of a package's folder under `package/`: its category and its name.
 */
const PACKAGE_NAME_PARTS = 2;

/**
 Folders of a package whose test files are not the package's own.
 */
const SKIPPED_FOLDERS: readonly string[] = [
  'node_modules',
  'dist',
];

/**
 The package's folder, checked to be one folder of one category.

 @param name - `category/name`, as the workflow's choice gives it

 @returns `package/category/name`

 @throws {@link StepExitError} When the name is no such folder or holds no `BUILD`

 @example
 ```ts
 const folder = await packageFolderOf('logger/core');
 ```
 */
async function packageFolderOf(name: string,): Promise<string> {
  /**
   The category and the name.
   */
  const parts = name.split('/',);
  /**
   The folder from the repository root.
   */
  const folder = `package/${name}`;
  if ((parts.length !== PACKAGE_NAME_PARTS)
    || parts.some(function isNoFolderName(part: string,): boolean {
      return (part === '') || part.startsWith('.',);
    },)
    || (!(await pathFacts(`${folder}/BUILD`,)).isFile))
    failWith({
      message: `::error::NPM_PACKAGE is '${name}', and ${folder}/BUILD is no package's. Give the folder under package/, such as logger/core, and run from the repository root.`,
      status: 1,
    },);
  return folder;
}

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

 @throws {@link StepExitError} When the two manifests name different releases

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
 Whether a value is a target as `pants peek` prints it.

 @param value - One element of the printed array

 @returns True when it holds an address and a target type

 @example
 ```ts
 isListedTarget({ address: 'package/a/b:test.unit', target_type: 'adhoc_tool', });
 ```
 */
function isListedTarget(value: unknown,): value is ListedTarget {
  return ((typeof jsonAt({
    value,
    keys: ['address',],
  },)) === 'string') && ((typeof jsonAt({
    value,
    keys: ['target_type',],
  },)) === 'string');
}

/**
 Every runnable target the folders' `BUILD` files declare, as Pants reads them.

 @param folders - Package folders

 @returns The targets

 @throws {@link StepExitError} With Pants' status when it cannot list them

 @throws {@link Error} When it prints something else than targets

 @example
 ```ts
 const targets = await listedTargetsOf(['package/logger/core',],);
 ```
 */
async function listedTargetsOf(folders: readonly string[],): Promise<readonly ListedTarget[]> {
  /**
   What Pants printed about them.
   */
  const answer = await runProgram({
    file: PANTS_PROGRAM,
    args: [
      '--no-pantsd',
      '--no-colors',
      '--level=error',
      '--filter-target-type=adhoc_tool,run_shell_command',
      'peek',
      '--exclude-defaults',
      ...folders.map(function everyTargetOf(folder: string,): string {
        return `${folder}:`;
      },),
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  if (answer.status !== 0)
    throw new StepExitError(answer.status,);
  /**
   The parsed array.
   */
  const targets: unknown = JSON.parse(answer.stdout,);
  if ((!Array.isArray(targets,)) || (!targets.every(isListedTarget,)))
    throw new Error(`pants peek printed no list of targets for ${folders.join(', ',)}`,);
  return targets;
}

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

//region The step

/**
 Tests the packed package.

 @throws {@link StepExitError} With status 1 when a task failed or left other built files than the packed ones

 @example
 ```ts
 await testPackedPackage();
 ```
 */
async function testPackedPackage(): Promise<void> {
  /**
   The package's folder.
   */
  const folder = await packageFolderOf(requiredEnvironment('NPM_PACKAGE',),);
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
   What the tarball holds under `dist/`.
   */
  const entries = await builtEntries(unpacked,);
  await placeBuiltFiles({
    unpacked,
    folder,
    entries,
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
  say(`Testing the built files of ${basename(tarball,)} with ${String(runs.length,)} tasks of ${folders.join(', ',)}.`,);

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
       Built files that are no longer the packed ones.
       */
      const differences = await builtDifferences({
        unpacked,
        folder,
        entries,
      },);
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
  say(`All ${String(statuses.length,)} tasks passed against the built files of ${basename(tarball,)}.`,);
}

//endregion The step

await runStep(testPackedPackage,);
