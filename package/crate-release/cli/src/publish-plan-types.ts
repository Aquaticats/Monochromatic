/**
 The jobs one publish run does, as the detect job plans them.

 @module
 */

import type {
  BuildLeg,
  PublishLeg,
  ReleaseLeg,
  TestLeg,
} from './publish-leg-types.ts';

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
   The speed jobs: one for every crate with a publish job that has a speed task and no speed check job of its own,
   alphas included.
   */
  readonly speedTests: readonly TestLeg[];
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
