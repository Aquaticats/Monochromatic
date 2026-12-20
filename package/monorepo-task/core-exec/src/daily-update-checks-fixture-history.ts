/**
 The fixture's reads over its pretend history and its recorded check state.

 @module
 */

import {
  type CheckEffects,
  type CheckState,
  decodeCheckState,
  FAILED_PACKAGES_PATH,
} from '../dist/final/node/testing.mjs';
import type {
  FixtureOptions,
  FixtureWorld,
} from './daily-update-checks-fixture-types.ts';

/**
 Absolute path of the fixture's repository, defined here so this module does not import the fixture it helps.
 */
const FIXTURE_REPOSITORY = '/repo';

/**
 A manifest file: its repository-relative path and its text.
 */
export type FixtureManifest = {
  /**
   Repository-relative path.
   */
  readonly path: string;
  /**
   The manifest's text.
   */
  readonly text: string;
};

/**
 The paths that differ between two snapshots of the fixture's history.

 @param world - the fixture world

 @param before - earlier commit id

 @param after - later commit id

 @returns repository-relative paths, ordered

 @example
 ```ts
 changedPathsInWorld({ world, before: 'c0', after: 'c1', });
 ```
 */
export function changedPathsInWorld({
  world,
  before,
  after,
}: {
  readonly world: FixtureWorld;
  readonly before: string;
  readonly after: string;
},): readonly string[] {
  /**
   Snapshot of the earlier commit.
   */
  const earlier = world.history
    .get(before,);
  /**
   Snapshot of the later commit.
   */
  const later = world.history
    .get(after,);
  /**
   Every path either snapshot holds.
   */
  const paths = new Set<string>();
  if (earlier !== undefined) {
    earlier.forEach(function earlierPath(
      _text,
      path,
    ) {
      paths.add(path,);
    },);
  }
  if (later !== undefined) {
    later.forEach(function laterPath(
      _text,
      path,
    ) {
      paths.add(path,);
    },);
  }
  /**
   Paths whose texts differ, ordered.
   */
  const changed: string[] = [];
  if (earlier === undefined) {
    if (later !== undefined) {
      for (const path of later.keys()) changed.push(path,);
    }
  }
  else {
    for (const path of earlier.keys()) {
      if (earlier.get(path,) !== later?.get(path,)) changed.push(path,);
    }
  }
  return changed.toSorted();
}

/**
 The workspace and crate manifests of one commit's snapshot.

 @param world - the fixture world

 @param commit - the commit id

 @returns the manifests under package folders

 @example
 ```ts
 manifestsInWorld({ world, commit: 'c1', });
 ```
 */
export function manifestsInWorld({
  world,
  commit,
}: {
  readonly world: FixtureWorld;
  readonly commit: string;
},): readonly FixtureManifest[] {
  /**
   Snapshot of the commit.
   */
  const snapshot = world.history
    .get(commit,);
  /**
   Manifests found so far.
   */
  const manifests: FixtureManifest[] = [];
  if (snapshot === undefined) return manifests;
  snapshot.forEach(function manifestOf(
    text,
    path,
  ) {
    /**
     Whether the path sits under a package folder.
     */
    const isPackageManifest = path.startsWith('package/',);
    /**
     Whether the path is a package declaration.
     */
    const isPackageDeclaration = path.endsWith('/package.json',);
    /**
     Whether the path is a crate manifest.
     */
    const isCrateDeclaration = path.endsWith('/Cargo.toml',);
    if (!isPackageManifest) return;
    if ((!isPackageDeclaration) && (!isCrateDeclaration)) return;
    manifests.push({
      path,
      text,
    },);
  },);
  return manifests;
}

/**
 The check state the fixture starts with, or the one a previous run wrote into its pretend files.

 @param options - the fixture options

 @param world - the fixture world

 @returns the recorded state, missing or unreadable as named

 @example
 ```ts
 checkStateOfFixture({ options, world, });
 ```
 */
export function checkStateOfFixture({
  options,
  world,
}: {
  readonly options: FixtureOptions;
  readonly world: FixtureWorld;
},): CheckState {
  /**
   State file text already written in the pretend repository.
   */
  const written = world.files
    .get(`${FIXTURE_REPOSITORY}/${FAILED_PACKAGES_PATH}`,);
  if (written !== undefined) return decodeCheckState(written,);
  if ((options.checkState === undefined) || (options.checkState === 'missing'))
    return { kind: 'missing', };
  if (options.checkState === 'unreadable')
    return {
      kind: 'unreadable',
      reason: 'the fixture wrote an unreadable state',
    };
  /**
   The state's own failed packages and last full Rust pass.
   */
  const {
    failedPackages,
    lastFullRustPassAt,
  } = options.checkState;
  return {
    kind: 'present',
    failedPackages: [...failedPackages,],
    lastFullRustPassAt,
  };
}

/**
 Replaces the fixture's recorded check state by its JSON text.

 @param world - the fixture world

 @param state - the state a run wrote

 @example
 ```ts
 writeFixtureCheckState({ world, state: { failedPackages: [], lastFullRustPassAt: nowIso, }, });
 ```
 */
export function writeFixtureCheckState({
  world,
  state,
}: {
  readonly world: FixtureWorld;
  readonly state: Parameters<CheckEffects['writeCheckState']>[0];
},): void {
  world.files
    .set(
    `${FIXTURE_REPOSITORY}/${FAILED_PACKAGES_PATH}`,
    `${JSON.stringify(
      {
        failedPackages: [...new Set(state.failedPackages,),].toSorted(),
        lastFullRustPassAt: state.lastFullRustPassAt,
      },
      undefined,
      2,
    )}\n`,
    );
}
