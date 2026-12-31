import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { AwaitOptions } from './await-options.ts';
import { awaitRelease } from './await-run.ts';
import {
  failureExitCode,
  mergeJobName,
  millisecondsPerSecond,
  releaseWorkflow,
  releaseWorkflowName,
} from './constants.ts';
import {
  recordedCargoPublishRun52717816734,
  recordedCargoPublishRunPassed,
  recordedReleaseRunFailed,
  recordedReleaseRunPassed,
  recordedJobWithoutMachineAnnotations,
  recordedRunJobWithoutMachine,
  recordedRunStillGoing,
} from './fixture/recorded-run-answers.ts';
import {
  githubPrints,
  runRequestsFrom,
} from './fixture/github-stand-in.ts';
import {
  describeDuration,
  expandTemplate,
} from './publish-results.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';

/**
 Options of the fixture await.
 */
const options: AwaitOptions = {
  root: '/repo',
  crateName: 'forbidden-strings',
  manifestPath: 'package/forbidden-strings/cli/Cargo.toml',
  releaseRunId: '500',
  version: '0.6.1',
  workflow: 'cargo-publish.yml',
  attempts: 3,
  pollIntervalSeconds: 20,
  followAttempts: 3,
  runLimit: 10,
  tagTemplate: '{crate}-v{version}',
  assetTemplates: ['{crate}-{version}-x86_64-unknown-linux-gnu.tar.gz'],
  userAgent: 'ua',
  maxTimeSeconds: 30,
  shipsReleaseArchives: true,
  waitForChecks: false,
  olderVersions: { yanked: false, reason: 'the fixture keeps them' },
};

/**
 Milliseconds the await sleeps between two looks, as the production poll computes it.
 */
const pollSleepMilliseconds = options.pollIntervalSeconds * millisecondsPerSecond;

/**
 How long the await may follow one run, in the words its lines use.
 */
const followBound = describeDuration(options.followAttempts * options.pollIntervalSeconds);

/**
 When the release run of the recorded pass was created.
 */
const releaseCreatedAt = (recordedReleaseRunPassed as { createdAt: string }).createdAt;

/**
 Commit of the publish run that the happy listing holds after the release run, and of the run older than it.
 */
const publishSha = 'b'.repeat(40);
const olderSha = 'a'.repeat(40);

/**
 Version that the commit of the crate holds before the release, which is not the released one.
 */
const previousVersion = '0.6.0';

/**
 The listing GitHub answers with, from entries written the way `gh run list` printed them.

 @param entries - the runs
 @returns the finished call
 */
function listingOf(entries: readonly {
  readonly databaseId: number;
  readonly headSha: string;
  readonly createdAt: string;
  readonly headBranch?: string;
}[]): ProgramResult {
  return answer(JSON.stringify({
    workflow_runs: entries.map(function restEntry({ databaseId, headSha, createdAt, headBranch }) {
      return {
        id: databaseId,
        head_sha: headSha,
        created_at: createdAt,
        ...(headBranch === undefined ? {} : { head_branch: headBranch }),
      };
    }),
  }));
}

/**
 An answer of `gh run view` that reports the given text.

 @param body - the answer as JSON text
 @returns the finished call
 */
function answer(body: string): ProgramResult {
  return {
    status: 0,
    stdout: body,
    stderr: ''
  };
}

/**
 The recorded release run that completed with success, as an answer.

 @returns the finished call
 */
function releasePassedAnswer(): ProgramResult {
  return answer(JSON.stringify(recordedReleaseRunPassed));
}

/**
 The recorded release run, dispatched on a branch other than the default branch, as a rehearsal's answer.

 @returns the finished call
 */
function rehearsalReleaseAnswer(): ProgramResult {
  return answer(JSON.stringify({
    ...(recordedReleaseRunPassed as Record<string, unknown>),
    headBranch: 'feat/rehearsal',
  }));
}

/**
 The recorded release run that failed at its `pnpm install` step, as an answer.

 @returns the finished call
 */
function releaseFailedAnswer(): ProgramResult {
  return answer(JSON.stringify(recordedReleaseRunFailed));
}

/**
 The recorded `cargo-publish` run that built the archives, as an answer.

 @returns the finished call
 */
function publishPassedAnswer(): ProgramResult {
  return answer(JSON.stringify(recordedCargoPublishRunPassed));
}

/**
 Stand-in for a still-going run of the release workflow: the recorded still-going answer holds the jobs shape of the
 capture (a run of another repository's `Test Linux` workflow), with the workflow name of the release workflow so it
 stands for a release run. No claim about a real release run rests on it.

 @returns the finished call
 */
function stillGoingAnswer(): ProgramResult {
  return answer(JSON.stringify({
    ...(recordedRunStillGoing as Record<string, unknown>),
    workflowName: releaseWorkflowName,
  }));
}

/**
 Text of a crate manifest that holds a version.

 @param version - version the package table holds
 @returns the manifest text
 */
function manifestOf(version: string): string {
  return `[package]\nname = "forbidden-strings"\nversion = "${version}"\n`;
}

/**
 Version that each commit holds in the crate manifest; a commit absent from the table cannot be read.
 */
const happyVersions: ReadonlyMap<string, string> = new Map([
  [publishSha, options.version],
  [olderSha, previousVersion],
]);

/**
 Answers of the stubbed programs, in the order a successful await asks for them.
 */
const happy = {
  release: releasePassedAnswer(),
  list: listingOf([
    { databaseId: 902, headSha: publishSha, createdAt: '2026-11-11T01:00:30Z' },
    { databaseId: 901, headSha: olderSha, createdAt: '2026-10-01T09:00:00Z' },
  ]),
  publish: publishPassedAnswer(),
  curl: answer('{"version":{"created_at":"2026-11-11T01:30:00+00:00"}}'),
  releaseView: answer(JSON.stringify({
    assets: [{ name: expandTemplate({ template: options.assetTemplates[0] ?? '', crateName: options.crateName, version: options.version }) }],
  })),
};

/**
 Answers to give in place of the happy ones.
 */
type Answers = {
  /**
   Answers of `gh run view` for the release run, in order; the last one repeats.
   */
  readonly releaseViews?: readonly ProgramResult[];
  /**
   Answer of `gh run view` for every other run.
   */
  readonly publish?: ProgramResult;
  /**
   Answers of the publish run's looks, in order; the last one repeats.
   */
  readonly publishViews?: readonly ProgramResult[];
  readonly list?: ProgramResult;
  /**
   Answer of the listing on the rehearsal branch, when it differs from `list`.
   */
  readonly rehearsalList?: ProgramResult;
  readonly versions?: ReadonlyMap<string, string>;
  readonly curl?: ProgramResult;
  readonly releaseView?: ProgramResult;
};

/**
 Answer of the stubbed `gh api` call that reads the manifest at the commit its endpoint names.

 @param call - the program call
 @param versions - version per commit
 @returns the manifest text, or a not found answer for a commit the table lacks
 */
