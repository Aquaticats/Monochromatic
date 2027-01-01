/**
 The matrix entries the publish workflow's jobs take: the test and speed jobs, the publish jobs, the archives and the
 GitHub releases.

 @module
 */

import type { SmokeKind, } from './crate-publish-settings.ts';
import type { RegistryEntry, } from './crate-registry.ts';
import type { CratePublishState, } from './detect-publish-state.ts';

/**
 One crate's test or speed job: its matrix entry in the `test-crate` or `speed-crate` job of
 `.github/workflows/cargo-publish.yml`.
 */
export type TestLeg = {
  readonly crate: string;
  readonly version: string;
  readonly directory: string;
  /**
   The runner the job asks GitHub for: `ubuntu-latest` or the labels of the Namespace machine with the kept build cache.
   */
  readonly runner: string | readonly string[];
  /**
   Whether the job prepares the Namespace machine and its kept caches before it runs.
   */
  readonly namespaceMachine: boolean;
};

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
  /**
   Why the registry has no test job for the crate, empty when it has one and this job requires its record.
   */
  readonly notTestedBecause: string;
  /**
   Whether the version is an alpha, which has no test job and is published without a record, unless the entry's
   `alphasNeedTests` says its alphas need their tests.
   */
  readonly alpha: boolean;
  /**
   Whether the publish job requires the record that this crate's tests passed in this run.
   */
  readonly requiresTestPass: boolean;
  /**
   Whether the publish job requires the record that this crate's speed tests passed in this run.
   */
  readonly requiresSpeedPass: boolean;
};

/**
 One archive of a release: the binaries of one crate for one target, or the crate's source package.
 */
export type BuildLeg = {
  readonly crate: string;
  readonly version: string;
  readonly directory: string;
  /**
   Whether the archive is the crate's source package, for which nothing is compiled and no binary is run.
   */
  readonly sourcePackage: boolean;
  /**
   Every binary the archive holds, the entry's `checkBins` in their order. The first names the release's title and is
   the one the Git wrapper's own smoke check runs. A source package holds none.
   */
  readonly bins: readonly string[];
  readonly target: string;
  readonly runner: string;
  /**
   Folder the archive holds, `<crate>-<version>-<target>`, or `<crate>-<version>` in a source package.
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
   Whether this version goes to crates.io, where a run of a release branch makes the release only from the source
   crates.io holds.
   */
  readonly toCratesIo: boolean;
  /**
   Whether the crate's publish job has to have passed in this run.
   */
  readonly requiresPublishPass: boolean;
  /**
   Speed check job that has to have passed; empty for none.
   */
  readonly speedCheck: string;
  /**
   Why the registry has no test job for the crate, empty when it has one and this job requires its record.
   */
  readonly notTestedBecause: string;
  /**
   Whether the version is an alpha, which has no test job and is released without a record, unless the entry's
   `alphasNeedTests` says its alphas need their tests.
   */
  readonly alpha: boolean;
  /**
   Whether the release job requires the record that this crate's tests passed in this run.
   */
  readonly requiresTestPass: boolean;
  /**
   Whether the release job requires the record that this crate's speed tests passed in this run.
   */
  readonly requiresSpeedPass: boolean;
};

/**
 A crate this run publishes or releases, with its entry and what the detection decided.
 */
export type PublishingCrate = {
  readonly crate: string;
  readonly entry: RegistryEntry;
  readonly state: CratePublishState;
};
