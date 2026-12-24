/**
 Turn what the detection decided into the jobs the publish workflow runs: which crates are uploaded and in which order,
 which binaries are built, and which GitHub releases are made. The workflow reads each list as a job matrix, so it holds
 one job of each kind, whatever the number of crates.

 Every decision a job's condition would have to repeat per crate is made here once, from the registry entry of the crate.

 @module
 */

import {
  archiveExtensionOfTargetMarker,
  gzipArchiveExtension,
  manifestFileName,
  publishStageCount,
  releaseTagSeparator,
  zipArchiveExtension,
} from './constants.ts';
import type {
  CrateRegistry,
  RegistryEntry,
} from './crate-registry.ts';
import type {
  GithubReleaseSettings,
  SmokeKind,
} from './crate-publish-settings.ts';
import type { PublishStateDetection, } from './detect-publish-state.ts';
import { CrateReleaseError, } from './error.ts';
import type { Lookup, } from './lookup.ts';

/**
 One crate's publish job: what it uploads to crates.io and whether the crate's release waits for it.
 */
export type PublishLeg = {
  readonly crate: string;
  readonly version: string;
  readonly directory: string;
  /**
   Whether this version goes to crates.io; a job of a version that does not uploads nothing.
   */
  readonly toCratesIo: boolean;
  readonly publishCache: string;
  readonly systemPackages: readonly string[];
  readonly locked: boolean;
  readonly waitsFor: readonly string[];
  /**
   Whether the job records that it passed, which the crate's release job then requires.
   */
  readonly recordsPass: boolean;
};

/**
 One binary archive: one crate on one target.
 */
export type BuildLeg = {
  readonly crate: string;
  readonly version: string;
  readonly directory: string;
  readonly bin: string;
  readonly target: string;
  readonly runner: string;
  /**
   Folder the archive holds, `<crate>-<version>-<target>`.
   */
  readonly stage: string;
  /**
   Name of the archive, which is the stage and the extension of its target.
   */
  readonly archive: string;
  readonly systemPackages: readonly string[];
  readonly lockedBuild: boolean;
  readonly muslCompiler: boolean;
  readonly checksStaticMusl: boolean;
  readonly checksNoVisualCppRuntime: boolean;
  readonly smoke: SmokeKind;
  readonly licenses: boolean;
  readonly readmeOptional: boolean;
};

/**
 One GitHub release: its tag, its words and the archives it holds.
 */
export type ReleaseLeg = {
  readonly crate: string;
  readonly version: string;
  readonly tag: string;
  readonly title: string;
  readonly notes: string;
  /**
   Every archive the release holds, in the order the checksums file lists them.
   */
  readonly archives: readonly string[];
  readonly checksumsFile: string;
  /**
   Whether the crate's publish job has to have passed in this run.
   */
  readonly requiresPublishPass: boolean;
  /**
   Speed check job that has to have passed; empty for none.
   */
  readonly speedCheck: string;
};

/**
 A crate held back because a crate it builds on could not be read.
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
   The publish jobs by stage: a crate of a later stage builds on a crate of an earlier one.
   */
  readonly publishStages: readonly (readonly PublishLeg[])[];
  readonly builds: readonly BuildLeg[];
  readonly releases: readonly ReleaseLeg[];
  readonly speedChecks: readonly string[];
  readonly held: readonly HeldCrate[];
  readonly failedTagLookups: readonly FailedTagLookup[];
  /**
   One line for each decision a reader of the log would otherwise have to reconstruct.
   */
  readonly notes: readonly string[];
};

/**
 The crates each crate of the registry builds on, directly or through another: a crate builds on every crate whose pin
 files list its manifest.

 @param registry - validated registry

 @returns the crates each crate builds on, keyed by crate name

 @throws CrateReleaseError when a crate builds on itself through others, because no upload order exists then

 @example
 ```ts
 crateDependencies(registry).get('monochromatic-file-enforcer-cli');
 ```
 */
