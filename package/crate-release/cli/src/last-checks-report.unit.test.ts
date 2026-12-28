import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  reportLastChecks,
} from './last-checks-report.ts';
import {
  parseGateFailures,
  parseNextestFailures,
  parseNextestSummary,
} from './release-check-logs.ts';
import type { ReleaseCheckSpec, } from './release-checks.ts';
import {
  answered,
  standInRunner,
  type StandInRule,
} from './stand-in-runner.ts';

/**
 One check of a fixture crate.
 */
const check: ReleaseCheckSpec = {
  name: 'release check',
  workflow: 'git-wrapper-release-check.yml',
  calledJobNames: [
    'release gate stages',
    'release checks beside the gate',
    'release check verdict',
  ],
  sources: [
    {
      kind: 'gateLog',
      artifact: 'gate-logs',
      file: 'rented-gate.log',
    },
    {
      kind: 'nextestLog',
      artifact: 'checks-logs',
      file: 'rented-checks.log',
    },
  ],
};

/**
 Make a listed run as GitHub answers it.

 @param over - fields that differ from a finished at 09:00 run of commit `a`

 @returns the run object
 */
function listedRun(over: Readonly<Record<string, unknown>> = {}): Readonly<Record<string, unknown>> {
  return {
    id: 501,
    head_sha: 'a'.repeat(40),
    created_at: '2026-12-28T09:00:00Z',
    status: 'completed',
    conclusion: 'success',
    html_url: 'https://github.com/o/r/actions/runs/501',
    ...over,
  };
}

/**
 Rules for the listing of cargo-publish runs, empty unless overridden.

 @param runs - runs the cargo-publish listing holds

 @returns the stand-in rule
 */
function cargoRuns(runs: readonly unknown[] = []): StandInRule {
  return {
    when: 'workflows/cargo-publish.yml/runs',
    answers: [answered({ workflow_runs: runs })],
  };
}

/**
 Rules for the listing of the check's standalone runs.

 @param runs - runs the listing holds

 @returns the stand-in rule
 */
function checkRuns(runs: readonly unknown[]): StandInRule {
  return {
    when: 'workflows/git-wrapper-release-check.yml/runs',
    answers: [answered({ workflow_runs: runs })],
  };
}

/**
 Run the report with a stand-in GitHub and count.

 @param input - rules, run listing, artifact texts and commit count

 @returns the printed lines and the calls made
 */
async function report({
  rules,
  artifacts = {},
  count = 2,
}: {
  readonly rules: readonly StandInRule[];
  readonly artifacts?: Readonly<Record<string, string>>;
  readonly count?: number;
}): Promise<{
  readonly lines: readonly string[];
  readonly calls: readonly string[];
}> {
  const stand = standInRunner(rules);
  const lines: string[] = [];
  await reportLastChecks({
    checks: [check],
    root: '/work',
    repo: 'o/r',
    targetCommit: 'b'.repeat(40),
    run: stand.run,
    readArtifact: async function readArtifact({ artifact }) {
      return { found: true as const, value: artifacts[artifact] ?? '' };
    },
    countCommitsAfter: async function countCommits() {
      return { found: true as const, value: count };
    },
    print: function record(line) {
      lines.push(line);
    },
  });
  return {
    lines,
    calls: stand.calls,
  };
}

/**
 Artifacts listing of run 501 with both logs unexpired.
 */
const bothArtifacts: StandInRule = {
  when: 'runs/501/artifacts',
  answers: [answered({
    artifacts: [
      {
        name: 'gate-logs',
        expired: false,
      },
      {
        name: 'checks-logs',
        expired: false,
      },
    ],
  })],
};

