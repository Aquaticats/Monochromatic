/**
 Turn what the detection decided into the jobs the publish workflow runs: which crates are tested, which are uploaded and
 in which order, which binaries are built, and which GitHub releases are made. The workflow reads each list as a job
 matrix, so it holds one job of each kind, whatever the number of crates.

 Every decision a job's condition would have to repeat per crate is made here once, from the registry entry of the crate.

 @module
 */

import { publishStageCount, } from './constants.ts';
import type { GithubReleaseSettings, } from './crate-publish-settings.ts';
import type { CrateRegistry, } from './crate-registry.ts';
import type { PublishStateDetection, } from './detect-publish-state.ts';
import type { Lookup, } from './lookup.ts';
import type { RepositoryReleaseFiles, } from './repository-release-files.ts';
import { releaseRunsCargoCheck, } from './release-steps.ts';
import {
  type BuildLeg,
  buildLegsOf,
  type PublishingCrate,
  type PublishLeg,
  publishLegOf,
  type ReleaseLeg,
  releaseLegOf,
  releaseTag,
  type TestLeg,
  testLegsOf,
} from './publish-legs.ts';
import {
  crateDependencies,
  publishStagesOf,
} from './publish-order.ts';

export { checksumOrder, } from './checksum-order.ts';
export {
  type BuildLeg,
  type PublishLeg,
  type ReleaseLeg,
  type TestLeg,
} from './publish-legs.ts';
export {
  crateDependencies,
  publishStagesOf,
} from './publish-order.ts';

/**
 A crate held back because the state of a crate it builds on could not be computed.
 */
export type HeldCrate = {
  readonly crate: string;
  readonly unread: readonly string[];
};

/**
 A crate whose release tag could not be looked up, so nothing is built or released for it.
 */
export type FailedTagLookup = {
  readonly crate: string;
  readonly reason: string;
};

/**
 Everything the jobs of one run do.
 */
export type PublishPlan = {
  /**
   The test jobs: one for every crate with a publish job, except an alpha whose entry does not say its alphas need
   their tests, and a crate the registry says the workflow does not test.
   */
  readonly tests: readonly TestLeg[];
  /**
   The publish jobs that wait for the test jobs, by stage: a crate of a later stage builds on a crate of an earlier one.
   */
  readonly publishStages: readonly (readonly PublishLeg[])[];
  /**
   The publish jobs of alphas, which wait for no test job. An alpha uploads nothing to crates.io, so it needs no stage.
   */
  readonly alphaPublishes: readonly PublishLeg[];
  readonly builds: readonly BuildLeg[];
  /**
   The GitHub releases that wait for the test and publish jobs.
   */
  readonly releases: readonly ReleaseLeg[];
  /**
   The GitHub releases of alphas, which wait for no test job.
   */
  readonly alphaReleases: readonly ReleaseLeg[];
  /**
   The GitHub releases of alphas whose entry says their alphas need the tests of this run, which wait for the test
   job. They have a job of their own, so the release of another alpha of the same push waits for no test job.
   */
  readonly testedAlphaReleases: readonly ReleaseLeg[];
  readonly speedChecks: readonly string[];
  readonly held: readonly HeldCrate[];
  readonly failedTagLookups: readonly FailedTagLookup[];
  /**
   One line for each decision a reader of the log would otherwise have to reconstruct.
   */
  readonly notes: readonly string[];
};

/**
 One crate with a release to build.
 */
type Building = {
  readonly publishing: PublishingCrate;
  readonly release: GithubReleaseSettings;
  readonly builds: readonly BuildLeg[];
};

/**
 What the tag lookup of one crate found.
 */