export function crateDependencies(registry: CrateRegistry): ReadonlyMap<string, ReadonlySet<string>> {
  /**
   The crate each manifest path belongs to.
   */
  const crateOfManifest = new Map<string, string>([...registry].map(function manifest([crate, entry]) {
    return [
      `${entry.crateDirectory}/${manifestFileName}`,
      crate,
    ] as const;
  }));
  /**
   The crates each crate names itself.
   */
  const direct = new Map([...registry.keys()].map(function empty(crate) {
    return [
      crate,
      new Set<string>(),
    ] as const;
  }));
  for (const [dependency, entry] of registry) {
    for (const pinning of entry.pinFiles) {
      /**
       The crate of the registry that pins the dependency; a fuzz or bench manifest is none.
       */
      const dependent = crateOfManifest.get(pinning);
      if (dependent !== undefined)
        direct.get(dependent)
          ?.add(dependency);
    }
  }
  return new Map([...direct].map(function reached([crate, named]) {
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
    return [
      crate,
      seen,
    ] as const;
  }));
}

/**
 The stage of each uploading crate: one more than the deepest stage of the crates it builds on that this run also
 uploads, so a crate is packaged after crates.io holds what it needs.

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
  let pending = [...uploading];
  for (let stage = 1; pending.length > 0; stage += 1) {
    if (stage > publishStageCount)
      throw new CrateReleaseError(
        `The crates ${pending.join(', ')} build on a chain of more than ${String(publishStageCount)} crates uploaded in one run, and the publish workflow has ${String(publishStageCount)} publish jobs; add a publish job to .github/workflows/cargo-publish.yml and raise publishStageCount.`,
      );
    /**
     Crates whose dependencies of this run all sit in an earlier stage.
     */
    const ready = pending.filter(function isReady(crate) {
      return [...(dependencies.get(crate) ?? [])].every(function isSettled(dependency) {
        return !pending.includes(dependency);
      });
    });
    for (const crate of ready)
      stages.set(
        crate,
        stage,
      );
    pending = pending.filter(function isWaiting(crate) {
      return !ready.includes(crate);
    });
  }
  return stages;
}

/**
 The release notes: the subject, whether the version is on crates.io, the platforms and how to verify an archive.

 @param crate - crate name

 @param version - version released

 @param release - the crate's release settings

 @param toCratesIo - whether the version goes to crates.io

 @returns the notes of the release

 @example
 ```ts
 releaseNotes({ crate: 'a', version: '1.0.0', release, toCratesIo: true });
 ```
 */
function releaseNotes({
  crate,
  version,
  release,
  toCratesIo,
}: {
  readonly crate: string;
  readonly version: string;
  readonly release: GithubReleaseSettings;
  readonly toCratesIo: boolean;
}): string {
  /**
   The start of the notes, with the version filled in.
   */
  const subject = (release.notesSubject === '' ? `${crate} v{version}` : release.notesSubject)
    .replaceAll(
      '{version}',
      version,
    );
  /**
   Where the crate itself is, which a version labelled alpha or beta is not.
   */
  const registryNote = toCratesIo
    ? `crates.io: https://crates.io/crates/${crate}/${version}`
    : 'Not published to crates.io: a version labelled alpha or beta goes to GitHub releases only';
  /**
   The platform sentence and the space that follows it, or nothing.
   */
  const platforms = release.platforms === '' ? '' : `${release.platforms} `;
  return `${subject}. ${registryNote}. ${platforms}Verify an archive with sha256sum --check against the checksums file or with gh attestation verify.`;
}

/**
 The builds of one crate's release, one per target.

 @param crate - crate name

 @param version - version built

 @param entry - the crate's registry entry

 @param release - the crate's release settings

 @returns the build legs in the order the entry lists the targets

 @throws CrateReleaseError when the entry names no binary to build

 @example
 ```ts
 buildLegsOf({ crate: 'a', version: '1.0.0', entry, release });
 ```
 */
function buildLegsOf({
  crate,
  version,
  entry,
  release,
}: {
  readonly crate: string;
  readonly version: string;
  readonly entry: RegistryEntry;
  readonly release: GithubReleaseSettings;
}): readonly BuildLeg[] {
  /**
   The binary an archive holds.
   */
  const [bin] = entry.checkBins;
  if (bin === undefined)
    throw new CrateReleaseError(
      `The crate ${JSON.stringify(crate)} has a "githubRelease" and no "checkBins" naming the binary its archives hold.`,
    );
  return release.builds.map(function buildLeg({
    target,
    runner,
  }): BuildLeg {
    /**
     Folder the archive holds.
     */
    const stage = `${crate}-${version}-${target}`;
    return {
      crate,
      version,
      directory: entry.crateDirectory,
      bin,
      target,
      runner,
      stage,
      archive: `${stage}${target.includes(archiveExtensionOfTargetMarker) ? zipArchiveExtension : gzipArchiveExtension}`,
      systemPackages: entry.publishSettings.systemPackages,
      lockedBuild: release.lockedBuild,
      muslCompiler: release.muslCompiler,
      checksStaticMusl: release.checksStaticMusl,
      checksNoVisualCppRuntime: release.checksNoVisualCppRuntime,
      smoke: release.smoke,
      licenses: release.licenses,
      readmeOptional: release.readmeOptional,
    };
  });
}

