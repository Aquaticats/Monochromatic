import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { adversarialLines } from './adversarial-fixture.ts';
import {
  failureExitCode,
  releaseWorkflow,
  releaseWorkflowInputs,
} from './constants.ts';
import type { DispatchOptions } from './dispatch-options.ts';
import { dispatchRelease } from './dispatch-run.ts';
import { CrateReleaseError } from './error.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import {
  answered,
  compared,
  refAt,
  refNotFound,
  standInRunner,
  type StandInRule,
  succeeded,
} from './stand-in-runner.ts';

/**
 Options of the fixture dispatch.
 */
const options: DispatchOptions = {
  root: '/repo',
  crate: 'forbidden-strings',
  from: '0.6.0',
  to: '0.6.1',
  note: 'Skip the generated rule sources.',
  dryRun: false,
  hasGithubRelease: true,
};

/**
 Inputs every dispatch sends: the workflow file names them and a dry run adds one more.
 */
const requiredInputCount = Object.keys(releaseWorkflowInputs)
  .filter(function isRequired(name) {
    return (name !== 'dryRun') && (name !== 'buildAndTestOnly');
  }).length;

/**
 The program a crate's dispatch gate runs in these tests, which is neither `git` nor `gh`, so its calls are told apart
 from both.
 */
const gateProgram = 'node';

/**
 The dispatch gate the tests give a crate: the command its release waits for.
 */
const gateCall: ProgramCall = {
  program: gateProgram,
  args: ['bin/host-controls.ts'],
  cwd: '/repo/package/gated/cli',
};

/**
 Default branch the canned remote names, which differs from `main` so a hard-coded branch name fails a test.
 */
const defaultBranch = 'trunk';

/**
 Made-up object names: the head of origin's default branch, and an older commit a person or a gate names.
 */
const originHead = '1'.repeat(40);
const named = '2'.repeat(40);

/**
 A finished program with the given status and output.

 @param status - exit status
 @param stdout - captured standard output
 @param stderr - captured standard error
 @returns the result
 */
function finished({
  status = 0,
  stdout = '',
  stderr = '',
}: {
  readonly status?: number;
  readonly stdout?: string;
  readonly stderr?: string;
} = {}): ProgramResult {
  return { status, stdout, stderr };
}

/**
 A `gh api` listing of the release workflow holding the given run identifiers.

 @param runIds - identifiers of the runs the listing holds

 @returns the finished call
 */
function releaseRunListing(runIds: readonly number[]): ProgramResult {
  return answered({ workflow_runs: runIds.map(function runOf(id) {
    return {
      id,
      head_sha: originHead,
      created_at: '2026-11-11T01:00:30Z',
    };
  }) });
}

/**
 Whether a call reads the release workflow's runs.

 @param call - program call

 @returns true for that listing
 */
function listsReleaseRuns(call: ProgramCall): boolean {
  return (call.program === 'gh')
    && (call.args[0] === 'api')
    && (call.args[1]?.includes(`/actions/workflows/${releaseWorkflow}/runs?`) === true);
}

/**
 What a checkout whose default branch origin holds completely, and a repository with nothing released and no release
 branch, answer to the dispatch.

 @returns the rules, which a test's own rules come before
 */
function usualWorld(): readonly StandInRule[] {
  return [
    {
      when: 'git ls-remote',
      answers: [finished({ stdout: `ref: refs/heads/${defaultBranch}\tHEAD\n${originHead}\tHEAD\n` })],
    },
    {
      when: 'git fetch',
      answers: [succeeded()],
    },
    {
      when: 'git merge-base',
      answers: [succeeded()],
    },
    {
      when: 'git rev-list',
      answers: [succeeded('1\n')],
    },
    {
      when: 'git log',
      answers: [succeeded('abc1234\tAdd the thing\n')],
    },
    {
      when: `git rev-parse --verify refs/remotes/origin/${defaultBranch}`,
      answers: [succeeded(`${originHead}\n`)],
    },
    {
      when: 'git rev-parse --verify HEAD',
      answers: [succeeded(`${originHead}\n`)],
    },
    {
      when: 'git rev-parse --verify',
      answers: [succeeded(`${named}\n`)],
    },
    {
      when: 'git status',
      answers: [succeeded()],
    },
    {
      when: 'gh repo view',
      answers: [succeeded('o/r\n')],
    },
    {
      when: `actions/workflows/${releaseWorkflow}/runs`,
      answers: [
        releaseRunListing([41]),
        releaseRunListing([42]),
      ],
    },
    {
      when: '/compare/',
      answers: [compared({ status: 'ahead' })],
    },
    {
      when: 'release-machinery-generation.json',
      answers: [answered({ generation: 1 })],
    },
    {
      when: 'curl ',
      answers: [answered({ errors: [{ detail: 'crate `forbidden-strings` does not have a version `0.6.1`' }] })],
    },
    {
      when: 'git/ref/tags/',
      answers: [refNotFound],
    },
    {
      when: 'git/matching-refs/',
      answers: [answered([])],
    },
    {
      when: 'git/ref/heads/release/',
      answers: [refNotFound],
    },
    {
      when: '--method=POST',
      answers: [succeeded()],
    },
  ];
}

/**
 What the canned `git` answers for each call the origin check runs, where it differs from a checkout whose default branch
 origin holds completely.
 */
type GitReplies = {
  readonly lsRemote?: ProgramResult;
  readonly fetch?: ProgramResult;
  readonly isAncestor?: ProgramResult;
  readonly revList?: ProgramResult;
  readonly log?: ProgramResult;
};

