/**
 The order in which a run uploads crates: a crate after every crate it builds on that the same run uploads, so
 `cargo package` finds on crates.io what the packaged crate requires.

 @module
 */

import {
  manifestFileName,
  publishStageCount,
} from './constants.ts';
import type { CrateRegistry, } from './crate-registry.ts';
import { CrateReleaseError, } from './error.ts';
import type { RepositoryReleaseFiles, } from './repository-release-files.ts';

/**
 The crates each crate of the registry builds on, directly or through another: a crate builds on every crate whose pin
 files list its manifest.

 @param registry - validated registry

 @param repositoryFiles - repository snapshot whose pin files name each dependency

 @returns the crates each crate builds on, keyed by crate name

 @throws CrateReleaseError when a crate builds on itself through others, because no upload order exists then

 @example
 ```ts
 crateDependencies({ registry, repositoryFiles }).get('monochromatic-file-enforcer-cli');
 ```
 */
export function crateDependencies({
  registry,
  repositoryFiles,
}: {
  readonly registry: CrateRegistry;
  readonly repositoryFiles: RepositoryReleaseFiles;
}): ReadonlyMap<string, ReadonlySet<string>> {
  /**
   The crate each manifest path belongs to.
   */
  const crateOfManifest = new Map<string, string>();
  /**
   The crates each crate names itself.
   */
  const direct = new Map<string, Set<string>>();
  for (const [crate, entry] of registry) {
    crateOfManifest.set(
      `${entry.crateDirectory}/${manifestFileName}`,
      crate,
    );
    direct.set(
      crate,
      new Set<string>(),
    );
  }
  for (const [dependency, entry] of registry) {
    /**
     Manifests that pin the dependency at the version it holds now.
     */
    const { pinFiles } = repositoryFiles.filesOf({
      crateName: dependency,
      crateDirectory: entry.crateDirectory
    });
    for (const pinning of pinFiles) {
      /**
       The crate of the registry that pins the dependency; a fuzz or bench manifest is none.
       */
      const dependent = crateOfManifest.get(pinning);
      if (dependent !== undefined)
        direct.get(dependent)
          ?.add(dependency);
    }
  }
  /**
   Every crate each crate reaches.
   */
  const reachedByCrate = new Map<string, ReadonlySet<string>>();
  for (const [crate, named] of direct) {
    /**
     Every crate reached from this one so far.
     */
    const seen = new Set<string>();
    /**
     Crates whose own dependencies are still to be followed.
     */
    const waiting = [...named];
    for (let next = waiting.pop(); next !== undefined; next = waiting.pop()) {
      if (next === crate)
        throw new CrateReleaseError(
          `The crate ${JSON.stringify(crate)} builds on itself through the pin files of the registry, so no upload order exists.`,
        );
      if (seen.has(next))
        continue;
      seen.add(next);
      waiting.push(...(direct.get(next) ?? []));
    }
    reachedByCrate.set(
      crate,
      seen,
    );
  }
  return reachedByCrate;
}

/**
 Whether nothing a crate builds on still waits for its stage.

 @param crate - crate under test

 @param dependencies - what each crate builds on

 @param pending - crates of the run still without a stage

 @returns true when the crate can take the next stage

 @example
 ```ts
 isReady({ crate: 'a', dependencies: new Map(), pending: new Set(['a']) });
 ```
 */
function isReady({
  crate,
  dependencies,
  pending,
}: {
  readonly crate: string;
  readonly dependencies: ReadonlyMap<string, ReadonlySet<string>>;
  readonly pending: ReadonlySet<string>;
}): boolean {
  return [...(dependencies.get(crate) ?? [])].every(function isSettled(dependency) {
    return !pending.has(dependency);
  });
}

/**
 The stage of each uploading crate: one more than the deepest stage of the crates it builds on that this run also
 uploads.

 @param uploading - crates this run uploads to crates.io

 @param dependencies - what each crate builds on

 @returns the stage of each uploading crate, counted from one

 @throws CrateReleaseError when a chain is longer than the workflow has publish jobs

 @example
 ```ts
 publishStagesOf({ uploading: ['monochromatic-jsonc-edit'], dependencies });
 ```
 */
export function publishStagesOf({
  uploading,
  dependencies,
}: {
  readonly uploading: readonly string[];
  readonly dependencies: ReadonlyMap<string, ReadonlySet<string>>;
}): ReadonlyMap<string, number> {
  /**
   The stage of each crate settled so far.
   */
  const stages = new Map<string, number>();
  /**
   Crates of this run still without a stage.
   */
  const pending = new Set(uploading);
  for (let stage = 1; pending.size > 0; stage += 1) {
    if (stage > publishStageCount)
      throw new CrateReleaseError(
        `The crates ${[...pending].join(', ')} build on a chain of more than ${String(publishStageCount)} crates uploaded in one run, and the publish workflow has ${String(publishStageCount)} publish jobs; add a publish job to .github/workflows/cargo-publish.yml and raise publishStageCount.`,
      );
    /**
     Crates whose dependencies of this run all sit in an earlier stage.
     */
    const ready: string[] = [];
    for (const crate of pending) {
      if (isReady({
        crate,
        dependencies,
        pending,
      }))
        ready.push(crate);
    }
    for (const crate of ready) {
      stages.set(
        crate,
        stage,
      );
      pending.delete(crate);
    }
  }
  return stages;
}
