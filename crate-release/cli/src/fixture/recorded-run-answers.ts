/**
 Answers of `gh run view --json=createdAt,status,conclusion,jobs,workflowName` recorded from real runs of this
 repository, so the tests that decide what a run's own answer means read the shapes GitHub really prints instead of a
 guess.

 Each file is the exact text `gh` printed, prettified; the run it came from is named beside it, with the date of the
 recording, so the fixture can be recorded again when the API's shape changes. The workflow name of each fixture was
 captured on 2026-12-21, after the older runs were no longer readable through the API: `crate-release` from
 `gh run list --workflow=crate-release.yml --json=workflowName`, `cargo-publish` from
 `gh run view 50855231753 --json=workflowName`, and `Test Linux` from
 `gh run view 42952699825 --repo nodejs/node --json=workflowName`.

 The two release runs are the pair that showed the defect this package now guards: `42934268993` really failed, at a
 frozen `pnpm install`, and `42935168319` completed with success while a `gh run watch --exit-status` that was following
 it exited 1. The `cargo-publish` run is the one that built the archives and made the GitHub release of the version
 that release run dispatched.
 */

import cargoPublishRunJobWithoutMachine from './cargo-publish-run-job-without-machine.json' with { type: 'json' };
import cargoPublishRun52717816734 from './cargo-publish-run-52717816734.json' with { type: 'json' };
import cargoPublishRunPassed from './cargo-publish-run-passed.json' with { type: 'json' };
import cargoPublishRunReleaseFailedOnMissingArchive from './cargo-publish-run-release-failed-on-missing-archive.json' with { type: 'json' };
import cargoPublishRunReleaseFailedOnMissingArchiveAnnotations from './cargo-publish-run-release-failed-on-missing-archive-annotations.json' with { type: 'json' };
import jobWithoutMachineAnnotations from './job-without-machine-annotations.json' with { type: 'json' };
import releaseRunFailed from './release-run-failed.json' with { type: 'json' };
import releaseRunPassed from './release-run-passed.json' with { type: 'json' };
import runStillGoing from './run-still-going.json' with { type: 'json' };

/**
 `crate-release.yml` run `42935168319` of `monochromatic-git-policy-cli` 0.6.1-alpha.9: it completed with success at
 2026-11-11T01:00:32Z, and its `publish` job started the `cargo-publish` run below. Recorded 2026-11-11.
 */
export const recordedReleaseRunPassed: unknown = releaseRunPassed;

/**
 `crate-release.yml` run `42934268993` of the same release: it completed with failure at 2026-11-11T00:49:35Z, because
 the `release` job failed at its `Install Node, pnpm and the workspace dependencies` step. Recorded 2026-11-11.
 */
export const recordedReleaseRunFailed: unknown = releaseRunFailed;

/**
 `cargo-publish.yml` run `42935721432`, which the passing release run's `publish` job started: it completed with success
 after 57 jobs, three of them the archive build and publish of this crate, and the GitHub release appeared at
 2026-11-11T01:07:58Z. Recorded 2026-11-11.
 */
export const recordedCargoPublishRunPassed: unknown = cargoPublishRunPassed;

/**
 `cargo-publish.yml` run `52717816734` of `monochromatic-git-policy-cli` 0.6.1-alpha.153, while the release was out
 and merged to `main` and the long checks beside it still ran: its job list names `create-release-alpha-tested` and
 `merge-release` through their real GitHub jobs answer. Recorded 2026-12-30 with
 `gh run view 52717816734 --repo Aquaticats/Monochromatic --json=createdAt,status,conclusion,workflowName,headBranch,jobs`,
 without each job's steps and address, which the wait does not read.
 */
export const recordedCargoPublishRun52717816734: unknown = cargoPublishRun52717816734;

/**
 `cargo-publish.yml` run `51442259610`, attempt 1, asked with `--attempt 1` and `--json=...,attempt`: GitHub had no
 machine for the macOS build job, which was cancelled after fifteen minutes with no step, so the release job was skipped
 and the run completed with failure. Recorded 2026-12-23.
 */
export const recordedRunJobWithoutMachine: unknown = cargoPublishRunJobWithoutMachine;

/**
 Answer of `gh api repos/{owner}/{repo}/check-runs/158963612852/annotations`, the annotations of that job. Recorded
 2026-12-23.
 */
export const recordedJobWithoutMachineAnnotations: unknown = jobWithoutMachineAnnotations;

/**
 `cargo-publish.yml` run `52088047303`, attempt 1, asked with `--attempt 1` and
 `--json=jobs,conclusion,attempt,status,workflowName,createdAt`: GitHub had no machine for the macOS build job of
 `monochromatic-chromapm` 0.3.0-alpha.17, so the release job ran without its archive and failed, and the run completed
 with failure. Recorded 2026-12-27.
 */
export const recordedRunReleaseFailedOnMissingArchive: unknown = cargoPublishRunReleaseFailedOnMissingArchive;

/**
 Answers of `gh api repos/{owner}/{repo}/check-runs/<job>/annotations` for every job of run `52088047303`, attempt 1,
 keyed by the job's numeric identifier. Recorded 2026-12-27.
 */
export const recordedReleaseFailedOnMissingArchiveAnnotations: unknown =
  cargoPublishRunReleaseFailedOnMissingArchiveAnnotations;

/**
 A workflow run recorded while it was still going: `nodejs/node` run `42952699825` of its `Test Linux` workflow,
 recorded 2026-11-11T03:57:20Z. Both of its jobs report `in_progress`, whose steps are a mix of `completed`,
 `in_progress` and `pending`, and its conclusion is the empty text `gh` prints for a run that has not ended.

 It comes from another repository because no run of this repository was going while the fixture was recorded; nothing
 in the answer depends on which repository ran it, and a second recording of this repository's own run can replace it
 verbatim.
 */
export const recordedRunStillGoing: unknown = runStillGoing;

/**
 The answer of `repos/<repository>/actions/runs/<run>` that says what a recorded `gh run view` answer says, under the
 names GitHub's REST API gives the same things. The names are those of the recording in
 `gh-api-answers-about-runs.json`.

 @param recorded - a recorded answer of `gh run view`

 @returns the answer as JSON text
 */
export function restRunOf(recorded: unknown): string {
  const {
    workflowName,
    createdAt,
    status,
    conclusion,
    attempt,
    headBranch,
  } = recorded as Readonly<Record<string, unknown>>;
  return JSON.stringify({
    name: workflowName,
    created_at: createdAt,
    status,
    // GitHub answers null where gh prints an empty text.
    conclusion: conclusion === '' ? null : conclusion,
    run_attempt: attempt,
    ...(((typeof headBranch) === 'string') ? { head_branch: headBranch } : {}),
  });
}

/**
 The jobs of a recorded `gh run view` answer as the jobs endpoint of GitHub's REST API lists them.

 @param recorded - a recorded answer of `gh run view`

 @returns the jobs
 */
export function restJobsOf(recorded: unknown): readonly unknown[] {
  const { jobs } = recorded as { readonly jobs?: readonly Readonly<Record<string, unknown>>[] };
  return (jobs ?? []).map(function restJobOf(job) {
    const {
      databaseId,
      name,
      status,
      conclusion,
      steps,
      url,
    } = job;
    return {
      id: databaseId,
      ...(((typeof url) === 'string') ? { html_url: url } : {}),
      name,
      status,
      conclusion: conclusion === '' ? null : conclusion,
      steps,
    };
  });
}