/**
 The rules of the replies a test gives.

 @param git - the replies
 @returns one rule per reply given
 */
function gitRules(git: GitReplies): readonly StandInRule[] {
  return Object.entries({
    'git ls-remote': git.lsRemote,
    'git fetch': git.fetch,
    'git merge-base': git.isAncestor,
    'git rev-list': git.revList,
    'git log': git.log,
  }).flatMap(function ruleOf([when, answer]) {
    return answer === undefined ? [] : [{
      when,
      answers: [answer],
    }];
  });
}

/**
 Run a dispatch against canned `git`, `gh` and `curl`.

 @param dispatchOptions - options of the run
 @param result - what `gh workflow run` prints and exits with
 @param gate - what the gate program ends with
 @param rules - answers that replace the usual ones
 @param assertSource - stands in for the check of the commit's manifests
 @returns the exit status, every call, the calls that start the workflow, the gate calls and the printed lines
 */
async function record({
  dispatchOptions = options,
  result = finished(),
  gate = finished(),
  git = {},
  rules = [],
  assertSource,
}: {
  readonly dispatchOptions?: DispatchOptions;
  readonly result?: ProgramResult;
  readonly gate?: ProgramResult;
  readonly git?: GitReplies;
  readonly rules?: readonly StandInRule[];
  readonly assertSource?: (commit: string) => Promise<void>;
} = {}) {
  const allCalls: ProgramCall[] = [];
  const printed: string[] = [];
  const sleeps: number[] = [];
  const stand = standInRunner([
    ...rules,
    ...gitRules(git),
    {
      when: 'gh workflow run',
      answers: [result],
    },
    {
      when: `${gateProgram} `,
      answers: [gate],
    },
    ...usualWorld(),
  ]);
  const status = await dispatchRelease({
    options: dispatchOptions,
    generation: 1,
    ...(assertSource === undefined ? {} : { assertSource }),
    run: async function run(call) {
      allCalls.push(call);
      return await stand.run(call);
    },
    print: function print(line) {
      printed.push(line);
    },
    sleep: async function sleep(milliseconds) {
      sleeps.push(milliseconds);
    },
  });
  const calls = allCalls.filter(function startsTheWorkflow(call) {
    return (call.program === 'gh') && (call.args[0] === 'workflow');
  });
  const gateCalls = allCalls.filter(function isGate(call) {
    return call.program === gateProgram;
  });
  return {
    status,
    allCalls,
    lines: stand.calls,
    calls,
    gateCalls,
    printed,
    sleeps,
  };
}

/**
 Run a dispatch that has to be refused by a thrown refusal, and hand back what it said and did.

 @param input - as `record` takes it
 @returns the message and every call made
 */
async function refusal(input: Parameters<typeof record>[0]): Promise<{
  readonly message: string;
  readonly lines: readonly string[];
}> {
  const lines: string[] = [];
  const stand = standInRunner([
    ...(input?.rules ?? []),
    ...usualWorld(),
  ]);
  try {
    await dispatchRelease({
      options: input?.dispatchOptions ?? options,
      generation: 1,
      run: async function run(call) {
        lines.push([call.program, ...call.args].join(' '));
        return await stand.run(call);
      },
      print: function ignore() {},
    });
  }
  catch (error) {
    expect(error).toBeInstanceOf(CrateReleaseError);
    return {
      message: (error as Error).message,
      lines,
    };
  }
  throw new Error('nothing was refused');
}

/**
 The calls that change something on GitHub.

 @param lines - every call
 @returns the writes
 */
function writes(lines: readonly string[]): readonly string[] {
  return lines.filter(function changes(line) {
    return line.includes('--method=') || line.startsWith('gh workflow');
  });
}

