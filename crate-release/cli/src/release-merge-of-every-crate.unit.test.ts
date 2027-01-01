/**
 The merge of every crate the registry holds, for every kind of version, as the planner and the merge see them together:
 the jobs the planner gives a release run are the jobs the merge is told of, so a version the planner gives no publish
 job is merged, and one it gives a job is merged only once that job passed.

 @module
 */

import { mkdir, readFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  join,
  resolve,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  failureExitCode,
  scratchSegments,
} from './constants.ts';
import { loadCrateRegistry } from './crate-registry.ts';
import { goesToCratesIo } from './crates-io-version-label.ts';
import { detectPublishState } from './detect-publish-state.ts';
import { foundValue } from './lookup.ts';
import { planPublish } from './publish-plan.ts';
import { releaseBranchName } from './release-branch-names.ts';
import type {
  JobResult,
  JobResults,
} from './release-job-results.ts';
import { mergeRelease } from './release-merge.ts';
import { readRepositoryReleaseFiles } from './repository-release-files.ts';
import {
  answered,
  mergingRules,
  refAt,
  standInRunner,
  succeeded,
} from './stand-in-runner.ts';

/**
 One version of each label the owner's rule reads: a plain number, a release candidate, a beta and an alpha.
 */
const versions = [
  '1.2.3',
  '1.2.3-rc.1',
  '1.2.3-beta.1',
  '1.2.3-alpha.1',
];

/**
 Made-up object names: the bump the run published and the head of main.
 */
const bump = 'b'.repeat(40);
const mainHead = 'c'.repeat(40);

/**
 The repository snapshot whose pin files name the crates each crate builds on.
 */
const repositoryFiles = await readRepositoryReleaseFiles({
  root: resolve(import.meta.dirname, '..', '..', '..', '..'),
});

/**
 The registry this package ships, so a crate added to it is tried without a change here.
 */
const registry = await loadCrateRegistry({
  packageDirectory: resolve(
    import.meta.dirname,
    '..',
  ),
  readText: async function readText(path) {
    return await readFile(
      path,
      'utf8',
    );
  },
});

/**
 Folder the requests of the merges are written to.
 */
const scratchParent = join(
  homedir(),
  ...scratchSegments,
);
await mkdir(
  scratchParent,
  { recursive: true },
);

/**
 Say how the jobs of a release run of one crate and version ended when everything the planner gave a job passed. A job
 with an empty matrix is skipped, which GitHub reports as such.

 @param crate - crate being released

 @param version - version being released

 @returns the job results the merge is told of
 */
async function needsOfPassedRun({
  crate,
  version,
}: {
  readonly crate: string;
  readonly version: string;
}): Promise<JobResults> {
  const detection = await detectPublishState({
    registry,
    inputs: {
      eventName: 'workflow_dispatch',
      beforeSha: '',
      selectedCrate: crate,
    },
    effects: {
      readWorkingManifest: async function readWorkingManifest() {
        return `[package]\nversion = "${version}"\n`;
      },
      ensureCommit: async function ensureCommit() {
        throw new Error('A dispatch compares with no earlier commit.');
      },
      readManifestAtCommit: async function readManifestAtCommit() {
        throw new Error('A dispatch compares with no earlier commit.');
      },
      indexListsVersion: async function indexListsVersion() {
        return false;
      },
      releaseTagExists: async function releaseTagExists() {
        return false;
      },
      releaseBranchExists: async function releaseBranchExists() {
        return false;
      },
    },
  });
  const plan = await planPublish({
    registry,
    detection,
    dryRun: false,
    repositoryFiles,
    tagExists: async function tagExists() {
      return foundValue(false);
    },
  });
  const planned: Readonly<Record<string, number>> = {
    'test-crate': plan.tests
      .length,
    'speed-crate': plan.speedTests
      .length,
    'publish-crate': plan.publishStages[0]?.length ?? 0,
    'publish-crate-stage-2': plan.publishStages[1]?.length ?? 0,
    'publish-crate-stage-3': plan.publishStages[2]?.length ?? 0,
    'publish-crate-alpha': plan.alphaPublishes
      .length,
    'build-binary': plan.builds
      .length,
    'async-prompt-speed': plan.speedChecks
      .length,
    'create-release': plan.releases
      .length,
    'create-release-alpha': plan.alphaReleases
      .length,
    'create-release-alpha-tested': plan.testedAlphaReleases
      .length,
  };
  /**
   How each planned job ended.
   */
  const results: readonly (readonly [string, JobResult])[] = Object.keys(planned)
    .map(function resultOfJob(job) {
      return [
        job,
        { result: (planned[job] ?? 0) === 0 ? 'skipped' : 'success' },
      ];
    });
  return {
    ...Object.fromEntries(results),
    detect: { result: 'success' },
    'detection-result': { result: 'skipped' },
  };
}

