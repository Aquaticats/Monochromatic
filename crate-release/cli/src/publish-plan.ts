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
  buildLegsOf,
  publishLegOf,
  releaseLegOf,
  releaseTag,
  speedTestLegsOf,
  testLegsOf,
} from './publish-legs.ts';
import type {
  BuildLeg,
  PublishingCrate,
} from './publish-leg-types.ts';
import type {
  FailedTagLookup,
  PublishPlan,
} from './publish-plan-types.ts';
import {
  heldCrates,
  publishingCrates,
} from './publish-plan-crates.ts';
import {
  crateDependencies,
  publishStagesOf,
} from './publish-order.ts';

export { checksumOrder, } from './checksum-order.ts';
export {
  crateDependencies,
  publishStagesOf,
} from './publish-order.ts';
export type {
  FailedTagLookup,
  HeldCrate,
  PublishPlan,
} from './publish-plan-types.ts';
export type {
  BuildLeg,
  PublishLeg,
  ReleaseLeg,
  TestLeg,
} from './publish-leg-types.ts';
export type { PublishingCrate, } from './publish-leg-types.ts';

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
   Whether each crate needs the record of a speed job of its own: it has a speed task and no speed check job of its
   own.
   */
  const speedPassEntries = await Array.fromAsync(
    jobs,
    async function speedPassOf(one): Promise<readonly [
      string,
      boolean,
    ]> {
      /**
       The crate's registry entry.
       */
      const { entry, } = one;
      /**
       The crate's package folder.
       */
      const { crateDirectory, } = entry;
      /**
       Speed tasks the crate's `BUILD` file declares.
       */
      const speedTasks = repositoryFiles.speedTasksOf === undefined
        ? []
        : await repositoryFiles.speedTasksOf({ crateDirectory, },);
      /**
       What the crate's registry entry says of publishing.
       */
      const settings = entry.publishSettings;
      /**
       Speed check job of its own, empty for none.
       */
      const release = settings.githubRelease;
      /**
       The speed check job that runs its speed tasks itself.
       */
      const speedCheck = release === undefined ? '' : release.speedCheck;
      return [
        one.crate,
        (speedTasks.length > 0) && (speedCheck === ''),
      ];
    },
  );
  /**
   Whether each crate needs the record of a speed job of its own, by crate name.
   */
  const requiresSpeedPassOf = new Map<string, boolean>(speedPassEntries,);
  /**
   Every publish job, of an alpha and of any other version.
   */
  const publishLegs = jobs.map(function jobOf(one) {
    return publishLegOf({
      ...one,
      requiresSpeedPass: requiresSpeedPassOf.get(one.crate,) ?? false,
    },);
  });
  /**
   Every release of this run; a rehearsal releases nothing.
   */
  const releaseLegs = (dryRun ? [] : building).filter(function isNotHeld({ publishing: one }: Building) {
    return !heldNames.has(one.crate);
  })
    .map(function releaseOf(built: Building) {
      /**
       The crate of this release.
       */
      const { publishing: crateToRelease, } = built;
      return releaseLegOf({
        ...built,
        requiresSpeedPass: requiresSpeedPassOf.get(crateToRelease.crate,) ?? false,
      },);
    });
  return {
    // A crate of a later stage is tested with the others: its tests read the crates it builds on from this checkout, not
    // from crates.io.
    tests: jobs.flatMap(function testsOf(one) {
      return testLegsOf(one);
    }),
    speedTests: jobs.flatMap(function speedTestsOf(one) {
      return speedTestLegsOf({
        ...one,
        requiresSpeedPass: requiresSpeedPassOf.get(one.crate,) ?? false,
      },);
    },),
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