await describe({
  name: '',
  children: [
    describe({
      name: dispatchRelease.name,
      children: [
        it({
          name: 'starts the workflow with gh in the repository root and prints the run address',
          fn: async () => {
            const result = await record({
              result: {
                status: 0,
                stdout: '✓ Created workflow_dispatch event for crate-release.yml at main\nhttps://github.com/o/r/actions/runs/42\n',
                stderr: '',
              },
            });
            expect(result.status).toBe(0);
            expect(result.calls).toEqual([
              {
                program: 'gh',
                args: [
                  'workflow',
                  'run',
                  releaseWorkflow,
                  `--raw-field=${releaseWorkflowInputs.crate}=${options.crate}`,
                  `--raw-field=${releaseWorkflowInputs.from}=${options.from}`,
                  `--raw-field=${releaseWorkflowInputs.to}=${options.to}`,
                  `--raw-field=${releaseWorkflowInputs.commit}=${originHead}`,
                  `--raw-field=${releaseWorkflowInputs.note}=${options.note}`,
                ],
                cwd: '/repo',
              },
            ]);
            expect(result.printed).toContain('https://github.com/o/r/actions/runs/42');
            expect(result.printed.at(-1)).toBe('RELEASE STARTED https://github.com/o/r/actions/runs/42');
          },
        }),
        it({
          name: 'prints a copyable command line before it starts the workflow',
          fn: async () => {
            const result = await record();
            expect(result.printed.find(function isGhLine(line) {
              return line.startsWith('$ gh ');
            })).toBe(
              `$ gh workflow run ${releaseWorkflow} --raw-field=${releaseWorkflowInputs.crate}=${options.crate} --raw-field=${releaseWorkflowInputs.from}=${options.from} --raw-field=${releaseWorkflowInputs.to}=${options.to} --raw-field=${releaseWorkflowInputs.commit}=${originHead} '--raw-field=${releaseWorkflowInputs.note}=${options.note}'`,
            );
          },
        }),
        it({
          name: 'names a dry run in the closing line and passes the input',
          fn: async () => {
            const result = await record({
              dispatchOptions: { ...options, dryRun: true },
              result: { status: 0, stdout: 'https://github.com/o/r/actions/runs/7\n', stderr: '' },
            });
            expect(result.calls[0]?.args).toContain(`--raw-field=${releaseWorkflowInputs.dryRun}=true`);
            expect(result.printed.at(-1)).toBe('RELEASE DRY RUN STARTED https://github.com/o/r/actions/runs/7');
          },
        }),
        it({
          name: 'passes build-and-test-only through a dry run and into the wait command',
          fn: async () => {
            const result = await record({
              dispatchOptions: { ...options, dryRun: true, buildAndTestOnly: true },
              result: { status: 0, stdout: '✓ Created workflow_dispatch event for crate-release.yml at main\n', stderr: '' },
              rules: [{
                when: `actions/workflows/${releaseWorkflow}/runs`,
                answers: [
                  releaseRunListing([41]),
                  releaseRunListing([42]),
                ],
              }],
            });
            expect(result.calls[0]?.args).toContain(`--raw-field=${releaseWorkflowInputs.buildAndTestOnly}=true`);
            expect(result.printed.join('\n')).toContain(`crate-release-await --crate ${options.crate} --dry-run --build-and-test-only 42 ${options.to}`);
          },
        }),
        it({
          name: 'passes the repository to gh when one is named',
          fn: async () => {
            const result = await record({ dispatchOptions: { ...options, repo: 'o/r' } });
            expect(result.calls[0]?.args).toContain('--repo=o/r');
          },
        }),
        it({
          name: 'finds the run it started when gh printed no address, and shows the wait command',
          fn: async () => {
            const result = await record({
              result: { status: 0, stdout: '✓ Created workflow_dispatch event for crate-release.yml at main\n', stderr: '' },
              rules: [{
                when: `actions/workflows/${releaseWorkflow}/runs`,
                answers: [
                  releaseRunListing([41]),
                  releaseRunListing([42]),
                ],
              }],
            });
            expect(result.status).toBe(0);
            const text = result.printed.join('\n');
            expect(text).toContain('https://github.com/o/r/actions/runs/42');
            expect(text).not.toContain('/actions/runs/41');
            expect(text).toContain(`crate-release-await --crate ${options.crate} 42 ${options.to}`);
            expect(result.printed.at(-1)).toBe('RELEASE STARTED https://github.com/o/r/actions/runs/42');
          },
        }),
        it({
          name: 'does not ask a lookup read again when GitHub answers no, and reports that the run is unknown',
          fn: async () => {
            const result = await record({
              result: {
                status: 1,
                stdout: '',
                stderr: 'Post "https://api.github.com/repos/o/r/actions/workflows/crate-release.yml/dispatches": dial tcp 140.82.121.4:443: i/o timeout\n',
              },
              rules: [{
                when: `actions/workflows/${releaseWorkflow}/runs`,
                answers: [{ status: 1, stdout: '', stderr: 'gh: Not Found (HTTP 404)\n' }],
              }],
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.lines.filter(function isDispatch(line) {
              return line.includes('gh workflow run');
            })).toHaveLength(1);
            expect(result.lines.filter(function isLookup(line) {
              return line.includes('/runs?');
            })).toHaveLength(1);
            expect(result.sleeps).toEqual([]);
            expect(result.printed.join('\n')).toContain('UNKNOWN');
            expect(result.printed.join('\n')).toContain('gh: Not Found (HTTP 404)');
          },
        }),
        it({
          name: 'shows what gh said, names the workflow and returns the failure status when gh refuses',
          fn: async () => {
            const result = await record({
              result: { status: 1, stdout: '', stderr: "could not find any workflows named crate-release.yml\n" },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed).toContain('could not find any workflows named crate-release.yml');
            expect(result.printed.at(-1)).toBe(`FAILED ${releaseWorkflow} was not started (gh exited 1)`);
            expect(result.printed.some(function isStarted(line) {
              return line.startsWith('RELEASE STARTED');
            })).toBe(false);
            expect(result.lines.filter(function isDispatch(line) {
              return line.includes('gh workflow run');
            })).toHaveLength(1);
            const dispatchAt = result.allCalls.findIndex(function isDispatch(call) {
              return (call.program === 'gh') && (call.args[0] === 'workflow');
            });
            expect(result.allCalls.slice(dispatchAt + 1).filter(listsReleaseRuns)).toEqual([]);
          },
        }),
        it({
          name: 'does not send the dispatch again when its answer is lost, finds the run it may have started and names it with the wait command',
          fn: async () => {
            const result = await record({
              result: {
                status: 1,
                stdout: '',
                stderr: 'Post "https://api.github.com/repos/o/r/actions/workflows/crate-release.yml/dispatches": dial tcp 140.82.121.4:443: i/o timeout\n',
              },
              rules: [{
                when: `actions/workflows/${releaseWorkflow}/runs`,
                answers: [
                  releaseRunListing([41]),
                  releaseRunListing([42]),
                ],
              }],
            });
            expect(result.status).toBe(0);
            expect(result.lines.filter(function isDispatch(line) {
              return line.includes('gh workflow run');
            })).toHaveLength(1);
            const text = result.printed.join('\n');
            expect(text).toContain('unknown');
            expect(text).toContain('https://github.com/o/r/actions/runs/42');
            expect(text).toContain(`crate-release-await --crate ${options.crate} 42 ${options.to}`);
            expect(result.printed.at(-1)).toBe('RELEASE STARTED https://github.com/o/r/actions/runs/42');
          },
        }),
        it({
          name: 'asks a lookup read that got no answer again with growing pauses, so a lost dispatch answer still names the run it started',
          fn: async () => {
            const unreachable: ProgramResult = {
              status: 1,
              stdout: '',
              stderr: 'net/http: TLS handshake timeout',
            };
            const result = await record({
              result: {
                status: 1,
                stdout: '',
                stderr: 'Post "https://api.github.com/repos/o/r/actions/workflows/crate-release.yml/dispatches": dial tcp 140.82.121.4:443: i/o timeout\n',
              },
              rules: [{
                when: `actions/workflows/${releaseWorkflow}/runs`,
                answers: [
                  releaseRunListing([41]),
                  unreachable,
                  unreachable,
                  releaseRunListing([42]),
                ],
              }],
            });
            expect(result.status).toBe(0);
            expect(result.lines.filter(function isDispatch(line) {
              return line.includes('gh workflow run');
            })).toHaveLength(1);
            expect(result.sleeps.length).toBe(2);
            expect(result.sleeps[0]).toBeGreaterThan(0);
            expect(result.sleeps[1]).toBe((result.sleeps[0] ?? 0) * 2);
            expect(result.printed.join('\n')).toContain('https://github.com/o/r/actions/runs/42');
          },
        }),
        it({
          name: 'says what is unknown and shows the wait command when no run appears after a lost dispatch answer',
          fn: async () => {
            const result = await record({
              result: {
                status: 1,
                stdout: '',
                stderr: 'Post "https://api.github.com/repos/o/r/actions/workflows/crate-release.yml/dispatches": context deadline exceeded\n',
              },
              rules: [{
                when: `actions/workflows/${releaseWorkflow}/runs`,
                answers: [answered({ workflow_runs: [] })],
              }],
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.lines.filter(function isDispatch(line) {
              return line.includes('gh workflow run');
            })).toHaveLength(1);
            const lookups = result.lines.filter(function isLookup(line) {
              return line.includes('/runs?');
            });
            expect(lookups.length).toBeGreaterThan(2);
            expect(result.sleeps.length).toBe(lookups.length - 2);
            expect(result.sleeps[1]).toBe((result.sleeps[0] ?? 0) * 2);
            const text = result.printed.join('\n');
            expect(text).toContain('UNKNOWN');
            expect(text).toContain(`gh run list --workflow=${releaseWorkflow} --limit=1`);
            expect(text).toContain(`crate-release-await --crate ${options.crate}`);
          },
        }),
        it({
          name: 'does not list runs after a dispatch whose answer names the run, and reads the listing once before it',
          fn: async () => {
            const result = await record({
              result: {
                status: 0,
                stdout: 'https://github.com/o/r/actions/runs/42\n',
                stderr: '',
              },
            });
            const dispatchAt = result.allCalls.findIndex(function isDispatch(call) {
              return (call.program === 'gh') && (call.args[0] === 'workflow');
            });
            expect(result.allCalls.slice(0, dispatchAt).filter(listsReleaseRuns)).toHaveLength(1);
            expect(result.allCalls.slice(dispatchAt + 1).filter(listsReleaseRuns)).toEqual([]);
          },
        }),
        it({
          name: 'names no run when a lost dispatch answer lists only an older run that was there before it',
          fn: async () => {
            const result = await record({
              result: {
                status: 1,
                stdout: '',
                stderr: 'Post "https://api.github.com/repos/o/r/actions/workflows/crate-release.yml/dispatches": dial tcp 140.82.121.4:443: i/o timeout\n',
              },
              rules: [{
                when: `actions/workflows/${releaseWorkflow}/runs`,
                answers: [releaseRunListing([41])],
              }],
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.lines.filter(function isDispatch(line) {
              return line.includes('gh workflow run');
            })).toHaveLength(1);
            const text = result.printed.join('\n');
            expect(text).not.toContain('/actions/runs/41');
            expect(text).toContain('UNKNOWN');
            expect(text).toContain(`gh run list --workflow=${releaseWorkflow} --limit=1`);
          },
        }),
        it({
          name: 'names the new run when it appears on the second look after the older run',
          fn: async () => {
            const result = await record({
              result: {
                status: 1,
                stdout: '',
                stderr: 'Post "https://api.github.com/repos/o/r/actions/workflows/crate-release.yml/dispatches": dial tcp 140.82.121.4:443: i/o timeout\n',
              },
              rules: [{
                when: `actions/workflows/${releaseWorkflow}/runs`,
                answers: [
                  releaseRunListing([41]),
                  releaseRunListing([41]),
                  releaseRunListing([41, 42]),
                ],
              }],
            });
            expect(result.status).toBe(0);
            expect(result.lines.filter(function isDispatch(line) {
              return line.includes('gh workflow run');
            })).toHaveLength(1);
            expect(result.sleeps.length).toBe(1);
            expect(result.sleeps[0]).toBeGreaterThan(0);
            const text = result.printed.join('\n');
            expect(text).toContain('https://github.com/o/r/actions/runs/42');
            expect(text).not.toContain('/actions/runs/41');
          },
        }),
        it({
          name: 'names no older run when gh printed no address and the listing holds only that older run',
          fn: async () => {
            const result = await record({
              result: {
                status: 0,
                stdout: '✓ Created workflow_dispatch event for crate-release.yml at main\n',
                stderr: '',
              },
              rules: [{
                when: `actions/workflows/${releaseWorkflow}/runs`,
                answers: [releaseRunListing([41])],
              }],
            });
            expect(result.status).toBe(0);
            const text = result.printed.join('\n');
            expect(text).not.toContain('/actions/runs/41');
            expect(text).toContain(`gh run list --workflow=${releaseWorkflow} --limit=1`);
          },
        }),
        it({
          name: 'says the run cannot be told when the listing before the dispatch got no answer',
          fn: async () => {
            const result = await record({
              result: {
                status: 1,
                stdout: '',
                stderr: 'Post "https://api.github.com/repos/o/r/actions/workflows/crate-release.yml/dispatches": dial tcp 140.82.121.4:443: i/o timeout\n',
              },
              rules: [{
                when: `actions/workflows/${releaseWorkflow}/runs`,
                answers: [
                  {
                    status: 1,
                    stdout: '',
                    stderr: 'net/http: TLS handshake timeout',
                  },
                  releaseRunListing([42]),
                ],
              }],
            });
            expect(result.status).toBe(failureExitCode);
            const text = result.printed.join('\n');
            expect(text).toContain('cannot be told');
            expect(text).toContain(`gh run list --workflow=${releaseWorkflow} --limit=1`);
            expect(text).not.toContain('/actions/runs/42');
          },
        }),
        //region Origin containment before the dispatch

        describe({
          name: 'origin containment check',
          children: [
            it({
              name: 'dispatches when origin holds every commit of the local default branch, after fetching it',
              fn: async () => {
                const result = await record();
                expect(result.status).toBe(0);
                expect(result.calls).toHaveLength(1);
                expect(result.allCalls.filter(function isGit(call) {
                  return call.program === 'git';
                }).map(function subcommandOf(call) {
                  return call.args[0];
                })).toEqual([
                  'ls-remote',
                  'fetch',
                  'merge-base',
                  'rev-parse',
                ]);
                expect(result.allCalls.at(-1)?.args[0]).toBe('api');
                expect(result.calls.at(-1)?.args[0]).toBe('workflow');
                expect(result.allCalls.every(function inRoot(call) {
                  return call.cwd === options.root;
                })).toBe(true);
              },
            }),
            it({
              name: 'names the default branch origin reports instead of assuming main',
              fn: async () => {
                const result = await record();
                const fetchCall = result.allCalls.find(function isFetch(call) {
                  return call.args[0] === 'fetch';
                });
                const ancestorCall = result.allCalls.find(function isAncestor(call) {
                  return call.args[0] === 'merge-base';
                });
                expect(fetchCall?.args.join(' ')).toContain(`refs/heads/${defaultBranch}:refs/remotes/origin/${defaultBranch}`);
                expect(fetchCall?.args.join(' ')).not.toContain('main');
                expect(ancestorCall?.args).toEqual([
                  'merge-base',
                  '--is-ancestor',
                  `refs/heads/${defaultBranch}`,
                  `refs/remotes/origin/${defaultBranch}`,
                ]);
              },
            }),
            it({
              name: 'refuses before gh when origin lacks one commit, naming it and both ways out',
              fn: async () => {
                const result = await record({
                  git: {
                    isAncestor: finished({ status: 1 }),
                    revList: finished({ stdout: '1\n' }),
                    log: finished({ stdout: 'abc1234\tFix the release note\n' }),
                  },
                });
                const text = result.printed.join('\n');
                expect(result.status).toBe(failureExitCode);
                expect(result.calls).toHaveLength(0);
                expect(text).toContain(`REFUSED ${releaseWorkflow} was not started`);
                expect(text).toContain(`1 commit of local ${defaultBranch} that origin/${defaultBranch} does not have`);
                expect(text).toContain('abc1234 Fix the release note');
                expect(text).toContain('wait for auto-push');
                expect(text).toContain(`git push origin ${defaultBranch}`);
                expect(text).toContain('same release command again');
                expect(text).toContain('crates.io');
              },
            }),
            it({
              name: 'refuses before gh when origin lacks several commits, counting them and naming the newest',
              fn: async () => {
                const lacking = 3;
                const result = await record({
                  git: {
                    isAncestor: finished({ status: 1 }),
                    revList: finished({ stdout: `${String(lacking)}\n` }),
                    log: finished({ stdout: 'def5678\tNewest local commit\n' }),
                  },
                });
                const text = result.printed.join('\n');
                expect(result.status).toBe(failureExitCode);
                expect(result.calls).toHaveLength(0);
                expect(text).toContain(`${String(lacking)} commits of local ${defaultBranch} that origin/${defaultBranch} do not have`);
                expect(text).toContain('def5678 Newest local commit');
              },
            }),
            it({
              name: 'refuses a dry run too, because its run also builds origin',
              fn: async () => {
                const result = await record({
                  dispatchOptions: { ...options, dryRun: true },
                  git: { isAncestor: finished({ status: 1 }) },
                });
                expect(result.status).toBe(failureExitCode);
                expect(result.calls).toHaveLength(0);
              },
            }),
            it({
              name: 'refuses before gh and shows git\'s own message when the fetch fails',
              fn: async () => {
                const gitMessage = 'fatal: unable to access \'https://github.com/o/r.git/\': Could not resolve host: github.com';
                const result = await record({
                  git: { fetch: finished({ status: 128, stderr: `${gitMessage}\n` }) },
                });
                const text = result.printed.join('\n');
                expect(result.status).toBe(failureExitCode);
                expect(result.calls).toHaveLength(0);
                expect(text).toContain(gitMessage);
                expect(text).toContain('could not be checked');
                expect(text).toContain('same release command again');
                expect(result.allCalls.some(function isAncestorCheck(call) {
                  return call.args[0] === 'merge-base';
                })).toBe(false);
              },
            }),
            it({
              name: 'refuses before gh and shows git\'s message when origin names no default branch',
              fn: async () => {
                const gitMessage = 'fatal: could not read from remote repository.';
                const result = await record({
                  git: { lsRemote: finished({ status: 128, stderr: `${gitMessage}\n` }) },
                });
                expect(result.status).toBe(failureExitCode);
                expect(result.calls).toHaveLength(0);
                expect(result.printed.join('\n')).toContain(gitMessage);
                expect(result.printed.join('\n')).toContain('could not be checked');
              },
            }),
            it({
              name: 'refuses before gh when origin answers without a default branch line',
              fn: async () => {
                const result = await record({
                  git: { lsRemote: finished({ stdout: '' }) },
                });
                expect(result.status).toBe(failureExitCode);
                expect(result.calls).toHaveLength(0);
                expect(result.printed.join('\n')).toContain('could not be checked');
              },
            }),
            it({
              name: 'refuses before gh when the containment test itself fails, as for a missing local branch',
              fn: async () => {
                const gitMessage = 'fatal: Not a valid object name refs/heads/trunk';
                const result = await record({
                  git: { isAncestor: finished({ status: 128, stderr: `${gitMessage}\n` }) },
                });
                expect(result.status).toBe(failureExitCode);
                expect(result.calls).toHaveLength(0);
                expect(result.printed.join('\n')).toContain(gitMessage);
                expect(result.printed.join('\n')).toContain('could not be checked');
              },
            }),
            it({
              name: 'refuses before gh when the missing commits cannot be counted',
              fn: async () => {
                const gitMessage = 'fatal: bad revision';
                const result = await record({
                  git: {
                    isAncestor: finished({ status: 1 }),
                    revList: finished({ status: 128, stderr: `${gitMessage}\n` }),
                  },
                });
                expect(result.status).toBe(failureExitCode);
                expect(result.calls).toHaveLength(0);
                expect(result.printed.join('\n')).toContain(gitMessage);
              },
            }),
          ],
        }),

        //endregion Origin containment before the dispatch

        //region The crate's own release gate

        describe({
          name: 'dispatch gate',
          children: [
            it({
              name: 'waits for the gate of the crate and names the command before the workflow is started',
              fn: async () => {
                const gateOutput = 'Waiting for the btrfs controls on this host: pants --no-pantsd run //package/git-policy/cli:native.test.host.btrfs';
                const result = await record({
                  dispatchOptions: { ...options, dispatchGate: gateCall },
                  gate: { status: 0, stdout: `${gateOutput}\n`, stderr: '' },
                });
                expect(result.status).toBe(0);
                expect(result.gateCalls).toEqual([gateCall]);
                expect(result.allCalls.indexOf(gateCall)).toBeLessThan(result.allCalls.indexOf(result.calls[0] ?? gateCall));
                const text = result.printed.join('\n');
                expect(text).toContain(`Waiting for node bin/host-controls.ts`);
                expect(text).toContain(gateOutput);
                expect(result.printed.at(-1)).toContain('RELEASE STARTED');
              },
            }),
            it({
              name: 'refuses before gh when the gate exits nonzero, showing what the gate printed',
              fn: async () => {
                const gateRefusal = 'REFUSED the wrapper release: the btrfs controls on this host did not pass';
                const result = await record({
                  dispatchOptions: { ...options, dispatchGate: gateCall },
                  gate: { status: 1, stdout: '', stderr: `${gateRefusal}\n` },
                });
                expect(result.status).toBe(failureExitCode);
                expect(result.calls).toHaveLength(0);
                const text = result.printed.join('\n');
                expect(text).toContain(gateRefusal);
                expect(text).toContain(`REFUSED ${releaseWorkflow} was not started`);
                expect(text).toContain('node bin/host-controls.ts exited 1');
                expect(text).not.toContain('RELEASE STARTED');
              },
            }),
            it({
              name: 'skips the gate for a dry run and says the dry run proves nothing about it',
              fn: async () => {
                const result = await record({
                  dispatchOptions: {
                    ...options,
                    dryRun: true,
                    dispatchGate: gateCall,
                  },
                  result: { status: 0, stdout: 'https://github.com/o/r/actions/runs/7\n', stderr: '' },
                });
                expect(result.status).toBe(0);
                expect(result.gateCalls).toHaveLength(0);
                expect(result.calls).toHaveLength(1);
                expect(result.printed.join('\n')).toContain('RELEASE DRY RUN: not running node bin/host-controls.ts');
              },
            }),
            it({
              name: 'skips the gate for an alpha and says a real release of one does not wait for it either',
              fn: async () => {
                const result = await record({
                  dispatchOptions: {
                    ...options,
                    to: '0.6.1-alpha.11',
                    dispatchGate: gateCall,
                  },
                  result: { status: 0, stdout: 'https://github.com/o/r/actions/runs/8\n', stderr: '' },
                });
                expect(result.status).toBe(0);
                expect(result.gateCalls).toHaveLength(0);
                expect(result.calls).toHaveLength(1);
                const text = result.printed.join('\n');
                expect(text).toContain('no dispatch gate: an alpha release does not wait for node bin/host-controls.ts');
                expect(text).not.toContain('Waiting for node bin/host-controls.ts');
                expect(result.printed.at(-1)).toBe('RELEASE STARTED https://github.com/o/r/actions/runs/8');
              },
            }),
            it({
              name: 'tells the truth in an alpha dry run: it claims no missing evidence about a gate a real alpha skips',
              fn: async () => {
                const result = await record({
                  dispatchOptions: {
                    ...options,
                    to: '0.6.1-alpha.11',
                    dryRun: true,
                    dispatchGate: gateCall,
                  },
                  result: { status: 0, stdout: 'https://github.com/o/r/actions/runs/9\n', stderr: '' },
                });
                expect(result.status).toBe(0);
                expect(result.gateCalls).toHaveLength(0);
                const text = result.printed.join('\n');
                expect(text).toContain('no dispatch gate: an alpha release does not wait for node bin/host-controls.ts');
                expect(text).not.toContain('proves nothing about it');
                expect(result.printed.at(-1)).toBe('RELEASE DRY RUN STARTED https://github.com/o/r/actions/runs/9');
              },
            }),
            it({
              name: 'still waits for the gate of a beta, a release candidate and a plain number',
              fn: async () => {
                const runs = await Promise.all(['0.6.1-beta.1', '0.6.1-rc.1', '0.6.1', '0.6.1-dev.1'].map(async function dispatched(to) {
                  return await record({
                    dispatchOptions: {
                      ...options,
                      to,
                      dispatchGate: gateCall,
                    },
                  });
                }));
                for (const result of runs) {
                  expect(result.status).toBe(0);
                  expect(result.gateCalls).toEqual([gateCall]);
                  expect(result.printed.join('\n')).toContain('Waiting for node bin/host-controls.ts');
                }
              },
            }),
            it({
              name: 'runs the gate through the streaming runner when the caller supplies one, so an hour of controls stays visible',
              fn: async () => {
                /**
                 The call the gate runner received, which is the gate's own command.
                 */
                const streamed: ProgramCall[] = [];
                const printed: string[] = [];
                const stand = standInRunner([
                  {
                    when: 'gh workflow run',
                    answers: [succeeded()],
                  },
                  ...usualWorld(),
                ]);
                const status = await dispatchRelease({
                  options: { ...options, dispatchGate: gateCall },
                  generation: 1,
                  run: stand.run,
                  runGate: async function runGate(call) {
                    streamed.push(call);
                    return { status: 0, stdout: '', stderr: '' };
                  },
                  print: function print(line) {
                    printed.push(line);
                  },
                });
                expect(status).toBe(0);
                expect(streamed).toEqual([gateCall]);
                expect(printed.at(-1)).toContain('RELEASE STARTED');
              },
            }),
            it({
              name: 'refuses before the gate when the checkout is not at the commit released, because the gate would test another source',
              fn: async () => {
                const result = await record({
                  dispatchOptions: { ...options, commit: named, dispatchGate: gateCall },
                });
                expect(result.status).toBe(failureExitCode);
                expect(result.gateCalls).toHaveLength(0);
                expect(writes(result.lines)).toEqual([]);
                const text = result.printed.join('\n');
                expect(text).toContain(originHead);
                expect(text).toContain(`git switch --detach ${named}`);
              },
            }),
            it({
              name: 'refuses before the gate when the checkout holds uncommitted changes to tracked files',
              fn: async () => {
                const result = await record({
                  dispatchOptions: { ...options, dispatchGate: gateCall },
                  rules: [{
                    when: 'git status',
                    answers: [succeeded(' M package/forbidden-strings/cli/src/main.rs\n')],
                  }],
                });
                expect(result.status).toBe(failureExitCode);
                expect(result.gateCalls).toHaveLength(0);
                expect(result.printed.join('\n')).toContain('package/forbidden-strings/cli/src/main.rs');
              },
            }),
            it({
              name: 'refuses after the gate when the checkout moved while it ran',
              fn: async () => {
                const result = await record({
                  dispatchOptions: { ...options, dispatchGate: gateCall },
                  rules: [{
                    when: 'git rev-parse --verify HEAD',
                    answers: [
                      succeeded(`${originHead}\n`),
                      succeeded(`${named}\n`),
                    ],
                  }],
                });
                expect(result.status).toBe(failureExitCode);
                expect(result.gateCalls).toHaveLength(1);
                expect(writes(result.lines)).toEqual([]);
              },
            }),
            it({
              name: 'asks nothing about the checkout for an alpha, whose gate does not run',
              fn: async () => {
                const result = await record({
                  dispatchOptions: { ...options, commit: named, to: '0.6.1-alpha.11', dispatchGate: gateCall },
                });
                expect(result.status).toBe(0);
                expect(result.lines.filter(function asksStatus(line) {
                  return line.startsWith('git status') || line.startsWith('git rev-parse --verify HEAD');
                })).toEqual([]);
              },
            }),
            it({
              name: 'starts the workflow without a gate when the crate names none',
              fn: async () => {
                const result = await record();
                expect(result.status).toBe(0);
                expect(result.gateCalls).toHaveLength(0);
                expect(result.calls).toHaveLength(1);
              },
            }),
          ],
        }),

        //endregion The crate's own release gate

        //region The commit released

        describe({
          name: 'the commit released',
          children: [
            it({
              name: 'is the head of the default branch at the dispatch, fixed then as a commit',
              fn: async () => {
                const result = await record();
                expect(result.calls[0]?.args).toContain(`--raw-field=${releaseWorkflowInputs.commit}=${originHead}`);
              },
            }),
            it({
              name: 'is the one named, although the local default branch holds commits origin lacks and origin moved on in the crate',
              fn: async () => {
                const result = await record({
                  dispatchOptions: { ...options, commit: 'abc1234' },
                  git: { isAncestor: finished({ status: 1 }) },
                  rules: [{
                    when: `compare/${named}...${originHead}`,
                    answers: [compared({
                      status: 'ahead',
                      files: ['package/forbidden-strings/cli/Cargo.toml', 'package/forbidden-strings/cli/src/main.rs'],
                    })],
                  }],
                });
                expect(result.status).toBe(0);
                expect(result.lines).toContain('git rev-parse --verify abc1234^{commit}');
                expect(result.calls[0]?.args).toContain(`--raw-field=${releaseWorkflowInputs.commit}=${named}`);
              },
            }),
            it({
              name: 'gets the branch release/<crate>-<version> before the workflow is started',
              fn: async () => {
                const result = await record({ dispatchOptions: { ...options, commit: named } });
                expect(writes(result.lines)[0]).toBe(
                  `gh api repos/o/r/git/refs --method=POST --raw-field=ref=refs/heads/release/forbidden-strings-0.6.1 --raw-field=sha=${named}`,
                );
                expect(writes(result.lines)[1]).toContain('gh workflow run');
              },
            }),
            it({
              name: 'gets the branches of a dry run and no release branch in a dry run',
              fn: async () => {
                const result = await record({ dispatchOptions: { ...options, commit: named, dryRun: true } });
                expect(writes(result.lines).join('\n')).toContain('refs/heads/release/dry-run-forbidden-strings-0.6.1');
                expect(writes(result.lines).join('\n')).toContain('refs/heads/release/dry-run-target-forbidden-strings-0.6.1');
                expect(writes(result.lines).join('\n')).not.toContain('refs/heads/release/forbidden-strings-0.6.1');
              },
            }),
            it({
              name: 'is refused when the default branch does not hold it, and nothing is made or started',
              fn: async () => {
                const { message, lines } = await refusal({
                  dispatchOptions: { ...options, commit: named },
                  rules: [{
                    when: '/compare/',
                    answers: [compared({ status: 'diverged' })],
                  }],
                });
                expect(message).toContain(`${named} is not on ${defaultBranch}`);
                expect(writes(lines)).toEqual([]);
              },
            }),
            it({
              name: 'is refused when the checkout holds no such commit',
              fn: async () => {
                const result = await record({
                  dispatchOptions: { ...options, commit: 'nope' },
                  rules: [{
                    when: 'git rev-parse --verify nope',
                    answers: [finished({ status: 128, stderr: 'fatal: Needed a single revision' })],
                  }],
                });
                expect(result.status).toBe(failureExitCode);
                expect(result.calls).toHaveLength(0);
                expect(result.printed.join('\n')).toContain('no commit nope');
              },
            }),
            it({
              name: 'is refused for a version released already, before the gate runs and before anything is made',
              fn: async () => {
                const { message, lines } = await refusal({
                  dispatchOptions: { ...options, dispatchGate: gateCall },
                  rules: [{
                    when: 'git/ref/tags/',
                    answers: [refAt(named)],
                  }],
                });
                expect(message).toContain('forbidden-strings-v0.6.1');
                expect(lines.some(function ranTheGate(line) {
                  return line.startsWith(gateProgram);
                })).toBe(false);
                expect(writes(lines)).toEqual([]);
              },
            }),
            it({
              name: 'has its manifests checked as it holds them, not as the checkout does',
              fn: async () => {
                const checked: string[] = [];
                await record({
                  dispatchOptions: { ...options, commit: named },
                  assertSource: async (commit) => {
                    checked.push(commit);
                  },
                });
                expect(checked).toEqual([named]);
              },
            }),
            it({
              name: 'is dispatched on the branch --ref names and has to be on it',
              fn: async () => {
                const result = await record({
                  dispatchOptions: { ...options, dryRun: true, ref: 'feat/release-steps' },
                  rules: [{
                    when: 'git rev-parse --verify refs/remotes/origin/feat/release-steps',
                    answers: [succeeded(`${originHead}\n`)],
                  }],
                });
                expect(result.status).toBe(0);
                expect(result.lines.join('\n')).toContain('refs/heads/feat/release-steps:refs/remotes/origin/feat/release-steps');
                expect(result.calls[0]?.args).toContain('--ref=feat/release-steps');
                expect(result.lines.filter(function asksContainment(line) {
                  return line.startsWith('git merge-base');
                })).toEqual([]);
              },
            }),
          ],
        }),

        //endregion The commit released

        ...adversarialLines.map(function noteCase(note) {
          return it({
            name: `passes the note ${JSON.stringify(note)} to gh as one argument`,
            fn: async () => {
              const result = await record({ dispatchOptions: { ...options, note } });
              expect(result.calls[0]?.args.at(-1)).toBe(`--raw-field=${releaseWorkflowInputs.note}=${note}`);
              expect(result.calls[0]?.args).toHaveLength(3 + requiredInputCount);
            },
          });
        }),
      ],
    }),
  ],
});
