/**
 The matrix entries of one crate: its test job, its publish job, the build of each of its archives, and its GitHub
 release.

 @module
 */

import { checksumOrder, } from './checksum-order.ts';
import {
  archiveExtensionOfTargetMarker,
  gzipArchiveExtension,
  releaseTagSeparator,
  sourcePackageExtension,
  sourcePackageRunner,
  sourcePackageTarget,
  zipArchiveExtension,
} from './constants.ts';
import type { GithubReleaseSettings, } from './crate-publish-settings.ts';
import { CrateReleaseError, } from './error.ts';
import type {
  BuildLeg,
  PublishingCrate,
  PublishLeg,
  ReleaseLeg,
  TestLeg,
} from './publish-leg-types.ts';
import { releaseRunsCargoCheck, } from './release-steps.ts';
import {
  githubTestRunner,
  namespaceTestRunnerLabels,
} from './test-runner-labels.ts';

export type {
  BuildLeg,
  PublishingCrate,
  PublishLeg,
  ReleaseLeg,
  TestLeg,
} from './publish-leg-types.ts';

/**
 The tag a version of a crate is released under.

 @param crate - crate name

 @param version - version

 @returns `<crate>-v<version>`

 @example
 ```ts
 releaseTag({ crate: 'a', version: '1.0.0' });
 ```
 */
export function releaseTag({
  crate,
  version,
}: {
  readonly crate: string;
  readonly version: string;
}): string {
  return `${crate}${releaseTagSeparator}${version}`;
}

/**
 Whether a version is published without its tests in this run: an alpha waits for no extra work. The release command
 decides its own extra work for alphas with the same function, so the run never reads a version a second time.

 @param version - version

 @returns true for an alpha alone

 @example
 ```ts
 isPublishedUntested('1.0.0-alpha.1');
 ```
 */
function isPublishedUntested(version: string): boolean {
  return !releaseRunsCargoCheck(version);
}

/**
 The matrix entry shared by the test and speed jobs of one crate.

 @param crate - crate name

 @param entry - the crate's registry entry

 @param state - what the detection decided for it

 @returns the job's facts
 */
function legOf({
  crate,
  entry,
  state,
}: PublishingCrate): TestLeg {
  /**
   What the entry says of publishing.
   */
  const settings = entry.publishSettings;
  return {
    crate,
    version: state.version,
    directory: entry.crateDirectory,
    runner: settings.testsOnNamespaceMachine ? namespaceTestRunnerLabels : githubTestRunner,
    namespaceMachine: settings.testsOnNamespaceMachine,
  };
}

/**
 The test job of one crate, none for an alpha of a crate whose entry does not say its alphas need their tests, and none
 for a crate the registry says the workflow does not test.

 @param crate - crate name

 @param entry - the crate's registry entry

 @param state - what the detection decided for it

 @returns the job's facts, alone in a list, or no job

 @example
 ```ts
 testLegsOf({ crate, entry, state });
 ```
 */
export function testLegsOf({
  crate,
  entry,
  state,
}: PublishingCrate): readonly TestLeg[] {
  /**
   What the entry says of publishing.
   */
  const settings = entry.publishSettings;
  /**
   Whether the version is an alpha, which is tested only where the entry says its alphas need their tests.
   */
  const alpha = isPublishedUntested(state.version);
  if ((alpha && (!settings.alphasNeedTests)) || (settings.notTestedBecause !== ''))
    return [];
  return [legOf({
    crate,
    entry,
    state,
  },),];
}

/**
 The speed job of one crate, none for a crate without a speed task or one whose own speed check job covers its speed
 tasks.

 @param crate - crate name

 @param entry - the crate's registry entry

 @param state - what the detection decided for it

 @param requiresSpeedPass - whether the crate has a speed task and no speedCheck job of its own

 @returns the job's facts, alone in a list, or no job

 @example
 ```ts
 speedTestLegsOf({ crate, entry, state, requiresSpeedPass: true });
 ```
 */
export function speedTestLegsOf({
  crate,
  entry,
  state,
  requiresSpeedPass,
}: PublishingCrate & { readonly requiresSpeedPass: boolean; }): readonly TestLeg[] {
  return requiresSpeedPass ? [legOf({
    crate,
    entry,
    state,
  },),] : [];
}

