/**
 The fixture's scripted update effects and its report of GitHub's checks over its pretend world.

 @module
 */

import {
  type CheckEffects,
  type CommandOutcome,
  type DailyUpdateEffects,
  type FileText,
  FILE_NOT_THERE,
  type GhResult,
  type RenderedIssue,
  type UpdateCommand,
} from '../dist/final/node/testing.mjs';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import { FIXTURE_REPOSITORY, } from './daily-update-checks-fixture-constants.ts';
import { answerApi, } from './daily-update-checks-fixture-github.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';
import {
  NOT_SCRIPTED_ANSWER,
  type FixtureOptions,
  type FixtureWorld,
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
 Stands in for the journal of a fixture world that keeps none.

 @example
 ```ts
 keepNoJournal();
 ```
 */
export function keepNoJournal(): void {
  // The fixture keeps no journal here.
}

/**
 Builds the effects of the update over a world.

 @param options - the fixture options

 @param world - the world

 @returns the effects

 @example
 ```ts
 const effects = updateEffects({ options, world, },);
 ```
 */
export function updateEffects({
  options,
  world,
}: {
  readonly options: FixtureOptions;
  readonly world: FixtureWorld;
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
      world.head = `n${world.commits
        .length
        + 1}`;
      world.commits
        .push({
          id: world.head,
          message,
          paths,
        },);
      world.history
        .set(
        world.head,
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
      return Promise.resolve(world.head,);
    },
    notify: function notify(request,): Promise<void> {
      world.notifications
        .push(request,);
      return Promise.resolve();
    },
    log: function log(line,): void {
      world.logs
        .push(line,);
    },
  };
}

/**
 Builds the effects of the report of GitHub's checks over a world. A commit is in another's history when it was made
 no later than it.

 @param options - the fixture options

 @param world - the world

 @returns the effects

 @example
 ```ts
 const checkEffects = githubEffects({ options, world, },);
 ```
 */
export function githubEffects({
  options,
  world,
}: {
  readonly options: FixtureOptions;
  readonly world: FixtureWorld;
},): CheckEffects {
  return {
    fileAt: function fileAt({
      commit,
      path,
    },): Promise<string> {
      return Promise.resolve(world.history
        .get(commit,)
        ?.get(path,)
        ?? '',);
    },
    isAncestor: function isAncestor({
      ancestor,
      descendant,
    },): Promise<boolean> {
      /**
       Every commit, oldest first.
       */
      const order = [...world.history
        .keys(),];
      return Promise.resolve(order.includes(ancestor,) && order.includes(descendant,)
        && (order.indexOf(ancestor,) <= order.indexOf(descendant,)),);
    },
    commitsBetween: function commitsBetween({
      from,
      to,
    },): ReturnType<CheckEffects['commitsBetween']> {
      /**
       Every commit, oldest first.
       */
      const order = [...world.history
        .keys(),];
      return Promise.resolve(order.slice(
        order.indexOf(from,) + 1,
        order.indexOf(to,) + 1,
      )
        .toReversed()
        .map(function withSubject(commit,) {
          return {
            commit,
            subject: `the change of ${commit}`,
          };
        },),);
    },
    changedPathsBetween: function changedPathsBetween({
      from,
      to,
    },): Promise<readonly string[]> {
      if (from === to) return Promise.resolve([],);
      /**
       The tracked text at the older commit.
       */
      const earlier = world.history
        .get(from,)
        ?? new Map<string, string>();
      /**
       The tracked text at the newer commit.
       */
      const later = world.history
        .get(to,)
        ?? new Map<string, string>();
      /**
       Every path either commit tracks.
       */
      const paths = new Set([
        ...earlier.keys(),
        ...later.keys(),
      ],);
      return Promise.resolve([...paths,].filter(function differs(path,) {
        return earlier.get(path,) !== later.get(path,);
      },),);
    },
    changedPathsOfCommit: function changedPathsOfCommit({ commit, },): Promise<readonly string[]> {
      return Promise.resolve(world.commits
        .find(function isCommit(one,) {
          return one.id === commit;
        },)
        ?.paths
        ?? [],);
    },
    temporaryRoot: options.temporaryRoot ?? join(
      homedir(),
      'temp',
      'agent',
    ),
    readCheckState: function readCheckState(): ReturnType<CheckEffects['readCheckState']> {
      return Promise.resolve(world.checkState,);
    },
    writeCheckState: function writeCheckState(nextState,): Promise<void> {
      world.checkState = nextState;
      return Promise.resolve();
    },
    gh: async function gh(request,): Promise<GhResult> {
      if (request.args[0] === 'api') {
        world.apiCalls
          .push(request,);
        if (options.apiRefusal !== undefined) {
          return {
            exitCode: 1,
            stdout: '',
            stderr: options.apiRefusal,
          };
        }
        if (options.api !== undefined) {
          /**
           What the test's scripted `gh api` answered.
           */
          const scripted = options.api(
            request,
            world,
          );
          if (scripted !== NOT_SCRIPTED_ANSWER) return scripted;
        }
        return answerApi({
          args: request.args,
          runs: options.runs ?? [],
        },);
      }
      world.ghCalls
        .push(request,);
      return await (options.gh ?? answerLikeAnEmptyTracker)(
        request,
        world,
      );
    },
    readPendingIssues: function readPendingIssues(): Promise<readonly RenderedIssue[]> {
      return Promise.resolve(world.pending,);
    },
    writePendingIssues: function writePendingIssues(issues,): Promise<void> {
      world.pending = issues;
      return Promise.resolve();
    },
  };
}
