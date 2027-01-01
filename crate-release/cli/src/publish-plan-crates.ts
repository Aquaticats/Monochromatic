/**
 The crates a publish run acts on, chosen from what the detection decided and the dependency graph.

 @module
 */

import type { CrateRegistry, } from './crate-registry.ts';
import type { PublishStateDetection, } from './detect-publish-state.ts';
import type { PublishingCrate, } from './publish-leg-types.ts';
import type { HeldCrate, } from './publish-plan-types.ts';

/**
 The crates this run publishes or releases, in registry order.

 @param registry - validated registry

 @param detection - what the detection decided

 @returns each such crate with its entry and state

 @example
 ```ts
 publishingCrates({ registry, detection });
 ```
 */
export function publishingCrates({
  registry,
  detection,
}: {
  readonly registry: CrateRegistry;
  readonly detection: PublishStateDetection;
}): readonly PublishingCrate[] {
  /**
   The crates gathered so far.
   */
  const publishing: PublishingCrate[] = [];
  for (const [crate, entry] of registry) {
    /**
     What the detection decided for this crate.
     */
    const state = detection.crates
      .get(crate);
    if (state?.shouldPublish === true)
      publishing.push({
        crate,
        entry,
        state,
      });
  }
  return publishing;
}

/**
 The crates whose entry holds them back when a crate they build on could not be read.

 @param publishing - the crates of the run

 @param dependencies - what each crate builds on

 @param failed - crates whose state could not be computed

 @returns the held crates with the unread crates each builds on

 @example
 ```ts
 heldCrates({ publishing: [], dependencies: new Map(), failed: [] });
 ```
 */
export function heldCrates({
  publishing,
  dependencies,
  failed,
}: {
  readonly publishing: readonly PublishingCrate[];
  readonly dependencies: ReadonlyMap<string, ReadonlySet<string>>;
  readonly failed: readonly string[];
}): readonly HeldCrate[] {
  return publishing.flatMap(function heldCrate({
    crate,
    entry,
  }: PublishingCrate) {
    if (!entry.publishSettings
      .heldWhenADependencyStateFails)
      return [];
    /**
     The unread crates this one builds on.
     */
    const unread = [...(dependencies.get(crate) ?? [])].filter(function isUnread(dependency) {
      return failed.includes(dependency);
    });
    return unread.length === 0 ? [] : [{
      crate,
      unread,
    }];
  });
}