await describe({
  name: '',
  children: [
    describe({
      name: 'release check log readers',
      children: [
        it({
          name: 'takes red test names from nextest FAIL lines and the last Summary line',
          fn: async () => {
            const log = [
              '1798452131         PASS [   0.1s] ( 1/2) crate passed_one',
              '1798452131         FAIL [   2.3s] ( 413/3411) crate name_one',
              '1798452131         FAIL [   0.3s] ( 617/3411) crate::gate name_two',
              '1798452131         FAIL [   0.3s] ( 617/3411) crate::gate name_two (share missing)',
              '1798452131      Summary [  88.1s] 2 tests run: 0 passed, 2 failed, 0 skipped',
            ].join('\n');
            expect(parseNextestFailures(log)).toEqual(['name_one', 'name_two']);
            expect(parseNextestSummary(log)).toBe('2 tests run: 0 passed, 2 failed, 0 skipped');
          },
        }),
        it({
          name: 'takes red stages and failed PID-namespace controls from the gate log, skipping stages with status 0',
          fn: async () => {
            const log = [
              '1798450624 PID NAMESPACE CONTROL FAILED: control::one (the call exited 1)',
              '1798450624 stage pid-namespace controls: 0.04 s, status 1',
              '1798450624 stage base image: 27.04 s, status 0',
              '1798450624 stage compile: never began, so this gate is not green: earlier stage failed',
              '1798450624 stage suite: 416.35 s, status 100',
            ].join('\n');
            expect(parseGateFailures(log)).toEqual({
              tests: ['control::one'],
              stages: ['pid-namespace controls', 'compile', 'suite'],
            });
          },
        }),
      ],
    }),
    describe({
      name: reportLastChecks.name,
      children: [
        it({
          name: 'prints commit, time, commit count and nothing red for a green run with its link',
          fn: async () => {
            const result = await report({
              rules: [
                checkRuns([listedRun()]),
                cargoRuns(),
              ],
            });
            expect(result.lines).toHaveLength(1);
            const line = result.lines[0] ?? '';
            expect(line).toContain(`commit ${'a'.repeat(40)}`);
            expect(line).toContain('2026-12-28T09:00:00Z');
            expect(line).toContain('2 commits of this package after it');
            expect(line).toContain('nothing red');
            expect(line).toContain('https://github.com/o/r/actions/runs/501');
          },
        }),
        it({
          name: 'names the red tests and the red stage of a red run, with the run link',
          fn: async () => {
            const result = await report({
              rules: [
                checkRuns([listedRun({ conclusion: 'failure' })]),
                cargoRuns(),
                bothArtifacts,
              ],
              artifacts: {
                'gate-logs': '1798450624 stage base image: 27.04 s, status 1\n',
                'checks-logs': [
                  '     FAIL [ 0.3s] (1/2) crate test_one',
                  '     FAIL [ 0.4s] (2/2) crate test_two',
                  '     Summary [ 1.0s] 2 tests run: 0 passed, 2 failed',
                ].join('\n'),
              },
            });
            expect(result.lines).toHaveLength(1);
            const line = result.lines[0] ?? '';
            expect(line).toContain('red tests: test_one, test_two');
            expect(line).toContain('red stages: base image');
            expect(line).toContain('https://github.com/o/r/actions/runs/501');
          },
        }),
        it({
          name: 'takes the newest finished run when a cancelled run is newer than a finished green one',
          fn: async () => {
            const result = await report({
              rules: [
                checkRuns([
                  listedRun({
                    id: 502,
                    conclusion: 'cancelled',
                    created_at: '2026-12-28T10:00:00Z',
                    html_url: 'https://github.com/o/r/actions/runs/502',
                  }),
                  listedRun(),
                ]),
                cargoRuns(),
              ],
            });
            expect(result.lines).toHaveLength(1);
            const line = result.lines[0] ?? '';
            expect(line).toContain('was cancelled');
            expect(line).toContain('runs/502');
            expect(line).not.toContain('runs/501');
            expect(line).not.toContain('nothing red');
          },
        }),
        it({
          name: 'says in one plain line when no finished run exists',
          fn: async () => {
            const result = await report({
              rules: [
                checkRuns([]),
                cargoRuns(),
              ],
            });
            expect(result.lines).toEqual([
              'last release check: no finished run of git-wrapper-release-check.yml or of its called jobs in cargo-publish.yml at GitHub',
            ]);
          },
        }),
        it({
          name: 'says in one plain line when GitHub cannot be asked, and does not throw',
          fn: async () => {
            const result = await report({
              rules: [{
                when: 'workflows/git-wrapper-release-check.yml/runs',
                answers: [{
                  status: 1,
                  stdout: '',
                  stderr: 'gh: Could not resolve host: api.github.com\n',
                }],
              }],
            });
            expect(result.lines).toHaveLength(1);
            expect(result.lines[0]).toContain('could not ask GitHub: gh: Could not resolve host: api.github.com');
          },
        }),
        it({
          name: 'says in one plain line when a red run\'s log artifact is gone',
          fn: async () => {
            const result = await report({
              rules: [
                checkRuns([listedRun({ conclusion: 'failure' })]),
                cargoRuns(),
                {
                  when: 'runs/501/artifacts',
                  answers: [answered({
                    artifacts: [{
                      name: 'gate-logs',
                      expired: true,
                    }],
                  })],
                },
              ],
            });
            expect(result.lines).toHaveLength(1);
            const line = result.lines[0] ?? '';
            expect(line).toContain('runs/501');
            expect(line).toContain('log is gone');
            expect(line).toContain('has expired');
          },
        }),
        it({
          name: 'counts a called check inside a newer cargo-publish run and reads its red names there',
          fn: async () => {
            const calledRun = listedRun({
              id: 700,
              conclusion: 'failure',
              created_at: '2026-12-28T11:00:00Z',
              html_url: 'https://github.com/o/r/actions/runs/700',
            });
            const result = await report({
              rules: [
                checkRuns([listedRun()]),
                cargoRuns([calledRun]),
                {
                  when: 'runs/700/jobs',
                  answers: [answered({
                    jobs: [{
                      id: 701,
                      name: 'release checks beside the gate',
                      status: 'completed',
                      conclusion: 'failure',
                    }],
                  })],
                },
                {
                  when: 'runs/700/artifacts',
                  answers: [answered({
                    artifacts: [
                      {
                        name: 'gate-logs',
                        expired: false,
                      },
                      {
                        name: 'checks-logs',
                        expired: false,
                      },
                    ],
                  })],
                },
              ],
              artifacts: {
                'gate-logs': '1798450624 stage compile: 267.8 s, status 100\n',
                'checks-logs': [
                  '     FAIL [ 0.3s] (1/2) crate called_test',
                  '     Summary [ 1.0s] 1 test run: 0 passed, 1 failed',
                ].join('\n'),
              },
            });
            expect(result.lines).toHaveLength(1);
            const line = result.lines[0] ?? '';
            expect(line).toContain('runs/700');
            expect(line).toContain('called_test');
            expect(line).toContain('compile');
            expect(line).toContain('2 commits of this package after it');
          },
        }),
        it({
          name: 'does nothing for a crate whose checks list is empty',
          fn: async () => {
            let called = false;
            const lines: string[] = [];
            await reportLastChecks({
              checks: [],
              root: '/work',
              run: async function fail() {
                called = true;
                throw new Error('called');
              },
              readArtifact: async function missing() {
                return { found: false, reason: 'missing' };
              },
              countCommitsAfter: async function count() {
                return { found: true, value: 0 };
              },
              print: function record(line) {
                lines.push(line);
              },
            });
            expect(called).toBe(false);
            expect(lines).toEqual([]);
          },
        }),
      ],
    }),
  ],
});