function manifestAnswer({
  call,
  versions,
}: {
  readonly call: ProgramCall;
  readonly versions: ReadonlyMap<string, string>;
}): ProgramResult {
  const sha = call.args[1]?.split('?ref=')[1] ?? '';
  const held = versions.get(sha);
  return held === undefined
    ? { status: 1, stdout: '', stderr: `HTTP 404 for ${sha}` }
    : { status: 0, stdout: manifestOf(held), stderr: '' };
}

/**
 Run an await against canned answers.

 @param answers - answers to give in place of the happy ones
 @param awaitOptions - options of the run
 @returns the exit status, the calls, the sleeps and the printed lines
 */
async function record({
  answers = {},
  awaitOptions = options,
}: {
  readonly answers?: Answers;
  readonly awaitOptions?: AwaitOptions;
} = {}) {
  const merged = { ...happy, versions: happyVersions, ...answers };
  const calls: ProgramCall[] = [];
  const sleeps: number[] = [];
  const printed: string[] = [];
  const releaseViews = [...(merged.releaseViews ?? [merged.release])];
  const publishViews = [...(merged.publishViews ?? [merged.publish])];
  const aboutRun = runRequestsFrom(function viewOf(runId) {
    // The publish run is every run this await reads after the release run.
    if (runId !== options.releaseRunId)
      return (publishViews.length > 1 ? publishViews.shift() : publishViews[0]) ?? merged.publish;
    return (releaseViews.length > 1 ? releaseViews.shift() : releaseViews[0]) ?? merged.release;
  });
  const status = await awaitRelease({
    options: awaitOptions,
    run: async function run(call) {
      calls.push(call);
      if (call.program === 'curl')
        return merged.curl;
      const about = aboutRun(call);
      if (about !== undefined)
        return about;
      const path = call.args[1] ?? '';
      if (path.includes('/contents/'))
        return githubPrints({ call, result: manifestAnswer({ call, versions: merged.versions }) });
      if (path.includes('/runs?')) {
        /**
         The listing of the rehearsal branch, when the answer names one.
         */
        const rehearsalBranch = encodeURIComponent(`release/dry-run-${options.crateName}-${options.version}`);
        return githubPrints({
          call,
          result: path.includes(`branch=${rehearsalBranch}`) && (merged.rehearsalList !== undefined)
            ? merged.rehearsalList
            : merged.list,
        });
      }
      return githubPrints({ call, result: merged.releaseView });
    },
    sleep: async function sleep(milliseconds) {
      sleeps.push(milliseconds);
    },
    print: function print(line) {
      printed.push(line);
    },
  });
  return { status, calls, sleeps, printed };
}

