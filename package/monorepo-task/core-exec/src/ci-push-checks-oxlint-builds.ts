/**
 The builds the Oxlint package check needs before it lints: which folders each package reads built output of, and how they
 are built.

 Each start of Pants costs about three seconds, whatever it builds: the 38 builds of one job of 2026-12-31 took 195 s, of
 which 21 s were building. So all of them go into one call, the imported packages in one before it. When such a call fails,
 each package is built by itself, and its own failure is told as its own.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  buildTaskNameOf,
  capturedProgram,
  type OxlintProgramAnswer,
  type OxlintProgramRunner,
  type OxlintTaskLookup,
  type OxlintTaskRunner,
} from './ci-push-checks-oxlint-program.ts';
import { OXLINT_ROOT_FOLDER, } from './ci-push-checks-oxlint-root-files.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import { sayOnStandardError, } from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOfTasks,
  pantsTargetKindOf,
} from './pants-task-invocation.ts';
import { runInBoundedPool, } from './run-in-a-bounded-pool.ts';

//region Which folders are built

/**
 The workspace folders whose built output one package's lint imports.

 @param request - the package folder and the checkout

 @returns the folders
 */
export type OxlintDependencyLookup = (request: {
  readonly folder: string;
  readonly cwd: string;
}) => Promise<readonly string[]>;

/**
 The folders whose builds a package's lint needs before it runs, dependencies first and the package last.

 A package whose own lint imports no built output and no dependency's built output gets an empty plan, so no build runs
 for it.

 @param folder - repository-relative package folder

 @param cwd - the checkout root

 @param hasBuild - whether a folder's own lint imports its built output or generated source

 @param dependencyFoldersOf - workspace folders whose built output the package imports

 @returns the folders to build, in order

 @example
 ```ts
 const layout = await buildFoldersOf({ folder: 'package/a/b', cwd, hasBuild, dependencyFoldersOf });
 ```
 */
async function buildFoldersOf({
  folder,
  cwd,
  hasBuild,
  dependencyFoldersOf,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly hasBuild: OxlintTaskLookup;
  readonly dependencyFoldersOf: (request: {
    readonly folder: string;
    readonly cwd: string;
  }) => Promise<readonly string[]>;
},): Promise<readonly string[]> {
  /**
   Whether the changed package's own lint imports built output or generated source.
   */
  const ownNeedsBuild = await hasBuild({
    folder,
    cwd,
  },);
  /**
   Workspace dependencies whose built output the package's lint imports.
   */
  const dependencyFolders = await dependencyFoldersOf({
    folder,
    cwd,
  },);
  /**
   Every folder to build, dependencies before the package.
   */
  const layout = [
    ...dependencyFolders.filter(function notSelf(candidate,) {
      return candidate !== folder;
    },),
    ...(ownNeedsBuild ? [folder,] : []),
  ];
  return [...new Set(layout,),];
}

//endregion Which folders are built

//region Building many packages in one call

/**
 Builds several packages together.

 @param request - the package folders and the checkout

 @returns the folders it built, none when the call failed, so that each is built by itself
 */
export type OxlintJointBuilder = (request: {
  readonly folders: readonly string[];
  readonly cwd: string;
}) => Promise<readonly string[]>;

/**
 Builds several packages in one Pants call.

 A package without a build that runs here, and one whose build Pants only runs by itself, is left out.

 @param folders - repository-relative package folders

 @param cwd - the checkout root

 @param atOnce - how many packages are read at once to find their build

 @param run - what runs Pants

 @returns the folders it built, none when the call failed or would have held a single build

 @example
 ```ts
 await buildInOneCall({ folders: ['package/a/core', 'package/b/core'], cwd: process.cwd(), atOnce: 4 });
 ```
 */
export async function buildInOneCall({
  folders,
  cwd,
  atOnce,
  run = capturedProgram,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly atOnce: number;
  readonly run?: OxlintProgramRunner;
},): Promise<readonly string[]> {
  /**
   Each folder with the task that builds it.
   */
  const named = await runInBoundedPool({
    items: folders,
    atOnce,
    run: async function nameTask(folder: string,): Promise<readonly {
      readonly folder: string;
      readonly task: string;
    }[]> {
      /**
       The build task this package needs, or nothing when none runs here.
       */
      const taskName = await buildTaskNameOf({
        folder,
        cwd,
      },);
      return taskName.present ? [{
        folder,
        task: `//${folder}:${taskName.value}`,
      },] : [];
    },
  },);
  /**
   The builds one call can hold.
   */
  const builds = named.flat()
    .filter(function canShareACall({ task, },): boolean {
      return pantsTargetKindOf({ task, },) !== 'run_shell_command';
    },);
  // One build alone gains nothing here, and by itself it names its own failure at once.
  if (builds.length <= 1) return [];
  /**
   What the call ended with. The builds write into the checkout Pants watches, and each new output folder made it throw away
   running builds and start them again: 194 times for the 149 builds of a trial of 2026-12-31, which took 411 s. No build
   needs the watching, because each reads its files when it starts.
   */
  const answer = await run({
    file: PANTS_PROGRAM,
    args: [
      '--no-watch-filesystem',
      ...pantsExportCodegenArgsOfTasks({
        tasks: builds.map(function taskOf({ task, },): string {
          return task;
        },),
      },),
    ],
    cwd,
  },);
  if (answer.status !== 0) {
    sayOnStandardError(`Building ${String(builds.length,)} packages in one Pants call ended with status ${String(answer.status,)}, so each is built by itself and tells its own failure`,);
    return [];
  }
  return builds.map(function folderOf({ folder, },): string {
    return folder;
  },);
}

