import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { curlDownloadRetryFlags, } from '@monochromatic-dev/download-retry-core/ts';

import {
  cratesIoApiBase,
  cratesIoIndexBase,
  failureExitCode,
  githubReadRetryFirstPauseSeconds,
  millisecondsPerSecond,
} from './constants.ts';
import { cratesIoRoute } from './crates-io-version-label.ts';
import { describeDuration } from './publish-results.ts';
import {
  recordedCargoPublishRunPassed,
  recordedReleaseRunFailed,
  recordedRunStillGoing,
} from './fixture/recorded-run-answers.ts';
import { indexLine } from './fixture/crates-io-index-stand-in.ts';
import {
  githubPrints,
  runRequestsFrom,
} from './fixture/github-stand-in.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import { waitForPublish } from './wait-run.ts';
import type { WaitOptions } from './wait-options.ts';

/**
 Options of the fixture wait: three looks for the run and two looks at it once found, two seconds apart.
 */
const options: WaitOptions = {
  root: '/repo',
  crateName: 'c',
  sha: 'abcdef0',
  version: '0.4.10',
  workflow: 'cargo-publish.yml',
  attempts: 3,
  pollIntervalSeconds: 2,
  followAttempts: 2,
  runLimit: 10,
  tagTemplate: '{crate}-v{version}',
  assetTemplates: ['{crate}-{version}-a.tar.gz', '{crate}-{version}-b.tar.gz'],
  userAgent: 'agent',
  maxTimeSeconds: 30,
  shipsReleaseArchives: true,
  olderVersions: { yanked: false, reason: 'the fixture keeps them' },
};

/**
 The line a wait prints for the fixture's older versions, which stay.
 */
const olderVersionsStay = 'older versions of c stay on crates.io: the fixture keeps them';

/**
 Milliseconds the wait sleeps between two looks, as the production poll computes it.
 */
const pollSleepMilliseconds = options.pollIntervalSeconds * millisecondsPerSecond;

/**
 How long this wait may follow one run, in the words its lines use.
 */
const followBound = describeDuration(options.followAttempts * options.pollIntervalSeconds);

/**
 Run listing that holds the commit.
 */
const foundListing = JSON.stringify({ workflow_runs: [{ id: 42, head_sha: 'abcdef0123456789abcdef0123456789abcdef01' }] });

/**
 Complete release, as the GitHub REST release route prints it.
 */
const completeRelease = JSON.stringify({ assets: [{ name: 'c-0.4.10-a.tar.gz' }, { name: 'c-0.4.10-b.tar.gz' }] });

/**
 Published version, as the crates.io API prints it.
 */
const publishedVersion = JSON.stringify({ version: { created_at: '2026-10-29T12:00:00+00:00' } });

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
 The recorded `cargo-publish` run that built the archives of `monochromatic-git-policy-cli` 0.6.1-alpha.9, as an answer.

 @returns the finished call
 */
function passedRunAnswer(): ProgramResult {
  return answer(JSON.stringify(recordedCargoPublishRunPassed));
}

/**
 The recorded release run that failed at its `pnpm install` step, as an answer.

 @returns the finished call
 */
function failedRunAnswer(): ProgramResult {
  return answer(JSON.stringify(recordedReleaseRunFailed));
}

/**
 The recorded run that was still going when it was captured, as an answer.

 @returns the finished call
 */
function stillGoingAnswer(): ProgramResult {
  return answer(JSON.stringify(recordedRunStillGoing));
}

/**
 Scripted answers of the outside tools.
 */
type Script = {
  readonly listings?: readonly ProgramResult[];
  /**
   Answers of `gh run view`, in order; the last one repeats.
   */
  readonly views?: readonly ProgramResult[];
  /**
   Answer of `curl` as JSON text, or the finished call when its status or stderr matters.
   */
  readonly crates?: string | ProgramResult;
  readonly release?: ProgramResult | ((call: ProgramCall) => ProgramResult);
  /**
   Answer of the crates.io index, for a wait that yanks.
   */
  readonly index?: string;
  /**
   Answer of `cargo yank`; it succeeds without one.
   */
  readonly yank?: ProgramResult;
};

