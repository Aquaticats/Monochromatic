#!/usr/bin/env node
/**
 Stand-in GitHub CLI for the README recordings: answers only the requests the
 crate-release scenarios make, with invented runs, release branches, a bumped
 crate manifest and release assets, and says so on standard error.

 @module
 */

import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import process from 'node:process';

/**
 Arguments after the executable and script paths.
 */
const args: readonly string[] = process.argv
  .slice(2,);

/**
 Request as its arguments joined, for the message of an unexpected call.
 */
const request = args.join(' ',);

/**
 Run identifier of the release run a dry run starts.
 */
const DRY_RUN_RUN_ID = '50000000001';

/**
 Run identifier of the release run a real dispatch starts.
 */
const RELEASE_RUN_ID = '50000000002';

/**
 Run identifier of the publish run the release run starts.
 */
const PUBLISH_RUN_ID = '50000000003';

/**
 Commit of the publish run, which holds the released version in the manifest.
 */
const PUBLISH_COMMIT = '7d1e4b0c9a2f4c1e8b3d5a6f0e9c2b4d6a8f0c1e';

/**
 Manifest the contents endpoint answers at that commit: the bumped crate.
 */
const BUMPED_MANIFEST = '[package]\nname = "example-tool"\nversion = "0.2.1"\nedition = "2021"\n';

/**
 Endpoint of the contents read at the publish commit, as `buildManifestContentsArguments`
 writes it with `--repo invented/example`.
 */
const MANIFEST_ENDPOINT =
  `repos/invented/example/contents/package/example-tool/cli/Cargo.toml?ref=${PUBLISH_COMMIT}`;

/**
 Endpoint of the release read, as `buildReleaseAssetsArguments` writes it with
 `--repo invented/example`.
 */
const RELEASE_ENDPOINT = 'repos/invented/example/releases/tags/example-tool-v0.2.1';

/**
 Start of the endpoints of the invented repository.
 */
const REPOSITORY = 'repos/invented/example';

/**
 The invented home folder, which holds the stand-ins.
 */
const { HOME: home = '', } = process.env;

/**
 File the curl stand-in looks for: once the publish run was read, crates.io holds the released version.
 */
const PUBLISHED_MARKER = join(
  home,
  'stand-in',
  'published',
);

/**
 Writes the stand-in notice to standard error and one answer to standard output,
 below a status line where the request asks for the headers.

 @param label - what the answer is, for the notice

 @param body - text the tool reads from standard output
 */
function answer({
  label,
  body,
}: {
  readonly label: string;
  readonly body: string;
},): void {
  process.stderr
    .write(`gh (stand-in): sample answer for ${label}\n`,);
  process.stdout
    .write(`${args.includes('--include',) ? 'HTTP/2.0 200 OK\n\n' : ''}${body}\n`,);
}

/**
 One completed job of a run, with the fields of GitHub's jobs answer that the
 tool reads.

 @param name - job name

 @returns the job answer
 */
function completedJob(name: string,): {
  readonly name: string;
  readonly status: string;
  readonly conclusion: string;
  readonly steps: readonly {
    readonly name: string;
    readonly number: number;
    readonly status: string;
    readonly conclusion: string;
  }[];
} {
  return {
    name,
    status: 'completed',
    conclusion: 'success',
    steps: [{
      name: 'Set up job',
      number: 1,
      status: 'completed',
      conclusion: 'success',
    },],
  };
}

/**
 Address of one run in the invented repository.

 @param runId - numeric run identifier

 @returns the run address
 */
function runAddress(runId: string,): string {
  return `https://github.com/invented/example/actions/runs/${runId}`;
}

/**
 One page that lists every job of a run.

 @param jobs - the jobs

 @returns the answer as JSON text
 */
function jobsPage(jobs: readonly unknown[],): string {
  return JSON.stringify({
    total_count: jobs.length,
    jobs,
  },);
}

/**
 Whether the request is a call the stand-in answers, each written to keep
 operators, calls and chain steps on separate lines.
 */
const isWorkflowRun = (args[0] === 'workflow')
  && (args[1] === 'run')
  && (args[2] === 'crate-release.yml');
/**
 Endpoint named by an `api` call.
 */
const endpoint = args[1] ?? '';
/**
 Whether the request reads the release run a real dispatch started.
 */
const isReleaseRunRead = (args[0] === 'api')
  && (endpoint === `${REPOSITORY}/actions/runs/${RELEASE_RUN_ID}`);
/**
 Whether the request lists the jobs of that run.
 */
const isReleaseJobsRead = (args[0] === 'api')
  && endpoint.startsWith(`${REPOSITORY}/actions/runs/${RELEASE_RUN_ID}/jobs?`);
/**
 Whether the request reads the publish run the release run starts.
 */
const isPublishRunRead = (args[0] === 'api')
  && (endpoint === `${REPOSITORY}/actions/runs/${PUBLISH_RUN_ID}`);
/**
 Whether the request lists the jobs of that run.
 */
