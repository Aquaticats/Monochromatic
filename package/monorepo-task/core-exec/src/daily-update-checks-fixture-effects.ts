/**
 The fixture's scripted update and check effects over its pretend world.

 @module
 */

import {
  type CheckEffects,
  type CommandOutcome,
  type DailyUpdateEffects,
  type FileText,
  FILE_NOT_THERE,
  type GhResult,
  type ListedTask,
  type RenderedIssue,
  type UpdateCommand,
} from '../dist/final/node/testing.mjs';
import type { PackageSources, } from '../dist/final/node/testing-build.mjs';

import {
  FIXTURE_GLOBAL_LOCK,
  FIXTURE_GLOBAL_PLAN,
  FIXTURE_REPOSITORY,
  FIXTURE_WALL_NOW,
} from './daily-update-checks-fixture-constants.ts';
import {
  changedPathsInWorld,
  checkStateOfFixture,
  type FixtureManifest,
  manifestsInWorld,
  writeFixtureCheckState,
} from './daily-update-checks-fixture-history.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';
import { packageSourcesOf, } from './daily-update-checks-fixture-package-sources.ts';
import { scriptedChecks, } from './daily-update-checks-fixture-scripted-checks.ts';
import type {
  FixtureOptions,
  FixtureWorld,
} from './daily-update-checks-fixture-types.ts';

export {
  FIXTURE_GLOBAL_LOCK,
  FIXTURE_REPOSITORY,
  FIXTURE_WALL_NOW,
} from './daily-update-checks-fixture-constants.ts';

/**
 Takes the text of every tracked file now.

 @param world - the world

 @param trackedPaths - repository-relative paths of the tracked files

 @returns repository-relative path to text

 @example
 ```ts
 const snapshot = snapshotOfTracked({ world, trackedPaths: ['a',], },);
 ```
 */
export function snapshotOfTracked({
  world,
  trackedPaths,
}: {
  readonly world: FixtureWorld;
  readonly trackedPaths: readonly string[];
},): ReadonlyMap<string, string> {
  return new Map(trackedPaths.map(function textOf(path,) {
    return [
      path,
      world.files
        .get(`${FIXTURE_REPOSITORY}/${path}`,)
        ?? '',
    ] as const;
  },),);
}

/**
 Stands in for the journal: the fixture keeps none.

 @example
 ```ts
 keepNoJournal();
 ```
 */
export function keepNoJournal(): void {
  // The fixture keeps no journal.
}

/**
 Builds the effects of the update over a world.

 @param options - the fixture options

 @param world - the world

 @param state - which pass the run is in and the commit it is at

 @returns the effects

 @example
 ```ts
 const effects = updateEffects({ options, world, state: { updated: false, head: 'c0', }, },);
 ```
 */
export function updateEffects({
  options,
  world,
  state,
}: {
  readonly options: FixtureOptions;
  readonly world: FixtureWorld;
  readonly state: {
    updated: boolean;
    head: string
  };
},): DailyUpdateEffects {
  /**
   Tracked paths in the repository.
   */
  const trackedPaths = Object.keys(options.tracked,);
  /**
   Paths that became dirty because a command edited them.
   */
  const edited = new Set<string>(options.dirty,);
  return {
    repository: FIXTURE_REPOSITORY,
    runCommand: function runScripted(command: UpdateCommand,): Promise<CommandOutcome> {
      state.updated = true;
      world.ran
        .push(command.label,);
      for (const [path, text,] of Object.entries(options.edits?.[command.label] ?? {},)) {
        world.files
          .set(
          path.startsWith('/',) ? path : `${FIXTURE_REPOSITORY}/${path}`,
          text,
          );
        edited.add(path,);
      }
      return Promise.resolve({
        exitCode: 0,
        timedOut: false,
        outputTail: '',
        outputScan: '',
        outputScanStandardOutput: '',
      },);
    },
    dirtyPaths: function dirtyPaths(): Promise<readonly string[]> {
      return Promise.resolve([...edited,],);
    },
    trackedPaths: function listTracked(): Promise<readonly string[]> {
      return Promise.resolve(trackedPaths,);
    },
    readText: function readText(absolutePath,): Promise<FileText> {
      return Promise.resolve(world.files
        .get(absolutePath,)
        ?? FILE_NOT_THERE,);
    },
    writeText: function writeText({
      absolutePath,
      text,
    },): Promise<void> {
      world.files
        .set(
        absolutePath,
        text,
        );
      return Promise.resolve();
    },
    removeFile: function removeFile(absolutePath,): Promise<void> {
      world.files
        .delete(absolutePath,);
      return Promise.resolve();
    },
    commit: function commit({
      message,
      paths,
    },): Promise<void> {
      state.head = `c${world.commits
        .length
        + 1}`;
      world.commits
        .push({
          id: state.head,
          message,
          paths,
        },);
      world.history
        .set(
        state.head,
        snapshotOfTracked({
          world,
          trackedPaths,
        },),
        );
      for (const path of paths) {
        edited.delete(path,);
      }
      return Promise.resolve();
    },
    headCommit: function headCommit(): Promise<string> {
      return Promise.resolve(state.head,);
    },
    notify: function notify(request,): Promise<void> {
      world.notifications
        .push(request,);
      return Promise.resolve();
    },
    log: keepNoJournal,
  };
}