/**
 The archives of a release in the order its checksums file lists them: by name, or the `.tar.gz` ones by name and then the
 `.zip` ones by name. Both are the orders the shell globs of the replaced steps gave.

 @param archives - archive names

 @param checksumsByName - whether one name order covers both kinds

 @returns the names in order

 @example
 ```ts
 checksumOrder({ archives: ['b.zip', 'a.tar.gz'], checksumsByName: true });
 ```
 */
export function checksumOrder({
  archives,
  checksumsByName,
}: {
  readonly archives: readonly string[];
  readonly checksumsByName: boolean;
}): readonly string[] {
  /**
   Every name in code point order, which is the order of a glob in the runner's `C.UTF-8` locale.
   */
  const byName = archives.toSorted();
  if (checksumsByName)
    return byName;
  return [
    ...byName.filter(function isGzip(name) {
      return !name.endsWith(zipArchiveExtension);
    }),
    ...byName.filter(function isZip(name) {
      return name.endsWith(zipArchiveExtension);
    }),
  ];
}

/**
 Plan every job of a run from the detection.

 @param registry - validated registry

 @param detection - what the detection decided for each crate

 @param dryRun - whether the run uploads, attests and releases nothing

 @param tagExists - whether a release tag exists already, or why that could not be told

 @returns the jobs the run does, with the reason for each thing it holds back

 @throws CrateReleaseError when no upload order exists or a chain is longer than the workflow's publish jobs

 @example
 ```ts
 await planPublish({ registry, detection, dryRun: true, tagExists });
 ```
 */