const isPublishJobsRead = (args[0] === 'api')
  && endpoint.startsWith(`${REPOSITORY}/actions/runs/${PUBLISH_RUN_ID}/jobs?`);
/**
 Whether the request lists the manually started runs of the publish workflow.
 */
const isRunList = (args[0] === 'api')
  && endpoint.startsWith(`${REPOSITORY}/actions/workflows/cargo-publish.yml/runs?`);
/**
 Whether the request reads the crate's manifest at the publish commit.
 */
const isManifestRead = (args[0] === 'api')
  && (endpoint === MANIFEST_ENDPOINT);
/**
 Whether the request reads the assets of the released tag.
 */
const isReleaseRead = (args[0] === 'api')
  && (endpoint === RELEASE_ENDPOINT);
/**
 Whether the request compares the released commit with the default branch.
 */
const isComparison = (args[0] === 'api')
  && endpoint.startsWith(`${REPOSITORY}/compare/`);
/**
 Whether the request reads which release steps the released commit carries.
 */
const isGenerationRead = (args[0] === 'api')
  && endpoint.startsWith(`${REPOSITORY}/contents/package/crate-release/cli/release-machinery-generation.json?`);
/**
 Whether the request lists the release branches of the crate.
 */
const isBranchList = (args[0] === 'api')
  && endpoint.startsWith(`${REPOSITORY}/git/matching-refs/heads/release/`);
/**
 Whether the request reads one release branch, none of which exists yet.
 */
const isBranchRead = (args[0] === 'api')
  && endpoint.startsWith(`${REPOSITORY}/git/ref/heads/release/`);
/**
 Whether the request reads the release tag, which does not exist before the release.
 */
const isTagRead = (args[0] === 'api')
  && (endpoint === `${REPOSITORY}/git/ref/tags/example-tool-v0.2.1`);
/**
 Whether the request makes a release branch.
 */
const isBranchCreation = (args[0] === 'api')
  && (endpoint === `${REPOSITORY}/git/refs`)
  && args.includes('--method=POST',);

if (isWorkflowRun) {
  answer({
    label: 'the workflow_dispatch request of crate-release.yml',
    body: runAddress(args.includes('--raw-field=dry-run=true',) ? DRY_RUN_RUN_ID : RELEASE_RUN_ID),
  },);
}
else if (isComparison) {
  answer({
    label: 'the comparison of the released commit with main',
    body: JSON.stringify({ status: 'identical', },),
  },);
}
else if (isGenerationRead) {
  answer({
    label: 'the release steps the commit carries',
    body: JSON.stringify({ generation: 1, },),
  },);
}
else if (isBranchList) {
  answer({
    label: 'the release branches of the crate',
    body: '[]',
  },);
}
else if (isBranchRead || isTagRead) {
  process.stderr
    .write(`gh (stand-in): no such ${isTagRead ? 'tag' : 'branch'} yet\ngh: Not Found (HTTP 404)\n`,);
  process.exitCode = 1;
}
else if (isBranchCreation) {
  answer({
    label: 'the request that makes the branch',
    body: '{}',
  },);
}
else if (isReleaseRunRead) {
  answer({
    label: 'the release run',
    body: JSON.stringify({
      name: 'crate-release',
      created_at: '2026-11-11T00:55:54Z',
      status: 'completed',
      conclusion: 'success',
      run_attempt: 1,
    },),
  },);
}
else if (isReleaseJobsRead) {
  answer({
    label: 'the jobs of the release run',
    body: jobsPage([
      completedJob('release',),
      completedJob('publish',),
    ],),
  },);
}
else if (isPublishRunRead) {
  await writeFile(
    PUBLISHED_MARKER,
    'published\n',
  );
  answer({
    label: 'the publish run',
    body: JSON.stringify({
      name: 'cargo-publish',
      created_at: '2026-11-11T01:00:30Z',
      status: 'completed',
      conclusion: 'success',
      run_attempt: 1,
    },),
  },);
}
else if (isPublishJobsRead) {
  answer({
    label: 'the jobs of the publish run',
    body: jobsPage([
      completedJob('detect',),
      completedJob('publish-crate',),
    ],),
  },);
}
else if (isRunList) {
  answer({
    label: 'the runs of cargo-publish.yml',
    body: JSON.stringify({
      workflow_runs: [{
        id: Number(PUBLISH_RUN_ID,),
        head_sha: PUBLISH_COMMIT,
        created_at: '2026-11-11T01:00:30Z',
      },],
    },),
  },);
}
else if (isManifestRead) {
  answer({
    label: 'the manifest at the publish commit',
    body: BUMPED_MANIFEST,
  },);
}
else if (isReleaseRead) {
  answer({
    label: 'the release assets',
    body: JSON.stringify({
      assets: [
        { name: 'example-tool-0.2.1-x86_64-unknown-linux-gnu.tar.gz', },
        { name: 'example-tool-0.2.1-aarch64-unknown-linux-gnu.tar.gz', },
      ],
    },),
  },);
}
else {
  process.stderr
    .write(`gh (stand-in): unexpected request ${request}\n`,);
  process.exitCode = 2;
}