/**
 Merge one release, with crates.io listing the version, its tag at the bump, and a merge that goes through.

 @param crate - crate being released

 @param version - version being released

 @param needs - how the jobs ended

 @returns the exit status, the calls and the printed lines
 */
async function merge({
  crate,
  version,
  needs,
}: {
  readonly crate: string;
  readonly version: string;
  readonly needs: JobResults;
}): Promise<{
  readonly status: number;
  readonly calls: readonly string[];
  readonly lines: string;
}> {
  const branch = releaseBranchName({
    crate,
    version,
  });
  const stand = standInRunner([
    {
      when: 'curl ',
      answers: [answered({ version: { created_at: '2026-12-25T00:00:00Z' } })],
    },
    {
      when: 'git/ref/tags/',
      answers: [refAt(bump)],
    },
    {
      when: `git/ref/heads/${branch}`,
      answers: [refAt(bump)],
    },
    {
      when: '--method=DELETE',
      answers: [succeeded()],
    },
    ...mergingRules({
      base: 'main',
      baseHead: mainHead,
    }),
  ]);
  const lines: string[] = [];
  await using scratch = await usingTempDirectory({
    parent: scratchParent,
    prefix: 'crate-release-merge-',
    canonicalize: true,
  });
  const status = await mergeRelease({
    merge: {
      root: '/work',
      repo: 'o/r',
      branch,
      releaseCommit: bump,
      rehearsal: false,
      crate,
      version,
      hasGithubRelease: registry.get(crate)
        ?.publishSettings
        .githubRelease
        !== undefined,
      defaultBranch: 'main',
      scratchDirectory: scratch.path,
      needs,
    },
    run: stand.run,
    print: function record(line) {
      lines.push(line);
    },
  });
  return {
    status,
    calls: stand.calls,
    lines: lines.join('\n'),
  };
}

await describe({
  name: '',
  children: [...registry.keys()].flatMap(function casesOfCrate(crate) {
    return versions.map(function caseOfVersion(version) {
      return describe({
        name: `${crate} ${version}`,
        children: [
          it({
            name: 'merges the bump into main when every job the planner gave the run passed',
            fn: async () => {
              const needs = await needsOfPassedRun({
                crate,
                version,
              });
              const { status, calls, lines } = await merge({
                crate,
                version,
                needs,
              });
              expect(lines).not.toContain('::error::');
              expect(status).toBe(0);
              expect(calls.some(function movesMain(call) {
                return call.includes('git/refs/heads/main --method=PATCH');
              })).toBe(true);
            },
          }),
          it({
            name: 'merges a run without a passed publish job only when the planner gives the version none',
            fn: async () => {
              const passed = await needsOfPassedRun({
                crate,
                version,
              });
              const publishes = goesToCratesIo(version)
                || (registry.get(crate)
                  ?.publishSettings
                  .githubRelease
                  !== undefined);
              const needs = Object.fromEntries(Object.keys(passed)
                .map(function withoutPublish(job) {
                  return [
                    job,
                    job.startsWith('publish-crate') ? { result: 'skipped' } : passed[job] ?? { result: 'skipped' },
                  ];
                }));
              const { status } = await merge({
                crate,
                version,
                needs,
              });
              expect(status).toBe(publishes ? failureExitCode : 0);
            },
          }),
        ],
      });
    });
  }),
});