export async function planPublish({
  registry,
  detection,
  dryRun,
  tagExists,
}: {
  readonly registry: CrateRegistry;
  readonly detection: PublishStateDetection;
  readonly dryRun: boolean;
  readonly tagExists: (tag: string) => Promise<Lookup<boolean>>;
}): Promise<PublishPlan> {
  /**
   What each crate builds on.
   */
  const dependencies = crateDependencies(registry);
  /**
   Crates whose state could not be computed.
   */
  const failed = new Set(detection.failedCrates);
  /**
   The crates this run publishes or releases, with their entry and state.
   */
  const publishing = [...registry].flatMap(function selected([crate, entry]) {
    /**
     What the detection decided for this crate.
     */
    const state = detection.crates.get(crate);
    return (state?.shouldPublish === true)
      ? [{
        crate,
        entry,
        state,
      }]
      : [];
  });
  /**
   Crates that wait for a crate whose state nobody could read.
   */
  const held: HeldCrate[] = publishing.flatMap(function heldCrate({ crate }) {
    /**
     The unread crates this one builds on.
     */
    const unread = [...(dependencies.get(crate) ?? [])].filter(function isUnread(dependency) {
      return failed.has(dependency);
    });
    return unread.length === 0 ? [] : [{
      crate,
      unread,
    }];
  });
  /**
   Names of the held crates.
   */
  const heldNames = new Set(held.map(function nameOf({ crate }) {
    return crate;
  }));
  /**
   The stage of every crate this run uploads to crates.io.
   */
  const stages = publishStagesOf({
    uploading: publishing.filter(function uploads({
      crate,
      state,
    }) {
      return state.goesToCratesIo && (!heldNames.has(crate));
    })
      .map(function nameOf({ crate }) {
        return crate;
      }),
    dependencies,
  });
  /**
   Lines the log prints beside the crates' states.
   */
  const notes: string[] = [];
  /**
   Whether each releasing crate's archives are built, looked up one tag at a time.
   */
  const tagStates = await Array.fromAsync(
    publishing.filter(function releases({ entry }) {
      return entry.publishSettings.githubRelease?.skipWhenTagExists === true;
    }),
    async function lookUp({
      crate,
      state,
    }) {
      /**
       The tag this version's release takes.
       */
      const tag = `${crate}${releaseTagSeparator}${state.version}`;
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
  const failedTagLookups: FailedTagLookup[] = tagStates.flatMap(function failedLookup({
    crate,
    exists,
  }) {
    return exists.found ? [] : [{
      crate,
      reason: exists.reason,
    }];
  });
  /**
   Crates whose release tag exists already.
   */
  const tagged = new Set<string>();
  for (const { crate, tag, exists } of tagStates) {
    if (!exists.found)
      continue;
    if (exists.value) {
      tagged.add(crate);
      notes.push(`Tag ${tag} already exists; a real run skips the build and the release.`);
    }
    else
      notes.push(`Tag ${tag} does not exist yet.`);
  }
  /**
   Crates whose tag nobody could read.
   */
  const unreadTags = new Set(failedTagLookups.map(function nameOf({ crate }) {
    return crate;
  }));
  /**
   The publish jobs, each with its stage.
   */
  const publishLegs = publishing.flatMap(function publishLeg({
    crate,
    entry,
    state,
  }) {
    const { githubRelease } = entry.publishSettings;
    if (heldNames.has(crate) || ((!state.goesToCratesIo) && (githubRelease === undefined)))
      return [];
    if (!state.goesToCratesIo)
      notes.push(`${crate} ${state.version} ships binary archives only; its publish job uploads nothing to crates.io.`);
    /**
     The job's facts.
     */
    const leg: PublishLeg = {
      crate,
      version: state.version,
      directory: entry.crateDirectory,
      toCratesIo: state.goesToCratesIo,
      publishCache: entry.publishSettings.publishCache,
      systemPackages: entry.publishSettings.systemPackages,
      locked: entry.publishSettings.lockedPublish,
      waitsFor: entry.publishSettings.publishWaitsFor,
      recordsPass: githubRelease?.waitsForPublish === true,
    };
    return [{
      stage: stages.get(crate) ?? 1,
      leg,
    }];
  });
  /**
   Crates that have a release to build: the tag is free, or the run is a rehearsal.
   */
  const building = publishing.flatMap(function releasing({
    crate,
    entry,
    state,
  }) {
    const { githubRelease } = entry.publishSettings;
    if ((githubRelease === undefined) || unreadTags.has(crate) || (tagged.has(crate) && (!dryRun)))
      return [];
    return [{
      crate,
      entry,
      state,
      release: githubRelease,
      builds: buildLegsOf({
        crate,
        version: state.version,
        entry,
        release: githubRelease,
      }),
    }];
  });
  /**
   The GitHub releases, none in a rehearsal.
   */
  const releases = (dryRun ? [] : building)
    .filter(function isNotHeld({ crate }) {
      return !heldNames.has(crate);
    })
    .map(function releaseLeg({
      crate,
      state,
      release,
      builds,
    }): ReleaseLeg {
      /**
       Word the title starts with.
       */
      const titleName = release.title === '' ? (builds[0]?.bin ?? crate) : release.title;
      return {
        crate,
        version: state.version,
        tag: `${crate}${releaseTagSeparator}${state.version}`,
        title: `${titleName} v${state.version}`,
        notes: releaseNotes({
          crate,
          version: state.version,
          release,
          toCratesIo: state.goesToCratesIo,
        }),
        archives: checksumOrder({
          archives: builds.map(function archiveOf({ archive }) {
            return archive;
          }),
          checksumsByName: release.checksumsByName,
        }),
        checksumsFile: `${crate}-${state.version}-sha256sums.txt`,
        requiresPublishPass: release.waitsForPublish,
        speedCheck: release.speedCheck,
      };
    });
  return {
    publishStages: Array.from(
      { length: publishStageCount },
      function stageLegs(_unused, index) {
        return publishLegs.filter(function inStage({ stage }) {
          return stage === (index + 1);
        })
          .map(function legOf({ leg }) {
            return leg;
          });
      },
    ),
    builds: building.flatMap(function buildsOf({ builds }) {
      return builds;
    }),
    releases,
    speedChecks: [...new Set(publishing.flatMap(function speedCheckOf({ entry }) {
      const speedCheck = entry.publishSettings.githubRelease?.speedCheck ?? '';
      return speedCheck === '' ? [] : [speedCheck];
    }))],
    held,
    failedTagLookups,
    notes,
  };
}