/**
 Builds the effects of the package checks over a world.

 @param options - the fixture options

 @param world - the world

 @param state - which pass the run is in

 @returns the effects

 @example
 ```ts
 const checkEffects = packageCheckEffects({ options, world, state: { updated: false, head: 'c0', }, },);
 ```
 */
export function packageCheckEffects({
  options,
  world,
  state,
}: {
  readonly options: FixtureOptions;
  readonly world: FixtureWorld;
  readonly state: {
    updated: boolean;
    head: string
  };
},): CheckEffects {
  /**
   The scripted answer of each check, and the pretend clock those answers move.
   */
  const scripted = scriptedChecks({
    checks: options.checks,
    state,
    world,
    peak: world,
  },);

  return {
    listTasks: function listTasksEffect(): Promise<readonly ListedTask[]> {
      return options.listingFails === true
        ? Promise.reject(new Error('pants list failed',),)
        : Promise.resolve([...new Set([
          ...Object.keys(options.checks,),
          ...Object.keys(options.commands ?? {},),
          ...Object.keys(options.dependencies ?? {},),
        ],),]
          .map(function listed(name,) {
            return {
              name,
              command: options.commands?.[name] ?? '',
              dependencies: options.dependencies?.[name] ?? [],
            };
          },),);
    },
    runCheck: options.runCheck ?? scripted.runCheck,
    readPackage: function readPackageEffect(directory,): Promise<PackageSources> {
      return Promise.resolve(packageSourcesOf({
        files: world.files,
        repository: FIXTURE_REPOSITORY,
        directory,
      },),);
    },
    readDeclaration: function readDeclarationEffect(directory,): Promise<string> {
      /**
       Path of the package's declaration in the world.
       */
      const path = `${FIXTURE_REPOSITORY}/${directory}/package.json`;
      /**
       Every file of the world, by absolute path.
       */
      const { files, } = world;
      /**
       The package's declaration, or nothing when the world holds none.
       */
      const declaration = files.get(path,);
      if (declaration === undefined)
        return Promise.resolve('',);
      return Promise.resolve(declaration,);
    },
    fileAt: function fileAt({
      commit,
      path,
    },): Promise<string> {
      return Promise.resolve(world.history
        .get(commit,)
        ?.get(path,)
        ?? '',);
    },
    changedPaths: function changedPaths({
      before,
      after,
    },): Promise<readonly string[]> {
      return Promise.resolve(changedPathsInWorld({
        world,
        before,
        after,
      },),);
    },
    manifestsAt: function manifestsAt(commit,): Promise<readonly FixtureManifest[]> {
      return Promise.resolve(manifestsInWorld({
        world,
        commit,
      },),);
    },
    readCheckState: function readCheckState(): ReturnType<CheckEffects['readCheckState']> {
      return Promise.resolve(checkStateOfFixture({
        options,
        world,
      },),);
    },
    writeCheckState: function writeCheckState(nextState,): Promise<void> {
      writeFixtureCheckState({
        world,
        state: nextState,
      },);
      return Promise.resolve();
    },
    wallNow: function wallNow(): number {
      return Date.parse(options.wallNow ?? FIXTURE_WALL_NOW,);
    },
    gh: function gh(request,): Promise<GhResult> {
      world.ghCalls
        .push(request,);
      return Promise.resolve((options.gh ?? answerLikeAnEmptyTracker)(request,),);
    },
    readPendingIssues: function readPendingIssues(): Promise<readonly RenderedIssue[]> {
      return Promise.resolve(world.pending,);
    },
    writePendingIssues: function writePendingIssues(issues,): Promise<void> {
      world.pending = issues;
      return Promise.resolve();
    },
    now: scripted.now,
  };
}