/**
 Options of a wait whose older versions are yanked.
 */
const yankingOptions: WaitOptions = { ...options, olderVersions: { yanked: true, dependents: [] } };

/**
 Index that offers the released version and two older ones.
 */
const indexOfThree = ['0.4.8', '0.4.9', '0.4.10'].map(function lineOf(version) {
  return indexLine({ version });
})
  .join('\n');

/**
 The versions the yank calls of a wait name.

 @param calls - every call of the wait
 @returns the versions in call order
 */
function yankedIn(calls: readonly ProgramCall[]): readonly string[] {
  return calls.filter(function isYank(call) {
    return call.program === 'cargo';
  })
    .map(function versionOf({ args }) {
      return args[args.indexOf('--version') + 1] ?? 'no version';
    });
}

/**
 Run the wait against scripted tools.

 @param script - answers of gh and curl
 @param waitOptions - options of the wait
 @returns exit status, every call, every sleep and every printed line
 */
async function record({
  script,
  waitOptions = options,
}: {
  readonly script: Script;
  readonly waitOptions?: WaitOptions;
}) {
  const calls: ProgramCall[] = [];
  const sleeps: number[] = [];
  const printed: string[] = [];
  const listings = [...(script.listings ?? [])];
  const views = [...(script.views ?? [])];
  const aboutRun = runRequestsFrom(function viewOf() {
    return (views.length > 1 ? views.shift() : views[0]) ?? passedRunAnswer();
  });
  const status = await waitForPublish({
    options: waitOptions,
    run: async function run(call) {
      calls.push(call);
      if (call.program === 'cargo')
        return script.yank ?? answer('');
      if ((script.index !== undefined) && (call.args.at(-1)?.startsWith(cratesIoIndexBase) === true))
        return answer(script.index);
      if (call.program === 'curl') {
        if ((typeof script.crates) === 'string')
          return { status: 0, stdout: script.crates, stderr: '' };
        return script.crates ?? { status: 0, stdout: publishedVersion, stderr: '' };
      }
      const about = aboutRun(call);
      if (about !== undefined)
        return about;
      if (call.args[1]?.includes('/runs?') === true) {
        const next = listings.length > 1 ? listings.shift() : listings[0];
        return githubPrints({ call, result: next ?? answer(foundListing) });
      }
      if ((typeof script.release) === 'function')
        return script.release(call);
      return githubPrints({ call, result: script.release ?? { status: 0, stdout: completeRelease, stderr: '' } });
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

/**
 Listing answer that holds no run yet.
 */
const emptyListing = { status: 0, stdout: '{"workflow_runs":[]}', stderr: '' };

await describe({
  name: '',
  children: [
    describe({
      name: waitForPublish.name,
      children: [
        it({
          name: 'finds the run, reads what the run says about itself, checks crates.io and the release, and names the release it published',
          fn: async () => {
            const result = await record({ script: {} });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([]);
            expect(result.printed).toEqual([
              'cargo-publish.yml run 42: completed with success',
              'crates.io 0.4.10: 2026-10-29T12:00:00+00:00',
              'release c-v0.4.10 assets: c-0.4.10-a.tar.gz, c-0.4.10-b.tar.gz',
              olderVersionsStay,
              'PUBLISHED c-v0.4.10',
            ]);
          },
        }),
        it({
          name: 'issues exactly the gh and curl calls with the repository root as working directory',
          fn: async () => {
            const result = await record({ script: {} });
            expect(result.calls).toEqual([
              {
                program: 'gh',
                args: ['api', 'repos/{owner}/{repo}/actions/workflows/cargo-publish.yml/runs?per_page=10', '--include'],
                cwd: '/repo',
              },
              { program: 'gh', args: ['api', 'repos/{owner}/{repo}/actions/runs/42', '--include'], cwd: '/repo' },
              { program: 'gh', args: ['api', 'repos/{owner}/{repo}/actions/runs/42/jobs?per_page=100&page=1', '--include'], cwd: '/repo' },
              {
                program: 'curl',
                args: [
                  '--silent',
                  '--show-error',
                  '--max-time',
                  '30',
                  '--user-agent',
                  'agent',
                  ...curlDownloadRetryFlags(),
                  `${cratesIoApiBase}/${options.crateName}/${options.version}`,
                ],
                cwd: '/repo',
              },
              { program: 'gh', args: ['api', 'repos/{owner}/{repo}/releases/tags/c-v0.4.10', '--include'], cwd: '/repo' },
            ]);
          },
        }),
        it({
          name: 'passes the repository to every gh call when one is named',
          fn: async () => {
            const result = await record({ script: {}, waitOptions: { ...options, repo: 'o/n' } });
            const ghCalls = result.calls.filter(function isGh(call) {
              return call.program === 'gh';
            });
            // The listing, the run, its jobs and the release, each a request that names the repository.
            expect(ghCalls).toHaveLength(4);
            for (const call of ghCalls)
              expect(call.args[1]?.startsWith('repos/o/n/')).toBe(true);
          },
        }),
        it({
          name: 'waits the poll interval between attempts until the run appears',
          fn: async () => {
            const result = await record({ script: { listings: [emptyListing, emptyListing, { status: 0, stdout: foundListing, stderr: '' }] } });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([pollSleepMilliseconds, pollSleepMilliseconds]);
          },
        }),
        it({
          name: 'gives up after the last attempt without sleeping after it and names the bound',
          fn: async () => {
            const result = await record({ script: { listings: [emptyListing] } });
            expect(result.status).toBe(failureExitCode);
            expect(result.sleeps).toEqual([pollSleepMilliseconds, pollSleepMilliseconds]);
            expect(result.printed).toEqual([
              `no ${options.workflow} run for ${options.sha} within ${describeDuration(options.attempts * options.pollIntervalSeconds)}`,
              'last result: No listed run was built from abcdef0.',
            ]);
            expect(result.calls.filter(function isList(call) {
              return call.args[1]?.includes('/runs?') === true;
            })).toHaveLength(options.attempts);
          },
        }),
        it({
          name: 'shows the last gh error when listing failed every time',
          fn: async () => {
            const result = await record({
              script: { listings: [{ status: 1, stdout: '', stderr: 'gh: not logged in' }] },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed.join('\n')).toContain('gh: not logged in');
          },
        }),
        it({
          name: 'keeps trying after a listing error and succeeds when a later attempt finds the run',
          fn: async () => {
            const result = await record({
              script: { listings: [{ status: 1, stdout: '', stderr: 'timeout' }, { status: 0, stdout: foundListing, stderr: '' }] },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([githubReadRetryFirstPauseSeconds * millisecondsPerSecond]);
          },
        }),
        it({
          name: 'follows a run that is still building, says which jobs it waits for, and passes once the run ends',
          fn: async () => {
            const result = await record({
              script: {
                views: [stillGoingAnswer(), passedRunAnswer()],
                crates: '{"version":{"created_at":"2026-10-29T12:00:00+00:00"}}',
                release: { status: 0, stdout: JSON.stringify({ assets: [{ name: 'c-0.4.10-a.tar.gz' }, { name: 'c-0.4.10-b.tar.gz' }] }), stderr: '' },
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([pollSleepMilliseconds]);
            expect(result.printed[0]).toContain('cargo-publish.yml run 42 is still going: ');
            expect(result.printed[0]).toContain(`; waiting up to ${followBound}`);
            expect(result.printed).toContain('cargo-publish.yml run 42: completed with success');
            expect(result.printed.at(-1)).toBe('PUBLISHED c-v0.4.10');
          },
        }),
        it({
          name: 'says a run that never ends is still going, names what it waited for, and fails without calling it published',
          fn: async () => {
            const result = await record({ script: { views: [stillGoingAnswer()] } });
            expect(result.status).toBe(failureExitCode);
            expect(result.sleeps).toEqual([pollSleepMilliseconds]);
            expect(result.printed[0]).toContain('is still going: ');
            expect(result.printed.at(-1)).toContain('PUBLISH CHECK FAILED');
            expect(result.printed.at(-1)).toContain('did not finish');
            expect(result.printed.at(-1)).toContain(`still going after ${followBound}`);
            expect(result.printed).not.toContain('PUBLISHED c-v0.4.10');
          },
        }),
        it({
          name: 'costs one look, not the wait, when one look at the run fails, and reads the next look as the verdict',
          fn: async () => {
            const result = await record({
              script: {
                views: [
                  { status: 1, stdout: '', stderr: 'HTTP 500: Server Error' },
                  passedRunAnswer(),
                ],
              },
            });
            expect(result.status).toBe(0);
            expect(result.sleeps).toEqual([pollSleepMilliseconds]);
            expect(result.printed[0]).toContain('cargo-publish.yml run 42 could not be read (HTTP 500: Server Error)');
            expect(result.printed.at(-1)).toBe('PUBLISHED c-v0.4.10');
          },
        }),
        it({
          name: 'gives up naming the last read error when every look at the run failed',
          fn: async () => {
            const result = await record({
              script: { views: [{ status: 1, stdout: '', stderr: 'HTTP 500: Server Error' }] },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed.at(-1)).toContain('did not finish');
            expect(result.printed.at(-1)).toContain('HTTP 500: Server Error');
          },
        }),
        it({
          name: 'still checks crates.io and the release when the run concluded failure, and names the job and step',
          fn: async () => {
            const result = await record({ script: { views: [failedRunAnswer()] } });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain('cargo-publish.yml run 42: completed with failure');
            expect(result.printed).toContain(
              'job release concluded failure at step "Install Node, pnpm and the workspace dependencies"',
            );
            expect(result.printed.join('\n')).toContain('crates.io 0.4.10:');
            expect(result.printed.at(-1)).toContain('PUBLISH CHECK FAILED');
            expect(result.printed.at(-1)).not.toContain('PUBLISHED');
          },
        }),
        it({
          name: 'passes a publish run that is red only because the Git wrapper checks failed, when the release exists',
          fn: async () => {
            const redCheckRun = answer(JSON.stringify({
              workflowName: 'cargo-publish',
              createdAt: '2026-11-11T01:00:30Z',
              status: 'completed',
              conclusion: 'failure',
              jobs: [
                {
                  name: 'create-release (c)',
                  status: 'completed',
                  conclusion: 'success',
                  steps: [],
                },
                {
                  name: 'git-wrapper-release-check / release gate stages',
                  status: 'completed',
                  conclusion: 'failure',
                  steps: [{
                    name: 'Run the gate stages',
                    number: 7,
                    status: 'completed',
                    conclusion: 'failure',
                  }],
                },
              ],
            }));
            const result = await record({ script: { views: [redCheckRun] } });
            expect(result.status).toBe(0);
            expect(result.printed).toContain('cargo-publish.yml run 42: completed with failure');
            expect(result.printed).toContain('job git-wrapper-release-check / release gate stages concluded failure at step "Run the gate stages"');
            expect(result.printed.at(-1)).toBe('PUBLISHED c-v0.4.10');
          },
        }),
        it({
          name: 'fails when crates.io does not know the version',
          fn: async () => {
            const result = await record({ script: { crates: '{"errors":[{"detail":"Not Found"}]}' } });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain('crates.io 0.4.10: not found');
          },
        }),
        it({
          name: 'reports a failed crates.io check as could not check rather than as not published',
          fn: async () => {
            const result = await record({
              script: { crates: { status: 7, stdout: '', stderr: "curl: (7) Failed to connect to crates.io port 443: Couldn't connect to server" } },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain(
              "crates.io 0.4.10: could not be checked: curl: (7) Failed to connect to crates.io port 443: Couldn't connect to server",
            );
            expect(result.printed.at(-1)).toContain('could not check crates.io for 0.4.10');
            expect(result.printed.at(-1)).not.toContain('not on crates.io');
          },
        }),
        it({
          name: 'fails when the release lacks an expected tarball',
          fn: async () => {
            const result = await record({
              script: { release: { status: 0, stdout: JSON.stringify({ assets: [{ name: 'c-0.4.10-a.tar.gz' }] }), stderr: '' } },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed.at(-1)).toContain('c-0.4.10-b.tar.gz');
          },
        }),
        it({
          name: 'shows the gh HTTP 404 when the release does not exist',
          fn: async () => {
            const result = await record({
              // Captured from `gh api` against a missing release tag, as recorded at
              // doc/troubleshooting/github-repository-license-detection.md:128.
              script: { release: { status: 1, stdout: '', stderr: 'gh: Not Found (HTTP 404)' } },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain('release c-v0.4.10 assets: gh: Not Found (HTTP 404)');
          },
        }),
        it({
          name: 'asks the REST release route so a spent GitHub quota is reported as HTTP 403, not as release not found',
          fn: async () => {
            const result = await record({
              script: {
                release: function releaseAnswer(call) {
                  // `gh release view` 2.107.0 prints this captured line when a missing release's published lookup
                  // answers 403 and the draft lookup returns the not-found sentinel
                  // (doc/troubleshooting/github-release-transfer-quota.md:11).
                  if ((call.args[0] === 'release') && (call.args[1] === 'view'))
                    return { status: 1, stdout: '', stderr: 'release not found' };
                  // Stand-in for `gh api`'s REST error line: its shape `gh: <message> (HTTP <status>)` is captured
                  // from a real 401 (`gh: Bad credentials (HTTP 401)`); a spent quota answers 403 with GitHub's
                  // `API rate limit exceeded` message (doc/troubleshooting/gh-search-rate-limit.md:11).
                  return { status: 1, stdout: '', stderr: 'gh: API rate limit exceeded for installation (HTTP 403)' };
                },
              },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain(
              'release c-v0.4.10 assets: gh: API rate limit exceeded for installation (HTTP 403)',
            );
            expect(result.printed.join('\n')).not.toContain('release not found');
          },
        }),
        it({
          name: 'never asks crates.io about a version labelled alpha, and succeeds on the workflow and the release alone',
          fn: async () => {
            const alphaOptions: WaitOptions = { ...options, version: '0.4.10-alpha.1' };
            const route = cratesIoRoute(alphaOptions.version);
            expect(route.goes).toBe(false);
            const skipReason = route.goes ? '' : route.reason;
            const result = await record({
              script: { release: { status: 0, stdout: JSON.stringify({ assets: [{ name: 'c-0.4.10-alpha.1-a.tar.gz' }, { name: 'c-0.4.10-alpha.1-b.tar.gz' }] }), stderr: '' } },
              waitOptions: alphaOptions,
            });
            expect(result.status).toBe(0);
            expect(result.calls.some(function isCurl(call) {
              return call.program === 'curl';
            })).toBe(false);
            expect(result.printed).toEqual([
              'cargo-publish.yml run 42: completed with success',
              `crates.io 0.4.10-alpha.1: skipped, ${skipReason}`,
              'release c-v0.4.10-alpha.1 assets: c-0.4.10-alpha.1-a.tar.gz, c-0.4.10-alpha.1-b.tar.gz',
              'PUBLISHED c-v0.4.10-alpha.1',
            ]);
          },
        }),
        it({
          name: 'skips crates.io for a beta, an unlabelled pre-release and a text that is no version, and asks it for rc and plain numbers',
          fn: async () => {
            const versions = ['0.4.10-beta.2', '0.4.10-dev.1', '0.4.10-alpha', '0.4.10-rc.1', '0.4.10'];
            const asked = Object.fromEntries(
              await Promise.all(versions.map(async function askedFor(version): Promise<[string, boolean]> {
                const result = await record({ script: {}, waitOptions: { ...options, version } });
                return [version, result.calls.some(function isCurl(call) {
                  return call.program === 'curl';
                })];
              })),
            );
            expect(asked).toEqual({
              '0.4.10-beta.2': false,
              '0.4.10-dev.1': false,
              '0.4.10-alpha': false,
              '0.4.10-rc.1': true,
              '0.4.10': true,
            });
          },
        }),
        it({
          name: 'still fails an alpha release whose GitHub release lacks an asset',
          fn: async () => {
            const result = await record({
              script: { release: { status: 0, stdout: JSON.stringify({ assets: [] }), stderr: '' } },
              waitOptions: { ...options, version: '0.4.10-alpha.1' },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed.at(-1)).toContain('missing release assets');
          },
        }),
        it({
          name: 'yanks the older versions once everything is in place, and prints the verdict after that',
          fn: async () => {
            const result = await record({ script: { index: indexOfThree }, waitOptions: yankingOptions });
            expect(result.status).toBe(0);
            expect(yankedIn(result.calls)).toEqual(['0.4.8', '0.4.9']);
            expect(result.printed.slice(-3)).toEqual(['yanked c 0.4.8', 'yanked c 0.4.9', 'PUBLISHED c-v0.4.10']);
          },
        }),
        ...([
          ['the run failed', { views: [failedRunAnswer()] }],
          ['crates.io does not know the version', { crates: '{"errors":[{"detail":"Not Found"}]}' }],
          ['the release lacks an archive', { release: answer('{"assets":[]}') }],
        ] as const).map(function yanksNothing([what, script]) {
          return it({
            name: `yanks nothing when ${what}`,
            fn: async () => {
              const result = await record({ script: { index: indexOfThree, ...script }, waitOptions: yankingOptions });
              expect(result.status).toBe(failureExitCode);
              expect(yankedIn(result.calls)).toEqual([]);
            },
          });
        }),
        it({
          name: 'yanks nothing for an alpha, which never goes to crates.io',
          fn: async () => {
            const result = await record({
              script: { index: indexOfThree, release: answer(JSON.stringify({ assets: [{ name: 'c-0.4.10-alpha.1-a.tar.gz' }, { name: 'c-0.4.10-alpha.1-b.tar.gz' }] })) },
              waitOptions: { ...yankingOptions, version: '0.4.10-alpha.1' },
            });
            expect(result.status).toBe(0);
            expect(yankedIn(result.calls)).toEqual([]);
          },
        }),
        it({
          name: 'fails without the verdict when a yank fails',
          fn: async () => {
            const result = await record({
              script: { index: indexOfThree, yank: { status: 101, stdout: '', stderr: 'error: no token found' } },
              waitOptions: yankingOptions,
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed.at(-1)).toContain('YANK FAILED: c 0.4.10 is published');
            expect(result.printed).not.toContain('PUBLISHED c-v0.4.10');
          },
        }),
        it({
          name: 'checks no archives for a library crate and succeeds on the publish run and crates.io alone',
          fn: async () => {
            const libraryOptions: WaitOptions = {
              ...options,
              crateName: 'monochromatic-file-enforcer',
              shipsReleaseArchives: false,
            };
            const result = await record({ script: {}, waitOptions: libraryOptions });
            expect(result.status).toBe(0);
            expect(result.calls.some(function isRelease(call) {
              return call.args[1]?.includes('/releases/tags/') === true;
            })).toBe(false);
            expect(result.printed).toContain('release monochromatic-file-enforcer-v0.4.10: none, the registry names no GitHub release for the crate');
            expect(result.printed.at(-1)).toBe('PUBLISHED monochromatic-file-enforcer-v0.4.10');
          },
        }),
        it({
          name: 'succeeds for a library alpha on the publish run alone, skipping crates.io and archives',
          fn: async () => {
            const libraryOptions: WaitOptions = {
              ...options,
              crateName: 'monochromatic-file-enforcer',
              version: '0.4.10-alpha.1',
              shipsReleaseArchives: false,
            };
            const result = await record({ script: {}, waitOptions: libraryOptions });
            expect(result.status).toBe(0);
            expect(result.calls.some(function isCurl(call) {
              return call.program === 'curl';
            })).toBe(false);
            expect(result.calls.some(function isRelease(call) {
              return call.args[1]?.includes('/releases/tags/') === true;
            })).toBe(false);
            expect(result.printed.at(-1)).toBe('PUBLISHED monochromatic-file-enforcer-v0.4.10-alpha.1');
          },
        }),
      ],
    }),
  ],
});