/**
 The publish job of one crate.

 @param crate - crate name

 @param entry - the crate's registry entry

 @param state - what the detection decided for it

 @returns the job's facts

 @example
 ```ts
 publishLegOf({ crate, entry, state });
 ```
 */
export function publishLegOf({
  crate,
  entry,
  state,
  requiresSpeedPass = false,
}: PublishingCrate & { readonly requiresSpeedPass?: boolean; }): PublishLeg {
  /**
   What the entry says of publishing.
   */
  const settings = entry.publishSettings;
  return {
    crate,
    version: state.version,
    directory: entry.crateDirectory,
    toCratesIo: state.goesToCratesIo,
    publishCache: settings.publishCache,
    systemPackages: settings.systemPackages,
    locked: settings.lockedPublish,
    waitsFor: settings.publishWaitsFor,
    recordsPass: settings.githubRelease
      ?.waitsForPublish
      === true,
    notTestedBecause: settings.notTestedBecause,
    alpha: isPublishedUntested(state.version),
    requiresTestPass: !isPublishedUntested(state.version),
    requiresSpeedPass,
  };
}

/**
 The build of a crate's source package, none for a release that holds only binaries.

 @param publishing - the crate, its entry and its state

 @param release - the crate's release settings

 @returns the build leg, alone in a list, or no leg

 @example
 ```ts
 sourcePackageLegsOf({ publishing: { crate, entry, state }, release });
 ```
 */
function sourcePackageLegsOf({
  publishing,
  release,
}: {
  readonly publishing: PublishingCrate;
  readonly release: GithubReleaseSettings;
}): readonly BuildLeg[] {
  if (!release.sourcePackage)
    return [];
  /**
   The crate, its entry and its state.
   */
  const {
    crate,
    entry,
    state: { version },
  } = publishing;
  /**
   Folder the package holds, as cargo names it.
   */
  const stage = `${crate}-${version}`;
  return [{
    crate,
    version,
    directory: entry.crateDirectory,
    sourcePackage: true,
    bins: [],
    target: sourcePackageTarget,
    runner: sourcePackageRunner,
    stage,
    archive: `${stage}${sourcePackageExtension}`,
    // Nothing is compiled, so nothing the crate links against is needed.
    systemPackages: [],
    lockedBuild: release.lockedBuild,
    muslCompiler: false,
    checksStaticMusl: false,
    checksNoVisualCppRuntime: false,
    smoke: release.smoke,
    licenses: release.licenses,
    readmeOptional: release.readmeOptional,
  }];
}

/**
 The builds of one crate's release, one per target and one for its source package.

 @param publishing - the crate, its entry and its state

 @param release - the crate's release settings

 @returns the build legs in the order the entry lists the targets, the source package last

 @throws CrateReleaseError when the entry names a target and no binary to build

 @example
 ```ts
 buildLegsOf({ publishing: { crate, entry, state }, release });
 ```
 */
export function buildLegsOf({
  publishing,
  release,
}: {
  readonly publishing: PublishingCrate;
  readonly release: GithubReleaseSettings;
}): readonly BuildLeg[] {
  /**
   The crate, its entry and its state.
   */
  const {
    crate,
    entry,
    state,
  } = publishing;
  /**
   The binaries every archive holds.
   */
  const bins = entry.checkBins;
  if ((bins.length === 0) && (release.builds
    .length
    > 0))
    throw new CrateReleaseError(
      `The crate ${JSON.stringify(crate)} has "builds" in its "githubRelease" and no "checkBins" naming the binaries its archives hold.`,
    );
  /**
   The version every archive is named with.
   */
  const { version } = state;
  /**
   The archives of the binaries.
   */
  const binaryLegs = release.builds
    .map(function buildLeg({
      target,
      runner,
    }): BuildLeg {
      /**
       Folder the archive holds.
       */
      const stage = `${crate}-${version}-${target}`;
      /**
       The kind of archive the target's users unpack.
       */
      const extension = target.includes(archiveExtensionOfTargetMarker) ? zipArchiveExtension : gzipArchiveExtension;
      return {
        crate,
        version,
        directory: entry.crateDirectory,
        sourcePackage: false,
        bins,
        target,
        runner,
        stage,
        archive: `${stage}${extension}`,
        systemPackages: entry.publishSettings
          .systemPackages,
        lockedBuild: release.lockedBuild,
        muslCompiler: release.muslCompiler,
        checksStaticMusl: release.checksStaticMusl,
        checksNoVisualCppRuntime: release.checksNoVisualCppRuntime,
        smoke: release.smoke,
        licenses: release.licenses,
        readmeOptional: release.readmeOptional,
      };
    });
  return [
    ...binaryLegs,
    ...sourcePackageLegsOf({
      publishing,
      release,
    }),
  ];
}

