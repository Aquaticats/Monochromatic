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
} from './release-check-logs.ts';
import type { ReleaseCheckSpec, } from './release-checks.ts';
import {
  answered,
  standInRunner,
  type StandInRule,
} from './stand-in-runner.ts';

/**
 One release check of the fixture crate.
 */
const check: ReleaseCheckSpec = {
  name: 'release check',
  workflow: 'git-wrapper-release-check.yml',
  calledJobNames: [
    'release gate stages',
    'release checks beside the gate',
    'release check verdict',
  ],
  verdictJob: 'release check verdict',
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
 The commit the release is prepared from.
 */
const target = 'b'.repeat(40);

/**
 One listed run of a commit.
 */
const runA = 'a'.repeat(40);
const runB = 'c'.repeat(40);

/**
 Make a listed run as GitHub answers it.

 @param over - fields that differ from a finished green run

 @returns the run object
 */
function listedRun(over: Readonly<Record<string, unknown>> = {}): Readonly<Record<string, unknown>> {
  return {
    id: 501,
    head_sha: runA,
    created_at: '2026-12-28T09:00:00Z',
    status: 'completed',
    conclusion: 'success',
    html_url: 'https://github.com/o/r/actions/runs/501',
    ...over,
  };
}

/**
 Rules for one check's standalone workflow runs.

 @param runs - the listed runs

 @returns the rule
 */
function checkRuns(runs: readonly unknown[]): StandInRule {
  return {
    when: 'workflows/git-wrapper-release-check.yml/runs',
    answers: [answered({ workflow_runs: runs })],
  };
}

/**
 Rules for the cargo-publish run listing.

 @returns the rule
 */
function cargoRuns(): StandInRule {
  return {
    when: 'workflows/cargo-publish.yml/runs',
    answers: [answered({ workflow_runs: [] })],
  };
}

/**
 Rules for the jobs of one run.

 @param runId - run identifier

 @param conclusion - verdict job conclusion

 @returns the rule
 */
function runJobs(runId: number, conclusion = 'success'): StandInRule {
  return {
    when: `runs/${String(runId)}/jobs`,
    answers: [answered({
      total_count: 1,
      jobs: [{
        id: 900,
        name: 'release check verdict',
        status: 'completed',
        conclusion,
      }],
    })],
  };
}

/**
 A compare answer.

 @param checked - checked commit

 @param status - ahead, identical, behind or diverged

 @returns the rule
 */
function comparison(checked: string, status: string): StandInRule {
  return {
    when: `compare/${checked}...${target}`,
    answers: [answered({ status })],
  };
}

/**
 Rules for the package commits endpoint.

 @param count - commits in its one short page

 @returns the rule
 */
function packageCommits(count: number): StandInRule {
  return {
    when: 'commits?',
    answers: [answered(Array.from(
      { length: count },
      function commitAt() {
        return {};
      },
    ))],
  };
}

/**
 Run the report with a stand-in GitHub and artifact reader.

 @param input - rules and artifact texts

 @returns the printed lines
 */
async function report({
  rules,
  artifacts = {},
}: {
  readonly rules: readonly StandInRule[];
  readonly artifacts?: Readonly<Record<string, string>>;
}): Promise<readonly string[]> {
  const stand = standInRunner(rules);
  const lines: string[] = [];
  await reportLastChecks({
    checks: [check],
    root: '/work',
    repo: 'o/r',
    targetCommit: target,
    crateDirectory: 'package/git-policy/cli',
    run: stand.run,
    readArtifact: async function readArtifact({ artifact }) {
      const text = artifacts[artifact];
      return text === undefined
        ? { found: false as const, reason: `artifact ${artifact} is gone` }
        : { found: true as const, value: text };
    },
    print: function record(line) {
      lines.push(line);
    },
  });
  return lines;
}

/**
 Red log texts.
 */
const redLogs = {
  'gate-logs': '1798450624 stage base image: 27.04 s, status 1\n',
  'checks-logs': [
    '     FAIL [ 0.3s] (1/2) crate test_one',
    '     FAIL [ 0.4s] (2/2) crate test_two',
    '     Summary [ 1.0s] 2 tests run: 0 passed, 2 failed',
  ].join('\n'),
};

await describe({
  name: '',
  children: [
    describe({
      name: 'release check log readers',
      children: [
        it({
          name: 'reads nextest FAIL names and gate failure stages',

          fn: async () => {
            expect(parseNextestFailures(redLogs['checks-logs'])).toEqual(['test_one', 'test_two']);
            expect(parseGateFailures(redLogs['gate-logs'])).toEqual({
              tests: [],
              stages: ['base image'],
            });
          },
        }),
      ],
    }),
    describe({
      name: reportLastChecks.name,
      children: [
        it({
          name: 'steps over a newer cancelled run and reports the red run before it',
          fn: async () => {
            const lines = await report({
              rules: [
                checkRuns([
                  listedRun({
                    id: 502,
                    head_sha: runB,
                    conclusion: 'cancelled',
                    created_at: '2026-12-28T10:00:00Z',
                    html_url: 'https://github.com/o/r/actions/runs/502',
                  }),
                  listedRun({ conclusion: 'failure' }),
                ]),
                cargoRuns(),
                comparison(runB, 'ahead'),
                comparison(runA, 'ahead'),
                runJobs(501),
                packageCommits(1),
              ],
              artifacts: redLogs,
            });
            expect(lines).toHaveLength(1);
            expect(lines[0]).toContain('red tests: test_one, test_two');
            expect(lines[0]).toContain('red stages: base image');
            expect(lines[0]).toContain('1 newer run was cancelled');
            expect(lines[0]).toContain('runs/501');
          },
        }),
        it({
          name: 'steps over a newest run of another branch and reports the older run that counts',
          fn: async () => {
            const lines = await report({
              rules: [
                checkRuns([
                  listedRun({
                    id: 700,
                    head_sha: runB,
                    created_at: '2026-12-28T10:00:00Z',
                    html_url: 'https://github.com/o/r/actions/runs/700',
                  }),
                  listedRun({ conclusion: 'failure' }),
                ]),
                cargoRuns(),
                comparison(runB, 'behind'),
                comparison(runA, 'ahead'),
                runJobs(501),
                packageCommits(1),
              ],
              artifacts: redLogs,
            });
            expect(lines).toHaveLength(1);
            expect(lines[0]).toContain('red tests: test_one, test_two');
            expect(lines[0]).toContain('runs/501');
            expect(lines[0]).not.toContain('runs/700');
          },
        }),
        it({
          name: 'says none counts and names the newest other run without its red tests',
          fn: async () => {
            const lines = await report({
              rules: [
                checkRuns([
                  listedRun({
                    id: 700,
                    head_sha: runB,
                    conclusion: 'failure',
                    html_url: 'https://github.com/o/r/actions/runs/700',
                  }),
                ]),
                cargoRuns(),
                comparison(runB, 'diverged'),
              ],
              artifacts: redLogs,
            });
            expect(lines).toHaveLength(1);
            expect(lines[0]).toContain(`no finished run counts for commit ${target}`);
            expect(lines[0]).toContain('the newest run looked at another branch');
            expect(lines[0]).toContain('runs/700');
            expect(lines[0]).not.toContain('test_one');
          },
        }),
        ...([
          ['ahead', true],
          ['identical', true],
          ['behind', false],
          ['diverged', false],
        ] as const).map(function compareCase([status, counts]) {
          return it({
            name: `reads a compare answer of ${status} as ${counts ? 'counting' : 'another branch'}`,
            fn: async () => {
              const lines = await report({
                rules: [
                  checkRuns([listedRun()]),
                  cargoRuns(),
                  comparison(runA, status),
                  runJobs(501),
                  ...(status === 'ahead' ? [packageCommits(2)] : []),
                ],
              });
              expect(lines).toHaveLength(1);
              if (counts)
                expect(lines[0]).toContain(status === 'identical' ? '0 commits' : '2 commits');
              else
                expect(lines[0]).toContain('the newest run looked at another branch');
            },
          });
        }),
        it({
          name: 'says GitHub not answering in one plain line and does not throw',
          fn: async () => {
            const lines = await report({
              rules: [{
                when: 'workflows/git-wrapper-release-check.yml/runs',
                answers: [{
                  status: 1,
                  stdout: '',
                  stderr: 'gh: Could not resolve host: api.github.com\n',
                }],
              }],
            });
            expect(lines).toEqual([
              'last release check: could not ask GitHub: gh: Could not resolve host: api.github.com',
            ]);
          },
        }),
        it({
          name: 'steps over red runs whose logs are gone and says how many did so',
          fn: async () => {
            const lines = await report({
              rules: [
                checkRuns([
                  listedRun({
                    id: 502,
                    head_sha: runB,
                    conclusion: 'failure',
                    created_at: '2026-12-28T10:00:00Z',
                  }),
                  listedRun({ conclusion: 'failure' }),
                ]),
                cargoRuns(),
                comparison(runB, 'ahead'),
                comparison(runA, 'ahead'),
                runJobs(502),
                runJobs(501),
              ],
            });
            expect(lines).toHaveLength(1);
            expect(lines[0]).toContain("2 newer runs' logs were gone");
            expect(lines[0]).not.toContain('test_one');
          },
        }),
      ],
    }),
  ],
});