//endregion Building many packages in one call

//region Building what the lint of all packages needs

/**
 What was built before the lint.
 */
export type OxlintBuilds = {
  /**
   For each package, the folders built before its lint, dependencies first and the package last when it needs one.
   */
  readonly layouts: ReadonlyMap<string, readonly string[]>;
  /**
   What building each folder left. A folder that comes after a failed one in every layout is missing.
   */
  readonly answers: ReadonlyMap<string, OxlintProgramAnswer>;
};

/**
 Builds everything the packages' lint reads, each folder once, before the first package is linted.

 @param packages - the packages to lint

 @param cwd - the checkout root

 @param atOnce - how many packages are read at once to find what they need

 @param hasBuild - whether a folder's own lint imports its built output or generated source

 @param dependencyFoldersOf - workspace folders whose built output a package imports

 @param buildTogether - builds several packages in one call, left out to build each by itself

 @param runBuild - builds one package

 @returns what was built and how each build ended

 @example
 ```ts
 await buildForTheLint({ packages, cwd, atOnce: 4, hasBuild, dependencyFoldersOf, buildTogether, runBuild });
 ```
 */
export async function buildForTheLint({
  packages,
  cwd,
  atOnce,
  hasBuild,
  dependencyFoldersOf,
  buildTogether,
  runBuild,
}: {
  readonly packages: readonly string[];
  readonly cwd: string;
  readonly atOnce: number;
  readonly hasBuild: OxlintTaskLookup;
  readonly dependencyFoldersOf: OxlintDependencyLookup;
  readonly buildTogether?: OxlintJointBuilder;
  readonly runBuild: OxlintTaskRunner;
},): Promise<OxlintBuilds> {
  /**
   The folders to build before each package's lint.
   */
  const layouts = new Map(await runInBoundedPool({
    items: packages,
    atOnce,
    run: async function layoutOf(folder: string,): Promise<readonly [
      string,
      readonly string[],
    ]> {
      return [
        folder,
        folder === OXLINT_ROOT_FOLDER ? [] : await buildFoldersOf({
          folder,
          cwd,
          hasBuild,
          dependencyFoldersOf,
        },),
      ];
    },
  },),);
  /**
   The folders some package imports built output of. They are built before the others, because a `BUILD` file need not
   declare what only the lint reads.
   */
  const imported = new Set(packages.flatMap(function dependenciesOf(folder: string,): readonly string[] {
    return (layouts.get(folder,) ?? []).filter(function isDependency(candidate,): boolean {
      return candidate !== folder;
    },);
  },),);
  /**
   The folders only their own lint needs built.
   */
  const own = new Set([...layouts.values(),].flat()
    .filter(function isOnlyOwn(folder,): boolean {
      return !imported.has(folder,);
    },),);
  /**
   What building each folder left.
   */
  const answers = new Map<string, OxlintProgramAnswer>();
  /* oxlint-disable eslint/no-await-in-loop -- the builds write into one checkout and later ones read what earlier ones wrote, so they are ordered. */
  for (const group of [
    imported,
    own,
  ]) {
    if ((group.size === 0) || (buildTogether === undefined)) continue;
    for (const folder of await buildTogether({
      folders: [...group,],
      cwd,
    },)) {
      answers.set(
        folder,
        {
          status: 0,
          stdout: '',
        },
      );
    }
  }
  for (const layout of layouts.values()) {
    for (const folder of layout) {
      /**
       What building this folder left, reused when it is already built.
       */
      const answer = answers.get(folder,) ?? await runBuild({
        folder,
        cwd,
      },);
      answers.set(
        folder,
        answer,
      );
      if ((answer.unavailable !== undefined) || (answer.status !== 0)) break;
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    layouts,
    answers,
  };
}

/**
 The first build one package's lint needs and does not have.

 @param folder - the package

 @param builds - what was built before the lint

 @returns the folder whose build is missing with what its build left, or nothing when the package can be linted

 @throws {@link Error} When a folder the package needs was never built

 @example
 ```ts
 missingBuildOf({ folder: 'package/a/core', builds });
 ```
 */
export function missingBuildOf({
  folder,
  builds,
}: {
  readonly folder: string;
  readonly builds: OxlintBuilds;
},): Absence<{
  readonly folder: string;
  readonly answer: OxlintProgramAnswer;
}> {
  /**
   The folders built before this package's lint.
   */
  const layout = builds.layouts
    .get(folder,)
    ?? [];
  for (const buildFolder of layout) {
    /**
     What building this folder left.
     */
    const answer = builds.answers
      .get(buildFolder,);
    if (answer === undefined) throw new Error(`${buildFolder} was not built before the lint of ${folder}`,);
    if ((answer.unavailable !== undefined) || (answer.status !== 0)) {
      return present({
        folder: buildFolder,
        answer,
      },);
    }
  }
  return NOTHING_FOUND;
}

//endregion Building what the lint of all packages needs