/**
 The release notes: the subject, whether the version is on crates.io, the platforms, how to take a source package and how
 to verify an archive.

 @param publishing - the crate, its entry and its state

 @param release - the crate's release settings

 @returns the notes of the release

 @example
 ```ts
 releaseNotes({ publishing: { crate, entry, state }, release });
 ```
 */
function releaseNotes({
  publishing,
  release,
}: {
  readonly publishing: PublishingCrate;
  readonly release: GithubReleaseSettings;
}): string {
  /**
   The crate and its state.
   */
  const {
    crate,
    state,
  } = publishing;
  /**
   The version released.
   */
  const { version } = state;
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
  const registryNote = state.goesToCratesIo
    ? `crates.io: https://crates.io/crates/${crate}/${version}`
    : 'Not published to crates.io: a version labelled alpha or beta goes to GitHub releases only';
  /**
   The platform sentence and the space that follows it, or nothing.
   */
  const platforms = release.platforms === '' ? '' : `${release.platforms} `;
  /**
   How a project outside this repository takes the source package, and the space that follows, or nothing.
   */
  const sourceNote = release.sourcePackage
    ? `${crate}-${version}${sourcePackageExtension} is the source package: unpack it with tar --extract --gzip --file and name its folder as a path dependency. `
    : '';
  return `${subject}. ${registryNote}. ${platforms}${sourceNote}Verify an archive with sha256sum --check against the checksums file or with gh attestation verify.`;
}

/**
 The GitHub release of one crate.

 @param publishing - the crate, its entry and its state

 @param release - the crate's release settings

 @param builds - the builds whose archives the release holds

 @returns the release's facts

 @example
 ```ts
 releaseLegOf({ publishing: { crate, entry, state }, release, builds });
 ```
 */
export function releaseLegOf({
  publishing,
  release,
  builds,
  requiresSpeedPass = false,
}: {
  readonly publishing: PublishingCrate;
  readonly release: GithubReleaseSettings;
  readonly builds: readonly BuildLeg[];
  readonly requiresSpeedPass?: boolean;
}): ReleaseLeg {
  /**
   The crate and its version.
   */
  const {
    crate,
    state: { version },
  } = publishing;
  /**
   Word the title starts with.
   */
  const titleName = release.title === '' ? (builds[0]
    ?.bins[0]
    ?? crate) : release.title;
  return {
    crate,
    version,
    tag: releaseTag({
      crate,
      version,
    }),
    title: `${titleName} v${version}`,
    notes: releaseNotes({
      publishing,
      release,
    }),
    archives: checksumOrder({
      archives: builds.map(function archiveOf({ archive }) {
        return archive;
      }),
      checksumsByName: release.checksumsByName,
    }),
    checksumsFile: `${crate}-${version}-sha256sums.txt`,
    toCratesIo: publishing.state
      .goesToCratesIo,
    requiresPublishPass: release.waitsForPublish,
    speedCheck: release.speedCheck,
    notTestedBecause: publishing.entry
      .publishSettings
      .notTestedBecause,
    alpha: isPublishedUntested(version),
    // An alpha needs its test record only where the entry says its alphas need their tests.
    requiresTestPass: (!isPublishedUntested(version))
      || publishing.entry
        .publishSettings
        .alphasNeedTests,
    requiresSpeedPass,
  };
}