type TagState = {
  readonly crate: string;
  readonly tag: string;
  readonly exists: Lookup<boolean>;
};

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
function publishingCrates({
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
function heldCrates({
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

/**
 Plan every job of a run from the detection.

 @param registry - validated registry

 @param detection - what the detection decided for each crate

 @param dryRun - whether the run uploads, attests and releases nothing

 @param tagExists - whether a release tag exists already, or why that could not be told

 @param repositoryFiles - repository snapshot whose pin files name each dependency

 @returns the jobs the run does, with the reason for each thing it holds back

 @throws CrateReleaseError when no upload order exists or a chain is longer than the workflow's publish jobs

 @example
 ```ts
 await planPublish({ registry, detection, dryRun: true, tagExists, repositoryFiles });
 ```
 */
export async function planPublish({
  registry,
  detection,
  dryRun,
  tagExists,
  repositoryFiles,
}: {
  readonly registry: CrateRegistry;
  readonly detection: PublishStateDetection;
  readonly dryRun: boolean;
  readonly tagExists: (tag: string) => Promise<Lookup<boolean>>;
  readonly repositoryFiles: RepositoryReleaseFiles;
}): Promise<PublishPlan> {
  /**
   What each crate builds on.
   */
  const dependencies = crateDependencies({
    registry,
    repositoryFiles
  });
  /**
   The crates this run publishes or releases.
   */
  const publishing = publishingCrates({
    registry,
    detection,
  });
  /**
   Crates that wait for a crate whose state nobody could read.
   */
  const held = heldCrates({
    publishing,
    dependencies,
    failed: detection.failedCrates,
  });
  /**
   Names of the held crates.
   */
  const heldNames = new Set(held.map(function nameOfHeld({ crate }) {
    return crate;
  }));
  /**
   The publish jobs: every crate that uploads or releases something and is not held.
   */
  const jobs = publishing.filter(function hasJob({
    crate,
    entry,
    state,
  }: PublishingCrate) {
    return (!heldNames.has(crate))
      && (state.goesToCratesIo || (entry.publishSettings
        .githubRelease
        !== undefined));
  });
  /**
   The stage of every crate this run uploads to crates.io.
   */
  const stages = publishStagesOf({
    uploading: jobs.filter(function uploads({ state }: PublishingCrate) {
      return state.goesToCratesIo;
    })
      .map(function nameOfUpload({ crate }) {
        return crate;
      }),
    dependencies,
  });
  /**
   Whether the tag of each crate that skips a released version exists, looked up one tag at a time.
   */
  const tagStates: readonly TagState[] = await Array.fromAsync(
    publishing.filter(function skipsTagged({ entry }: PublishingCrate) {
      return entry.publishSettings
        .githubRelease
        ?.skipWhenTagExists
        === true;
    }),
    async function lookUp({
      crate,
      state,
    }: PublishingCrate) {
      /**
       The tag this version's release takes.
       */
      const tag = releaseTag({
        crate,
        version: state.version,
      });
      return {
        crate,
        tag,
        exists: await tagExists(tag),
      };
    },
  );
  /**
   Crates whose tag could not be looked up.
   */
  const failedTagLookups = tagStates.flatMap(function failedLookup({
    crate,
    exists,
  }: TagState) {
    return exists.found ? [] : [{
      crate,
      reason: exists.reason,
    }];
  });
  /**
   Lines the log prints beside the crates' states.
   */
  const notes: string[] = [];
  /**
   Crates whose release tag exists already.
   */
  const tagged = new Set<string>();
  /**
   Crates whose tag nobody could read.
   */
  const unreadTags = new Set<string>();
  for (const {
    crate,
    tag,
    exists,
  } of tagStates) {
    if (!exists.found) {
      unreadTags.add(crate);
      continue;
    }
    if (exists.value)
      tagged.add(crate);
    notes.push(exists.value ? `Tag ${tag} already exists; a real run skips the build and the release.` : `Tag ${tag} does not exist yet.`);
  }
  for (const {
    crate,
    entry: { publishSettings },
    state: { version },
  } of jobs) {
    if ((publishSettings.notTestedBecause !== '') && releaseRunsCargoCheck(version))
      notes.push(`${crate} is published NOT TESTED by this run: ${publishSettings.notTestedBecause}`);
  }
  for (const {
    crate,
    state,
  } of jobs) {
    if (!state.goesToCratesIo)
      notes.push(`${crate} ${state.version} goes to its GitHub release only; its publish job uploads nothing to crates.io.`);
  }
  /**
   Crates that have a release to build: the tag is free, or the run is a rehearsal.
   */
  const building: readonly Building[] = publishing.flatMap(function releasing(one: PublishingCrate) {
    /**
     The crate's release settings, absent for a crate without a release.
     */
    const release = one.entry
      .publishSettings
      .githubRelease;
    /**
     The crate's name.
     */
    const { crate } = one;
    if ((release === undefined)
      || unreadTags.has(crate)
      || (tagged.has(crate) && (!dryRun)))
      return [];
    return [{
      publishing: one,
      release,
      builds: buildLegsOf({
        publishing: one,
        release,
      }),
    }];
  });
  /**
   Every publish job, of an alpha and of any other version.
   */
  const publishLegs = jobs.map(function jobOf(one) {
    return publishLegOf(one);
  });
  /**
   Every release of this run; a rehearsal releases nothing.
   */
  const releaseLegs = (dryRun ? [] : building).filter(function isNotHeld({ publishing: one }: Building) {
    return !heldNames.has(one.crate);
  })
    .map(function releaseOf(built: Building) {
      return releaseLegOf(built);
    });
  return {
    // A crate of a later stage is tested with the others: its tests read the crates it builds on from this checkout, not
    // from crates.io.
    tests: jobs.flatMap(function testsOf(one) {
      return testLegsOf(one);
    }),
    publishStages: Array.from(
      { length: publishStageCount },
      function stageLegs(
        _unused,
        index,
      ) {
        return publishLegs.filter(function waitsInStage({
          crate,
          alpha,
        }) {
          return (!alpha) && ((stages.get(crate) ?? 1) === (index + 1));
        });
      },
    ),
    alphaPublishes: publishLegs.filter(function isAlpha({ alpha }) {
      return alpha;
    }),
    builds: building.flatMap(function buildsOf({ builds }: Building) {
      return builds;
    }),
    releases: releaseLegs.filter(function waitsForTests({ alpha }) {
      return !alpha;
    }),
    alphaReleases: releaseLegs.filter(function isUntestedAlpha({
      alpha,
      requiresTestPass,
    }) {
      return alpha && (!requiresTestPass);
    }),
    testedAlphaReleases: releaseLegs.filter(function isTestedAlpha({
      alpha,
      requiresTestPass,
    }) {
      return alpha && requiresTestPass;
    }),
    speedChecks: [...new Set(publishing.flatMap(function speedCheckOf({ entry }: PublishingCrate) {
      /**
       The speed check the crate's release waits for, empty for none.
       */
      const speedCheck = entry.publishSettings
        .githubRelease
        ?.speedCheck
        ?? '';
      return speedCheck === '' ? [] : [speedCheck];
    }))],
    held,
    failedTagLookups,
    notes,
  };
}
