/**
 Test fixture for the daily update's package checks: a repository in memory, scripted package checks that answer
 differently before and after the update, and a recording stand-in for `gh`.

 Nothing here touches the network, git, the desktop or the real `gh`.

 @module
 */

import type {
  ScriptedPass,
} from './daily-update-checks-fixture-script.ts';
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
  packageCheckEffects,
  snapshotOfTracked,
  updateEffects,
} from './daily-update-checks-fixture-effects.ts';

export {
  FIXTURE_GLOBAL_LOCK,
  FIXTURE_GLOBAL_PLAN,
  FIXTURE_REPOSITORY,
  FIXTURE_WALL_NOW,
} from './daily-update-checks-fixture-constants.ts';
export type { ScriptedCheck, } from './daily-update-checks-fixture-script.ts';
export type { ScriptedCheckRun, } from './daily-update-checks-fixture-script.ts';
export type { ScriptedPass, } from './daily-update-checks-fixture-script.ts';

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
 A pass that succeeds.
 */
export const PASSES: ScriptedPass = { exitCode: 0, };

/**
 Builds the empty world: tracked files, the global lock and the first commit.

 @param options - the fixture options

 @returns the world

 @example
 ```ts
 const world = emptyWorld({ tracked: {}, checks: {}, },);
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
    checksRun: [],
    ghCalls: [],
    pending: options.pending ?? [],
    maximumInFlight: 0,
    history: new Map(),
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
  world.history
    .set(
    'c0',
    snapshotOfTracked({
      world,
      trackedPaths: Object.keys(options.tracked,),
    },),
    );
  return world;
}

/**
 Builds the world and both effect sets over it.

 @param options - tracked files, scripted checks, edits and `gh` answers

 @returns the effects of the update, the effects of the checks, and the world they act on

 @example
 ```ts
 const { effects, checkEffects, world, } = fixture({ tracked: {}, checks: {}, },);
 ```
 */
export function fixture(options: FixtureOptions,): Fixture {
  /**
   The world the effects act on.
   */
  const world = emptyWorld(options,);
  /**
   Whether any update command has run, which is what separates the passes, and the commit the repository is at.
   */
  const state = {
    updated: false,
    head: 'c0',
  };
  return {
    effects: updateEffects({
      options,
      world,
      state,
    },),
    checkEffects: packageCheckEffects({
      options,
      world,
      state,
    },),
    world,
  };
}
