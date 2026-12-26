/**
 Test fixture for the daily update: a repository in memory, a recording stand-in for `gh` that answers GitHub's push
 runs and issues, and no way to run a package's check.

 Nothing here touches the network, git, the desktop or the real `gh`.

 @module
 */

import type {
  Fixture as FixtureShape,
  FixtureCommit as FixtureCommitShape,
  FixtureNotification as FixtureNotificationShape,
  FixtureOptions as FixtureOptionsShape,
  FixtureWorld as FixtureWorldShape,
} from './daily-update-checks-fixture-types.ts';
import {
  FIXTURE_GLOBAL_LOCK,
  FIXTURE_GLOBAL_PLAN,
  FIXTURE_REPOSITORY,
} from './daily-update-checks-fixture-constants.ts';
import {
  githubEffects,
  snapshotOfTracked,
  updateEffects,
} from './daily-update-checks-fixture-effects.ts';

export {
  FIXTURE_GLOBAL_LOCK,
  FIXTURE_GLOBAL_PLAN,
  FIXTURE_REPOSITORY,
  FIXTURE_WALL_NOW,
} from './daily-update-checks-fixture-constants.ts';
export { NOT_SCRIPTED_ANSWER, } from './daily-update-checks-fixture-types.ts';
export type { FixtureRun, } from './daily-update-checks-fixture-types.ts';

/**
 A commit made by the fixture, with the paths it holds; defined in `daily-update-checks-fixture-types.ts`.
 */
export type FixtureCommit = FixtureCommitShape;

/**
 A notification the fixture received; defined in `daily-update-checks-fixture-types.ts`.
 */
export type FixtureNotification = FixtureNotificationShape;

/**
 What the fixture recorded; defined in `daily-update-checks-fixture-types.ts`.
 */
export type FixtureWorld = FixtureWorldShape;

/**
 Options of the fixture; defined in `daily-update-checks-fixture-types.ts`.
 */
export type FixtureOptions = FixtureOptionsShape;

/**
 What the fixture hands to a test; defined in `daily-update-checks-fixture-types.ts`.
 */
export type Fixture = FixtureShape;

/**
 Builds the empty world: tracked files, the global lock and the first commit.

 @param options - the fixture options

 @returns the world

 @example
 ```ts
 const world = emptyWorld({ tracked: {}, },);
 ```
 */
export function emptyWorld(options: FixtureOptions,): FixtureWorld {
  /**
   The world with the tracked files in place.
   */
  const world: FixtureWorld = {
    ran: [],
    files: new Map(Object.keys(options.tracked,)
      .map(function absolute(path,) {
        return [
          `${FIXTURE_REPOSITORY}/${path}`,
          options.tracked[path] ?? '',
        ] as const;
      },),),
    commits: [],
    notifications: [],
    logs: [],
    ghCalls: [],
    apiCalls: [],
    pending: options.pending ?? [],
    checkState: options.checkState ?? { kind: 'missing', },
    history: new Map(),
    head: options.earlierCommits
      ?.at(-1,)
      ?? 'c0',
  };
  world.files
    .set(
    FIXTURE_GLOBAL_LOCK,
    '{"tools":{}}',
    );
  world.files
    .set(
    FIXTURE_GLOBAL_PLAN,
    '{"tools":{}}',
    );
  /**
   The commits that are in history before the run, oldest first.
   */
  const earlier = [
    'c0',
    ...options.earlierCommits ?? [],
  ];
  for (const commit of earlier) {
    world.history
      .set(
      commit,
      snapshotOfTracked({
        world,
        trackedPaths: Object.keys(options.tracked,),
      },),
      );
  }
  return world;
}

/**
 Builds the world and both effect sets over it.

 @param options - tracked files, edits, push runs and `gh` answers

 @returns the effects of the update, those of the report, and the world they act on

 @example
 ```ts
 const { effects, checkEffects, world, } = fixture({ tracked: {}, },);
 ```
 */
export function fixture(options: FixtureOptions,): Fixture {
  /**
   The world the effects act on.
   */
  const world = emptyWorld(options,);
  return {
    effects: updateEffects({
      options,
      world,
    },),
    checkEffects: githubEffects({
      options,
      world,
    },),
    world,
  };
}