await describe({
  name: '',
  children: [
    describe({
      name: awaitRelease.name,
      children: [
        it({
          name: 'follows the release run, finds the publish run it started, follows that and checks crates.io and the release',
          fn: async () => {
            const result = await record();
            expect(result.status).toBe(0);
            expect(result.calls.map(function argsOf(call) {
              return call.args.slice(0, call.args[0] === 'api' ? 2 : 3).join(' ');
            })).toEqual([
              'api repos/{owner}/{repo}/actions/runs/500',
              'api repos/{owner}/{repo}/actions/runs/500/jobs?per_page=100&page=1',
              `api repos/{owner}/{repo}/actions/workflows/${options.workflow}/runs?branch=release%2F${options.crateName}-${options.version}&event=workflow_dispatch&per_page=${String(options.runLimit)}`,
              `api repos/{owner}/{repo}/contents/${options.manifestPath}?ref=${publishSha}`,
              'api repos/{owner}/{repo}/actions/runs/902',
              'api repos/{owner}/{repo}/actions/runs/902/jobs?per_page=100&page=1',
              '--silent --show-error --max-time',
              `api repos/{owner}/{repo}/releases/tags/${expandTemplate({ template: options.tagTemplate, crateName: options.crateName, version: options.version })}`,
            ]);
            expect(result.printed).toContain(`${releaseWorkflow} run ${options.releaseRunId}`);
            expect(result.printed).toContain(`${releaseWorkflow} run ${options.releaseRunId}: completed with success`);
            expect(result.printed).toContain(`publish run built from ${publishSha}`);
            expect(result.printed).toContain(`${options.workflow} run 902: completed with success`);
            expect(result.printed.at(-1)).toBe(
              `PUBLISHED ${expandTemplate({ template: options.tagTemplate, crateName: options.crateName, version: options.version })}`,
            );
          },
        }),
        it({
          name: 'asks for what the release run says about itself before it looks for any publish run',
          fn: async () => {
            const result = await record();
            expect(result.calls[0]?.args).toEqual([
              'api',
              'repos/{owner}/{repo}/actions/runs/500',
              '--include',
            ]);
            expect(result.calls[2]?.args[1]).toContain('event=workflow_dispatch');
          },
        }),
        it({
          name: 'picks the publish run created since the release run, not an older manual one',
          fn: async () => {
            const result = await record();
            expect(result.calls[4]?.args[1]).toBe('repos/{owner}/{repo}/actions/runs/902');
            expect(result.sleeps).toEqual([]);
          },
        }),
        it({
          name: 'picks the release publish run, not an unrelated dispatch created after the release run but before it',
          fn: async () => {
            const unrelated = { databaseId: 903, headSha: 'c'.repeat(40), createdAt: '2026-11-11T00:56:00Z' };
            const own = { databaseId: 904, headSha: 'd'.repeat(40), createdAt: '2026-11-11T00:56:17Z' };
            const result = await record({
              answers: {
                list: listingOf([own, unrelated]),
                versions: new Map([
                  [unrelated.headSha, previousVersion],
                  [own.headSha, options.version],
                ]),
                releaseView: answer(JSON.stringify({
                  assets: [{ name: expandTemplate({ template: options.assetTemplates[0] ?? '', crateName: options.crateName, version: options.version }) }],
                })),
              },
            });
            expect(result.status).toBe(0);
            expect(result.printed).toContain(`publish run built from ${own.headSha}`);
            expect(result.calls.some(function watchesUnrelated(call) {
              return call.args[1]?.includes(`/runs/${String(unrelated.databaseId)}`) === true;
            })).toBe(false);
          },
        }),
        it({
          name: 'reads the manifest of the repository it was told about at the commit of each run it considers',
          fn: async () => {
            const result = await record({ awaitOptions: { ...options, repo: 'o/r' } });
            const reads = result.calls.filter(function isManifestRead(call) {
              return (call.args[0] === 'api') && (call.args[1]?.includes('/contents/') === true);
            });
            expect(reads.map(function endpointOf(call) {
              return call.args[1];
            })).toEqual([`repos/o/r/contents/${options.manifestPath}?ref=${publishSha}`]);
            expect(reads.every(function runsInRoot(call) {
              return (call.program === 'gh') && (call.cwd === options.root);
            })).toBe(true);
          },
        }),
        it({
          name: 'skips a run whose commit cannot be read and takes a later run that holds the released version',
          fn: async () => {
            const unreadable = { databaseId: 903, headSha: 'c'.repeat(40), createdAt: '2026-11-11T00:56:00Z' };
            const own = { databaseId: 904, headSha: 'd'.repeat(40), createdAt: '2026-11-11T00:56:17Z' };
            const result = await record({
              answers: {
                list: listingOf([own, unreadable]),
                versions: new Map([[own.headSha, options.version]]),
                releaseView: answer(JSON.stringify({
                  assets: [{ name: expandTemplate({ template: options.assetTemplates[0] ?? '', crateName: options.crateName, version: options.version }) }],
                })),
              },
            });
            expect(result.status).toBe(0);
            expect(result.printed).toContain(`${options.workflow} run 904: completed with success`);
          },
        }),
        it({
          name: 'passes over a run whose commit is not a hash, without calling gh for it, and names why',
          fn: async () => {
            const odd = { databaseId: 903, headSha: 'main?x=1', createdAt: '2026-11-11T00:56:00Z' };
            const result = await record({
              answers: { list: listingOf([odd]) },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed.at(-1)).toContain(`run ${String(odd.databaseId)}`);
            expect(result.printed.at(-1)).toContain('the commit');
            expect(result.calls.some(function readsManifest(call) {
              return call.args[1]?.includes('/contents/') === true;
            })).toBe(false);
          },
        }),
        it({
          name: 'finds no publish run when every run since the release holds another version, and names each run and why',
          fn: async () => {
            const result = await record({ answers: { versions: new Map([[publishSha, previousVersion]]) } });
            const lastResult = result.printed.at(-1) ?? '';
            expect(result.status).toBe(failureExitCode);
            expect(lastResult).toContain(`holds version ${JSON.stringify(previousVersion)} in ${options.manifestPath}, not ${JSON.stringify(options.version)}`);
            expect(lastResult).toContain(`run 902 (created 2026-11-11T01:00:30Z, commit ${publishSha})`);
            expect(lastResult).toContain(`run 901 (created 2026-10-01T09:00:00Z, commit ${olderSha}) was created before the release run (${releaseCreatedAt})`);
            expect(result.calls.some(function readsPublish(call) {
              return call.args[1]?.includes('/runs/902') === true;
            })).toBe(false);
          },
        }),
        it({
          name: 'refuses a run of another workflow before following it, names that workflow, and says where the release run comes from',
          fn: async () => {
            const result = await record({ answers: { releaseViews: [publishPassedAnswer()] } });
            expect(result.status).toBe(failureExitCode);
            expect(result.sleeps).toEqual([]);
            // The run and its jobs, which together say what the run says about itself.
            expect(result.calls).toHaveLength(2);
            expect(result.printed.join('\n')).toContain('workflow "cargo-publish"');
            expect(result.printed.join('\n')).toContain(`not ${releaseWorkflow}`);
            expect(result.printed.join('\n')).toContain('release.wait takes the run the release command printed after RELEASE STARTED');
            expect(result.printed.join('\n')).toContain(`gh run list --workflow=${releaseWorkflow}`);
            expect(result.printed).not.toContain(`${releaseWorkflow} run ${options.releaseRunId}`);
          },
        }),
        it({
          name: 'refuses a still-going run of another workflow without waiting or looking for a publish run',
          fn: async () => {
            const result = await record({ answers: { releaseViews: [answer(JSON.stringify(recordedRunStillGoing))] } });
            expect(result.status).toBe(failureExitCode);
            expect(result.sleeps).toEqual([]);
            // The run and its jobs, which together say what the run says about itself.
            expect(result.calls).toHaveLength(2);
            expect(result.printed.join('\n')).toContain('workflow "Test Linux"');
          },
        }),
        it({
          name: 'stops at a release run that failed, names the job and the step, and looks for no publish run',
          fn: async () => {
            const result = await record({ answers: { releaseViews: [releaseFailedAnswer()] } });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain(`${releaseWorkflow} run ${options.releaseRunId}: completed with failure`);
            expect(result.printed).toContain(
              'job release concluded failure at step "Install Node, pnpm and the workspace dependencies"',
            );
            expect(result.printed.at(-1)).toContain('RELEASE RUN FAILED: no publish was started');
            expect(result.printed.at(-1)).toContain(`gh run view ${options.releaseRunId} --log-failed`);
            // The run and its jobs, which together say what the run says about itself.
            expect(result.calls).toHaveLength(2);
          },
        }),
        it({
          name: 'reads the release run again after a look that failed, and passes a release whose run then completed with success',
          fn: async () => {
            const result = await record({
              answers: {
                releaseViews: [
                  { status: 1, stdout: '', stderr: 'HTTP 500: Server Error' },
                  releasePassedAnswer(),
                ],
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([pollSleepMilliseconds]);
            expect(result.printed[1]).toContain(`${releaseWorkflow} run ${options.releaseRunId} could not be read (HTTP 500: Server Error)`);
            expect(result.printed).toContain(`${releaseWorkflow} run ${options.releaseRunId}: completed with success`);
            expect(result.printed.at(-1)).toContain('PUBLISHED ');
          },
        }),
        it({
          name: 'asks a read that got no answer again with growing pauses, and the wait ends well',
          fn: async () => {
            const result = await record({
              answers: {
                releaseViews: [
                  {
                    status: 1,
                    stdout: '',
                    stderr: 'Post "https://api.github.com/repos/o/r/actions/runs/500": dial tcp 140.82.121.4:443: i/o timeout',
                  },
                  {
                    status: 1,
                    stdout: '',
                    stderr: 'net/http: TLS handshake timeout',
                  },
                  releasePassedAnswer(),
                ],
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps.length).toBe(2);
            expect(result.sleeps[0]).toBeGreaterThan(0);
            expect(result.sleeps[1]).toBe((result.sleeps[0] ?? 0) * 2);
            expect(result.printed.join('\n')).not.toContain('could not be read');
            expect(result.printed.at(-1)).toContain('PUBLISHED ');
          },
        }),
        it({
          name: 'says what is unknown and the command that goes on waiting when the release run stays unreadable',
          fn: async () => {
            const result = await record({
              answers: {
                releaseViews: [{
                  status: 1,
                  stdout: '',
                  stderr: 'Post "https://api.github.com/repos/o/r/actions/runs/500": dial tcp 140.82.121.4:443: i/o timeout',
                }],
              },
            });
            expect(result.status).toBe(failureExitCode);
            const text = result.printed.join('\n');
            expect(text).toContain('unknown');
            expect(text).toContain(
              `crate-release-await --crate ${options.crateName} ${options.releaseRunId} ${options.version}`,
            );
          },
        }),
        it({
          name: 'says a release run that never ended is still going, names what it waited for, and looks for no publish run',
          fn: async () => {
            const result = await record({ answers: { releaseViews: [stillGoingAnswer()] } });
            expect(result.status).toBe(failureExitCode);
            expect(result.sleeps).toEqual([pollSleepMilliseconds, pollSleepMilliseconds]);
            expect(result.printed[1]).toContain(`${releaseWorkflow} run ${options.releaseRunId} is still going: `);
            expect(result.printed[1]).toContain(`waiting up to ${followBound}`);
            // The line names the bound and what the wait was still waiting for.
            expect((result.printed.at(-1) ?? '').startsWith(
              `RELEASE RUN NOT FINISHED: The run was still going after ${followBound}, waiting for `,
            )).toBe(true);
            expect(result.calls.some(function isList(call) {
              return call.args[1]?.includes('/runs?') === true;
            })).toBe(false);
          },
        }),
        it({
          name: 'waits the poll interval between looks for the publish run until it appears',
          fn: async () => {
            let lists = 0;
            const sleeps: number[] = [];
            const printed: string[] = [];
            const aboutRun = runRequestsFrom(function viewOf(runId) {
              return runId === options.releaseRunId ? happy.release : happy.publish;
            });
            const status = await awaitRelease({
              options,
              run: async function run(call) {
                if (call.program === 'curl')
                  return happy.curl;
                const about = aboutRun(call);
                if (about !== undefined)
                  return about;
                if (call.args[1]?.includes('/runs?') === true) {
                  lists += 1;
                  return githubPrints({ call, result: lists < 3 ? listingOf([]) : happy.list });
                }
                if (call.args[1]?.includes('/contents/') === true)
                  return githubPrints({ call, result: manifestAnswer({ call, versions: happyVersions }) });
                return githubPrints({ call, result: happy.releaseView });
              },
              sleep: async function sleep(milliseconds) {
                sleeps.push(milliseconds);
              },
              print: function printLine(line) {
                printed.push(line);
              },
            });
            expect(status).toBe(0);
            expect(lists).toBe(options.attempts);
            expect(sleeps).toEqual([pollSleepMilliseconds, pollSleepMilliseconds]);
          },
        }),
        it({
          name: 'gives up after the last look without sleeping after it, names the bound and the last reason',
          fn: async () => {
            const result = await record({ answers: { list: listingOf([]) } });
            expect(result.status).toBe(failureExitCode);
            expect(result.sleeps).toEqual([pollSleepMilliseconds, pollSleepMilliseconds]);
            expect(result.printed).toContain(
              `no ${options.workflow} run was started since ${releaseCreatedAt} within ${describeDuration(options.attempts * options.pollIntervalSeconds)}`,
            );
            expect(result.printed.at(-1)).toContain(`last result: No listed run was created at or after ${releaseCreatedAt}`);
            expect(result.printed.at(-1)).toContain('The listing holds no run.');
          },
        }),
        it({
          name: 'waits out a refusal for the rate limit in the middle of following, and the release still passes',
          fn: async () => {
            const sleeps: number[] = [];
            const printed: string[] = [];
            const resetAfterSeconds = 1_234;
            const refusedAt = 'Fri, 25 Dec 2026 09:40:00 GMT';
            let refusals = 0;
            const aboutRun = runRequestsFrom(function viewOf(runId) {
              return runId === options.releaseRunId ? happy.release : happy.publish;
            });
            const status = await awaitRelease({
              options,
              run: async function run(call) {
                if (call.program === 'curl')
                  return happy.curl;
                // The first request for the jobs of the publish run finds the hour's requests used up.
                if ((call.args[1]?.includes('/runs/902/jobs') === true) && (refusals === 0)) {
                  refusals += 1;
                  return {
                    status: 1,
                    stdout: `HTTP/2.0 403 Forbidden\nDate: ${refusedAt}\nX-Ratelimit-Remaining: 0\nX-Ratelimit-Reset: ${String((Date.parse(refusedAt) / millisecondsPerSecond) + resetAfterSeconds)}\n\n{"message":"API rate limit exceeded"}`,
                    stderr: 'gh: API rate limit exceeded (HTTP 403)',
                  };
                }
                const about = aboutRun(call);
                if (about !== undefined)
                  return about;
                if (call.args[1]?.includes('/runs?') === true)
                  return githubPrints({ call, result: happy.list });
                if (call.args[1]?.includes('/contents/') === true)
                  return githubPrints({ call, result: manifestAnswer({ call, versions: happyVersions }) });
                return githubPrints({ call, result: happy.releaseView });
              },
              sleep: async function sleep(milliseconds) {
                sleeps.push(milliseconds);
              },
              print: function printLine(line) {
                printed.push(line);
              },
            });
            expect(status).toBe(0);
            // One wait, to a second past the reset GitHub named.
            expect(sleeps).toEqual([(resetAfterSeconds + 1) * millisecondsPerSecond]);
            expect(printed.join('\n')).toContain('rate limit');
            expect(printed.at(-1)).toBe(`PUBLISHED forbidden-strings-v${options.version}`);
          },
        }),
        it({
          name: 'shows the gh error when listing the publish runs failed every time',
          fn: async () => {
            const result = await record({ answers: { list: { status: 1, stdout: '', stderr: 'rate limit exceeded' } } });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed.at(-1)).toBe('last result: rate limit exceeded');
          },
        }),
        it({
          name: 'passes the repository to every gh call when one is named',
          fn: async () => {
            const result = await record({ awaitOptions: { ...options, repo: 'o/r' } });
            const ghCalls = result.calls.filter(function isGh(call) {
              return call.program === 'gh';
            });
            expect(ghCalls.length).toBeGreaterThan(0);
            // `gh api` has no repository option, so its endpoint carries the repository instead.
            expect(ghCalls.every(function hasRepo(call) {
              return call.args[0] === 'api'
                ? call.args[1]?.startsWith('repos/o/r/') === true
                : call.args.includes('--repo=o/r');
            })).toBe(true);
          },
        }),
        it({
          name: 'checks no GitHub release assets for a library crate and succeeds on the publish run and crates.io',
          fn: async () => {
            const libraryOptions: AwaitOptions = {
              ...options,
              crateName: 'monochromatic-file-enforcer',
              manifestPath: 'package/file-enforcer/core-rust/Cargo.toml',
              shipsReleaseArchives: false,
            };
            const result = await record({ awaitOptions: libraryOptions });
            expect(result.status).toBe(0);
            expect(result.calls.some(function isReleaseLookup(call) {
              return (call.program === 'gh') && (call.args[0] === 'api')
                && (call.args[1]?.includes('/releases/tags/') === true);
            })).toBe(false);
            expect(result.printed).toContain('release monochromatic-file-enforcer-v0.6.1: none, the registry names no GitHub release for the crate');
            expect(result.printed.at(-1)).toBe('PUBLISHED monochromatic-file-enforcer-v0.6.1');
          },
        }),
        it({
          name: 'starts the publish run again when GitHub had no machine for its job, and reports the publish',
          fn: async () => {
            const withoutMachine = {
              ...(recordedRunJobWithoutMachine as Record<string, unknown>),
              workflowName: 'cargo-publish',
            };
            let publishViews = 0;
            const calls: ProgramCall[] = [];
            const printed: string[] = [];
            const aboutRun = runRequestsFrom(function viewOf(runId) {
              if (runId === options.releaseRunId)
                return happy.release;
              publishViews += 1;
              return publishViews === 1
                ? answer(JSON.stringify(withoutMachine))
                : answer(JSON.stringify({ ...withoutMachine, attempt: 2, conclusion: 'success', jobs: [] }));
            });
            const status = await awaitRelease({
              options,
              run: async function run(call) {
                calls.push(call);
                if (call.program === 'curl')
                  return happy.curl;
                const about = aboutRun(call);
                if (about !== undefined)
                  return about;
                if (call.args.includes('--method=POST'))
                  return githubPrints({ call, result: answer('') });
                if (call.args[1]?.includes('/runs?') === true)
                  return githubPrints({ call, result: happy.list });
                if (call.args[1]?.includes('/contents/') === true)
                  return githubPrints({ call, result: manifestAnswer({ call, versions: happyVersions }) });
                return githubPrints({
                  call,
                  result: call.args[1]?.includes('/annotations') === true
                    ? answer(JSON.stringify(recordedJobWithoutMachineAnnotations))
                    : happy.releaseView,
                });
              },
              sleep: async function sleep() {},
              print: function printLine(line) {
                printed.push(line);
              },
            });
            expect(status).toBe(0);
            expect(calls.filter(function isRerun(call) {
              return call.args.includes('--method=POST');
            })
              .map(function requestOf(call) {
                return call.args[2];
              })).toEqual(['repos/{owner}/{repo}/actions/runs/902/rerun-failed-jobs']);
            expect(printed.at(-1)).toBe(`PUBLISHED forbidden-strings-v${options.version}`);
          },
        }),
        it({
          name: 'starts the release run again when GitHub had no machine for its job, then finds the publish run',
          fn: async () => {
            const withoutMachine = {
              ...(recordedRunJobWithoutMachine as Record<string, unknown>),
              workflowName: releaseWorkflowName,
              createdAt: releaseCreatedAt,
            };
            let releaseViews = 0;
            const calls: ProgramCall[] = [];
            const aboutRun = runRequestsFrom(function viewOf(runId) {
              if (runId !== options.releaseRunId)
                return happy.publish;
              releaseViews += 1;
              return releaseViews === 1
                ? answer(JSON.stringify(withoutMachine))
                : answer(JSON.stringify({ ...withoutMachine, attempt: 2, conclusion: 'success', jobs: [] }));
            });
            const status = await awaitRelease({
              options,
              run: async function run(call) {
                calls.push(call);
                if (call.program === 'curl')
                  return happy.curl;
                const about = aboutRun(call);
                if (about !== undefined)
                  return about;
                if (call.args.includes('--method=POST'))
                  return githubPrints({ call, result: answer('') });
                if (call.args[1]?.includes('/runs?') === true)
                  return githubPrints({ call, result: happy.list });
                if (call.args[1]?.includes('/contents/') === true)
                  return githubPrints({ call, result: manifestAnswer({ call, versions: happyVersions }) });
                return githubPrints({
                  call,
                  result: call.args[1]?.includes('/annotations') === true
                    ? answer(JSON.stringify(recordedJobWithoutMachineAnnotations))
                    : happy.releaseView,
                });
              },
              sleep: async function sleep() {},
              print: function printLine() {},
            });
            expect(status).toBe(0);
            expect(calls.filter(function isRerun(call) {
              return call.args.includes('--method=POST');
            })
              .map(function requestOf(call) {
                return call.args[2];
              })).toEqual([`repos/{owner}/{repo}/actions/runs/${options.releaseRunId}/rerun-failed-jobs`]);
          },
        }),
        it({
          name: 'passes a publish run that is red only because the Git wrapper checks failed, when its release jobs passed',
          fn: async () => {
            const result = await record({
              answers: {
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'completed',
                  conclusion: 'failure',
                  jobs: [
                    {
                      name: 'create-release (forbidden-strings)',
                      status: 'completed',
                      conclusion: 'success',
                      steps: [],
                    },
                    {
                      name: 'git-wrapper-release-check / release check verdict',
                      status: 'completed',
                      conclusion: 'failure',
                      steps: [{
                        name: 'Print and judge the verdict',
                        number: 5,
                        status: 'completed',
                        conclusion: 'failure',
                      }],
                    },
                    {
                      name: 'git-wrapper-zfs-worktree-tests / check every share and test',
                      status: 'completed',
                      conclusion: 'failure',
                      steps: [],
                    },
                  ],
                })),
                curl: answer('{"version":{"created_at":"2026-11-11T01:30:00+00:00"}}'),
                releaseView: happy.releaseView,
              },
            });
            expect(result.status).toBe(0);
            expect(result.printed).toContain('cargo-publish.yml run 902: completed with failure');
            expect(result.printed).toContain(
              'job git-wrapper-release-check / release check verdict concluded failure at step "Print and judge the verdict"',
            );
            expect(result.printed.at(-1)).toBe('PUBLISHED forbidden-strings-v0.6.1');
          },
        }),
        it({
          name: 'says nothing of long checks after a release of a crate that has none, though GitHub lists them as skipped',
          fn: async () => {
            const result = await record({
              answers: {
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'completed',
                  conclusion: 'success',
                  jobs: [
                    { name: 'create-release (forbidden-strings)', status: 'completed', conclusion: 'success', steps: [] },
                    { name: 'git-wrapper-release-check', status: 'completed', conclusion: 'skipped', steps: [] },
                    { name: 'git-wrapper-zfs-worktree-tests', status: 'completed', conclusion: 'skipped', steps: [] },
                  ],
                })),
                curl: answer('{"version":{"created_at":"2026-11-11T01:30:00+00:00"}}'),
                releaseView: happy.releaseView,
              },
            });
            expect(result.status).toBe(0);
            expect(result.printed.join('\n')).not.toContain('long checks not run');
            expect(result.printed.at(-1)).toBe('PUBLISHED forbidden-strings-v0.6.1');
          },
        }),
        it({
          name: 'ends with 0 as soon as the deciding jobs passed and the release has its files, while the long checks still run',
          fn: async () => {
            const result = await record({
              answers: {
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'in_progress',
                  conclusion: '',
                  jobs: [
                    {
                      name: 'create-release (forbidden-strings)',
                      status: 'completed',
                      conclusion: 'success',
                      steps: [],
                      url: 'https://github.com/o/r/actions/runs/902/job/10',
                    },
                    {
                      name: mergeJobName,
                      status: 'completed',
                      conclusion: 'success',
                      steps: [],
                      url: 'https://github.com/o/r/actions/runs/902/job/11',
                    },
                    {
                      name: 'git-wrapper-release-check / release gate stages',
                      status: 'in_progress',
                      conclusion: '',
                      steps: [],
                      url: 'https://github.com/o/r/actions/runs/902/job/12',
                    },
                    {
                      name: 'git-wrapper-release-check / release checks beside the gate',
                      status: 'in_progress',
                      conclusion: '',
                      steps: [],
                      url: 'https://github.com/o/r/actions/runs/902/job/13',
                    },
                  ],
                })),
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([]);
            expect(result.printed).toContain('cargo-publish.yml run 902: deciding jobs passed, checks still running');
            expect(result.printed).toContain(
              'checks still running: git-wrapper-release-check / release gate stages (in_progress) https://github.com/o/r/actions/runs/902/job/12, '
                + 'git-wrapper-release-check / release checks beside the gate (in_progress) https://github.com/o/r/actions/runs/902/job/13; '
                + 'wait for them with: crate-release-await --crate forbidden-strings --wait-for-checks 500 0.6.1',
            );
            expect(result.printed.at(-1)).toBe('PUBLISHED forbidden-strings-v0.6.1');
          },
        }),
        it({
          name: 'ends at the release for the job list of run 52717816734 once its deciding jobs passed while the long checks still run',
          fn: async () => {
            const realOptions: AwaitOptions = {
              ...options,
              crateName: 'monochromatic-git-policy-cli',
              manifestPath: 'package/git-policy/cli/Cargo.toml',
              version: '0.6.1-alpha.153',
            };
            const result = await record({
              awaitOptions: realOptions,
              answers: {
                list: listingOf([{
                  databaseId: 902,
                  headSha: publishSha,
                  createdAt: '2026-12-30T09:06:40Z',
                  headBranch: 'release/monochromatic-git-policy-cli-0.6.1-alpha.153',
                }]),
                versions: new Map([[publishSha, realOptions.version]]),
                publish: answer(JSON.stringify(recordedCargoPublishRun52717816734)),
                releaseView: answer(JSON.stringify({
                  assets: [{
                    name: expandTemplate({
                      template: options.assetTemplates[0] ?? '',
                      crateName: realOptions.crateName,
                      version: realOptions.version,
                    }),
                  }],
                })),
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([]);
            expect(result.printed).toContain('cargo-publish.yml run 902: deciding jobs passed, checks still running');
            expect(result.printed.at(-1)).toBe('PUBLISHED monochromatic-git-policy-cli-v0.6.1-alpha.153');
          },
        }),
        it({
          name: 'ends red at once when a deciding job is red, also while the long checks still run',
          fn: async () => {
            const result = await record({
              answers: {
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'in_progress',
                  conclusion: '',
                  jobs: [
                    {
                      name: 'publish-crate (forbidden-strings)',
                      status: 'completed',
                      conclusion: 'failure',
                      steps: [{
                        name: 'Publish the crate to crates.io',
                        number: 3,
                        status: 'completed',
                        conclusion: 'failure',
                      }],
                      url: 'https://github.com/o/r/actions/runs/902/job/10',
                    },
                    {
                      name: 'git-wrapper-release-check / release gate stages',
                      status: 'in_progress',
                      conclusion: '',
                      steps: [],
                      url: 'https://github.com/o/r/actions/runs/902/job/12',
                    },
                  ],
                })),
              },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.sleeps).toEqual([]);
            expect(result.printed).toContain(
              'job publish-crate (forbidden-strings) concluded failure at step "Publish the crate to crates.io"',
            );
            expect(result.printed.at(-1)).toContain('PUBLISH CHECK FAILED');
            expect(result.printed.at(-1)).not.toContain('PUBLISHED');
          },
        }),
        it({
          name: 'passes when the release is out and a long check is already red, and says plainly that it is red',
          fn: async () => {
            const result = await record({
              answers: {
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'in_progress',
                  conclusion: '',
                  jobs: [
                    {
                      name: mergeJobName,
                      status: 'completed',
                      conclusion: 'success',
                      steps: [],
                      url: 'https://github.com/o/r/actions/runs/902/job/11',
                    },
                    {
                      name: 'git-wrapper-release-check / release check verdict',
                      status: 'completed',
                      conclusion: 'failure',
                      steps: [{
                        name: 'Print and judge the verdict',
                        number: 5,
                        status: 'completed',
                        conclusion: 'failure',
                      }],
                      url: 'https://github.com/o/r/actions/runs/902/job/12',
                    },
                    {
                      name: 'git-wrapper-zfs-worktree-tests / share (0)',
                      status: 'in_progress',
                      conclusion: '',
                      steps: [],
                      url: 'https://github.com/o/r/actions/runs/902/job/13',
                    },
                  ],
                })),
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([]);
            expect(result.printed).toContain(
              'checks still running: git-wrapper-zfs-worktree-tests / share (0) (in_progress) https://github.com/o/r/actions/runs/902/job/13; '
                + 'long checks already red: git-wrapper-release-check / release check verdict (failure) https://github.com/o/r/actions/runs/902/job/12; '
                + 'wait for them with: crate-release-await --crate forbidden-strings --wait-for-checks 500 0.6.1',
            );
            expect(result.printed.at(-1)).toBe('PUBLISHED forbidden-strings-v0.6.1');
          },
        }),
        it({
          name: 'waits for the long checks too with --wait-for-checks, while without it the command ends at the release',
          fn: async () => {
            const checksOpen = answer(JSON.stringify({
              workflowName: 'cargo-publish',
              createdAt: '2026-11-11T01:00:30Z',
              status: 'in_progress',
              conclusion: '',
              jobs: [
                {
                  name: mergeJobName,
                  status: 'completed',
                  conclusion: 'success',
                  steps: [],
                },
                {
                  name: 'git-wrapper-release-check / release check verdict',
                  status: 'in_progress',
                  conclusion: '',
                  steps: [],
                },
              ],
            }));
            const checksDoneRed = answer(JSON.stringify({
              workflowName: 'cargo-publish',
              createdAt: '2026-11-11T01:00:30Z',
              status: 'completed',
              conclusion: 'failure',
              jobs: [
                {
                  name: mergeJobName,
                  status: 'completed',
                  conclusion: 'success',
                  steps: [],
                },
                {
                  name: 'git-wrapper-release-check / release check verdict',
                  status: 'completed',
                  conclusion: 'failure',
                  steps: [],
                },
              ],
            }));
            const early = await record({ answers: { publishViews: [checksOpen, checksDoneRed] } });
            const waited = await record({
              awaitOptions: { ...options, waitForChecks: true },
              answers: { publishViews: [checksOpen, checksDoneRed] },
            });
            expect(early.status).toBe(0);
            expect(early.sleeps).toEqual([]);
            expect(early.printed.some(function isRunningLine(line) {
              return line.startsWith('checks still running: ');
            })).toBe(true);
            expect(waited.status).toBe(0);
            expect(waited.sleeps).toEqual([pollSleepMilliseconds]);
            expect(waited.printed).toContain('cargo-publish.yml run 902: completed with failure');
            expect(waited.printed.some(function isRunningLine(line) {
              return line.startsWith('checks still running: ');
            })).toBe(false);
            expect(waited.printed).toContain(
              'long checks already red: git-wrapper-release-check / release check verdict (failure)',
            );
            expect(waited.printed.at(-1)).toBe('PUBLISHED forbidden-strings-v0.6.1');
          },
        }),
        it({
          name: 'waits for a publish run without long checks to end, as before',
          fn: async () => {
            const result = await record({
              answers: {
                publishViews: [
                  answer(JSON.stringify({
                    workflowName: 'cargo-publish',
                    createdAt: '2026-11-11T01:00:30Z',
                    status: 'in_progress',
                    conclusion: '',
                    jobs: [
                      {
                        name: 'publish-crate (forbidden-strings)',
                        status: 'completed',
                        conclusion: 'success',
                        steps: [],
                      },
                      {
                        name: mergeJobName,
                        status: 'completed',
                        conclusion: 'success',
                        steps: [],
                      },
                    ],
                  })),
                  answer(JSON.stringify({
                    workflowName: 'cargo-publish',
                    createdAt: '2026-11-11T01:00:30Z',
                    status: 'completed',
                    conclusion: 'success',
                    jobs: [
                      {
                        name: 'publish-crate (forbidden-strings)',
                        status: 'completed',
                        conclusion: 'success',
                        steps: [],
                      },
                      {
                        name: mergeJobName,
                        status: 'completed',
                        conclusion: 'success',
                        steps: [],
                      },
                    ],
                  })),
                ],
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([pollSleepMilliseconds]);
            expect(result.printed.some(function isCheckLine(line) {
              return line.includes('checks still running') || line.includes('checks already red');
            })).toBe(false);
            expect(result.printed.at(-1)).toBe('PUBLISHED forbidden-strings-v0.6.1');
          },
        }),
        it({
          name: 'finds a rehearsal publish run on the dry-run branch, waits for both long checks by default and names each green without checking publication',
          fn: async () => {
            const result = await record({
              answers: {
                releaseViews: [rehearsalReleaseAnswer()],
                list: listingOf([]),
                rehearsalList: listingOf([
                  { databaseId: 902, headSha: publishSha, createdAt: '2026-11-11T01:00:30Z' },
                ]),
                publishViews: [
                  answer(JSON.stringify({
                    workflowName: 'cargo-publish',
                    createdAt: '2026-11-11T01:00:30Z',
                    status: 'in_progress',
                    conclusion: '',
                    jobs: [
                      { name: mergeJobName, status: 'completed', conclusion: 'success', steps: [] },
                      { name: 'git-wrapper-release-check / release gate stages', status: 'in_progress', conclusion: '', steps: [] },
                      { name: 'git-wrapper-zfs-worktree-tests / check every share and test', status: 'in_progress', conclusion: '', steps: [] },
                    ],
                  })),
                  answer(JSON.stringify({
                    workflowName: 'cargo-publish',
                    createdAt: '2026-11-11T01:00:30Z',
                    status: 'completed',
                    conclusion: 'success',
                    jobs: [
                      { name: mergeJobName, status: 'completed', conclusion: 'success', steps: [] },
                      { name: 'git-wrapper-release-check / release gate stages', status: 'completed', conclusion: 'success', steps: [] },
                      { name: 'git-wrapper-release-check / release check verdict', status: 'completed', conclusion: 'success', steps: [] },
                      { name: 'git-wrapper-zfs-worktree-tests / check every share and test', status: 'completed', conclusion: 'success', steps: [] },
                    ],
                  })),
                ],
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([pollSleepMilliseconds]);
            expect(result.printed).toContain('long check git-wrapper-release-check: green');
            expect(result.printed).toContain('long check git-wrapper-zfs-worktree-tests: green');
            const text = result.printed.join('\n');
            expect(text).toContain('crates.io');
            expect(text).toContain('not checked');
            expect(text).not.toContain('PUBLISHED');
            expect(result.calls.some(function asksCrates(call) {
              return call.program === 'curl';
            })).toBe(false);
            expect(result.calls.some(function asksRelease(call) {
              return call.args[1]?.includes('/releases/tags/') === true;
            })).toBe(false);
          },
        }),
        it({
          name: 'names a red rehearsal check red and ends the rehearsal wait red',
          fn: async () => {
            const result = await record({
              answers: {
                releaseViews: [rehearsalReleaseAnswer()],
                list: listingOf([]),
                rehearsalList: listingOf([
                  { databaseId: 902, headSha: publishSha, createdAt: '2026-11-11T01:00:30Z' },
                ]),
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'completed',
                  conclusion: 'failure',
                  jobs: [
                    { name: mergeJobName, status: 'completed', conclusion: 'success', steps: [] },
                    { name: 'git-wrapper-release-check / release check verdict', status: 'completed', conclusion: 'failure', steps: [] },
                    { name: 'git-wrapper-zfs-worktree-tests / check every share and test', status: 'completed', conclusion: 'success', steps: [] },
                  ],
                })),
              },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain('long check git-wrapper-release-check: red');
            expect(result.printed).toContain('long check git-wrapper-zfs-worktree-tests: green');
            expect(result.printed.join('\n')).not.toContain('PUBLISHED');
          },
        }),
        it({
          name: 'exits a rehearsal wait at the deciding jobs with --no-wait-for-checks, naming each check still going and the command that waits',
          fn: async () => {
            const result = await record({
              awaitOptions: { ...options, noWaitForChecks: true },
              answers: {
                releaseViews: [rehearsalReleaseAnswer()],
                list: listingOf([]),
                rehearsalList: listingOf([
                  { databaseId: 902, headSha: publishSha, createdAt: '2026-11-11T01:00:30Z' },
                ]),
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'in_progress',
                  conclusion: '',
                  jobs: [
                    { name: mergeJobName, status: 'completed', conclusion: 'success', steps: [] },
                    { name: 'git-wrapper-release-check / release gate stages', status: 'in_progress', conclusion: '', steps: [] },
                    { name: 'git-wrapper-zfs-worktree-tests / check every share and test', status: 'in_progress', conclusion: '', steps: [] },
                  ],
                })),
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([]);
            expect(result.printed).toContain('long check git-wrapper-release-check: still going');
            expect(result.printed).toContain('long check git-wrapper-zfs-worktree-tests: still going');
            expect(result.printed.join('\n')).toContain('--wait-for-checks');
          },
        }),
        it({
          name: 'names a rehearsal check whose jobs were skipped as not run',
          fn: async () => {
            const result = await record({
              answers: {
                releaseViews: [rehearsalReleaseAnswer()],
                list: listingOf([]),
                rehearsalList: listingOf([
                  { databaseId: 902, headSha: publishSha, createdAt: '2026-11-11T01:00:30Z' },
                ]),
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'completed',
                  conclusion: 'success',
                  jobs: [
                    { name: mergeJobName, status: 'completed', conclusion: 'success', steps: [] },
                    { name: 'git-wrapper-release-check', status: 'completed', conclusion: 'skipped', steps: [] },
                    { name: 'git-wrapper-zfs-worktree-tests / check every share and test', status: 'completed', conclusion: 'success', steps: [] },
                  ],
                })),
              },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain('long check git-wrapper-release-check: not run');
            expect(result.printed).toContain('long check git-wrapper-zfs-worktree-tests: green');
          },
        }),
        it({
          name: 'passes a rehearsal of a crate without long checks when GitHub lists them as skipped',
          fn: async () => {
            const result = await record({
              answers: {
                releaseViews: [rehearsalReleaseAnswer()],
                list: listingOf([]),
                rehearsalList: listingOf([
                  { databaseId: 902, headSha: publishSha, createdAt: '2026-11-11T01:00:30Z' },
                ]),
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'completed',
                  conclusion: 'success',
                  jobs: [
                    { name: mergeJobName, status: 'completed', conclusion: 'success', steps: [] },
                    { name: 'git-wrapper-release-check', status: 'completed', conclusion: 'skipped', steps: [] },
                    { name: 'git-wrapper-zfs-worktree-tests', status: 'completed', conclusion: 'skipped', steps: [] },
                  ],
                })),
              },
            });
            expect(result.status).toBe(0);
            expect(result.printed.join('\n')).not.toContain('long check ');
            expect(result.printed.at(-1)).toContain('REHEARSAL PASSED');
          },
        }),
        it({
          name: 'fails a rehearsal of a crate with long checks when GitHub lists both as skipped',
          fn: async () => {
            const result = await record({
              awaitOptions: { ...options, expectsReleaseChecks: true },
              answers: {
                releaseViews: [rehearsalReleaseAnswer()],
                list: listingOf([]),
                rehearsalList: listingOf([
                  { databaseId: 902, headSha: publishSha, createdAt: '2026-11-11T01:00:30Z' },
                ]),
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'completed',
                  conclusion: 'success',
                  jobs: [
                    { name: mergeJobName, status: 'completed', conclusion: 'success', steps: [] },
                    { name: 'git-wrapper-release-check', status: 'completed', conclusion: 'skipped', steps: [] },
                    { name: 'git-wrapper-zfs-worktree-tests', status: 'completed', conclusion: 'skipped', steps: [] },
                  ],
                })),
              },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain('long check git-wrapper-release-check: not run');
            expect(result.printed).toContain('long check git-wrapper-zfs-worktree-tests: not run');
          },
        }),
        it({
          name: 'passes a build-and-test-only rehearsal whose Git wrapper checks never started',
          fn: async () => {
            const result = await record({
              awaitOptions: { ...options, rehearsal: true, buildAndTestOnly: true, expectsReleaseChecks: true },
              answers: {
                releaseViews: [rehearsalReleaseAnswer()],
                list: listingOf([]),
                rehearsalList: listingOf([
                  { databaseId: 902, headSha: publishSha, createdAt: '2026-11-11T01:00:30Z' },
                ]),
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'completed',
                  conclusion: 'success',
                  jobs: [
                    { name: mergeJobName, status: 'completed', conclusion: 'success', steps: [] },
                    { name: 'git-wrapper-release-check', status: 'completed', conclusion: 'skipped', steps: [] },
                    { name: 'git-wrapper-zfs-worktree-tests', status: 'completed', conclusion: 'skipped', steps: [] },
                  ],
                })),
              },
            });
            expect(result.status).toBe(0);
            expect(result.printed).toContain('REHEARSAL PASSED');
            expect(result.printed.join('\n')).not.toContain('long check ');
          },
        }),
        it({
          name: 'ends a build-and-test-only rehearsal wait at the deciding jobs without waiting for a check still going',
          fn: async () => {
            const result = await record({
              awaitOptions: { ...options, rehearsal: true, buildAndTestOnly: true, expectsReleaseChecks: true },
              answers: {
                releaseViews: [rehearsalReleaseAnswer()],
                list: listingOf([]),
                rehearsalList: listingOf([
                  { databaseId: 902, headSha: publishSha, createdAt: '2026-11-11T01:00:30Z' },
                ]),
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'in_progress',
                  conclusion: '',
                  jobs: [
                    { name: mergeJobName, status: 'completed', conclusion: 'success', steps: [] },
                    { name: 'git-wrapper-release-check / release gate stages', status: 'in_progress', conclusion: '', steps: [] },
                  ],
                })),
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([]);
            expect(result.printed).toContain('REHEARSAL PASSED');
          },
        }),
        it({
          name: 'passes a rehearsal of a crate whose workflow ran no Git wrapper checks without naming them',
          fn: async () => {
            const result = await record({
              answers: {
                releaseViews: [rehearsalReleaseAnswer()],
                list: listingOf([]),
                rehearsalList: listingOf([
                  { databaseId: 902, headSha: publishSha, createdAt: '2026-11-11T01:00:30Z' },
                ]),
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'completed',
                  conclusion: 'success',
                  jobs: [
                    { name: mergeJobName, status: 'completed', conclusion: 'success', steps: [] },
                  ],
                })),
              },
            });
            expect(result.status).toBe(0);
            expect(result.printed.join('\n')).not.toContain('long check ');
            expect(result.printed.join('\n')).toContain('not checked');
          },
        }),
        it({
          name: 'fails when the publish run failed, names its job and step, but still reports crates.io and the release',
          fn: async () => {
            const result = await record({
              answers: {
                publish: answer(JSON.stringify({
                  workflowName: 'cargo-publish',
                  createdAt: '2026-11-11T01:00:30Z',
                  status: 'completed',
                  conclusion: 'failure',
                  jobs: [{
                    name: 'gpc-publish-crate',
                    status: 'completed',
                    conclusion: 'failure',
                    steps: [{
                      name: 'Publish the crate to crates.io',
                      number: 3,
                      status: 'completed',
                      conclusion: 'failure'
                    }],
                  }],
                })),
                curl: answer('{"errors":[]}'),
                releaseView: answer(JSON.stringify({ assets: [] })),
              },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain(
              'job gpc-publish-crate concluded failure at step "Publish the crate to crates.io"',
            );
            expect(result.printed.at(-1)).toContain('PUBLISH CHECK FAILED');
            expect(result.printed.some(function isCrates(line) {
              return line.startsWith(`crates.io ${options.version}: not found`);
            })).toBe(true);
          },
        }),
      ],
    }),
  ],
});
