import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createStubFixture,
  type StubFixture,
} from './stub-tools-fixture.ts';

/**
 Path of the report executable, named as its package manifest names it.
 */
const reportBin = resolve(import.meta.dirname, '..', 'bin', 'report-last-checks.ts');

/**
 The commit the release is prepared from.
 */
const target = 'b'.repeat(40);

/**
 The commit of a checked run.
 */
const checked = 'a'.repeat(40);

/**
 The commit of a run on another branch.
 */
const other = 'c'.repeat(40);

/**
 Start of the stub key of one workflow's run listing.

 @param workflow - workflow file name

 @returns the stub key
 */
function runsKey(workflow: string): string {
  return `gh.api-repos_o_r_actions_workflows_${workflow}_runs?per_page=10`;
}

/**
 A body as `gh api --include` prints it for a success.

 @param body - the body

 @returns headers and body as gh prints them
 */
function printedByGh(body: string): string {
  return `HTTP/2.0 200 OK\n\n${body}`;
}

/**
 Run the report command in one fixture with stand-in gh on its PATH.

 @param fixture - the fixture

 @returns how the command ended
 */
function runReport(fixture: StubFixture) {
  return spawnSync('node', [
    reportBin,
    '--root',
    fixture.directory,
    '--repo',
    'o/r',
    '--crate',
    'monochromatic-git-policy-cli',
    '--commit',
    target,
  ], {
    cwd: fixture.directory,
    env: fixture.environment(),
    encoding: 'utf8',
  });
}

/**
 Script an empty run list for one workflow.

 @param fixture - the fixture

 @param workflow - workflow file name
 */
async function scriptNoRuns({
  fixture,
  workflow,
}: {
  readonly fixture: StubFixture;
  readonly workflow: string;
}): Promise<void> {
  await fixture.script({
    key: runsKey(workflow),
    stdout: printedByGh(JSON.stringify({ workflow_runs: [] })),
  });
}

await describe({
  name: 'report executable',
  children: [
    it({
      name: 'names the red test of the last run that counts and ends with 0',
      fn: async () => {
        await using fixture = await createStubFixture();
        await scriptNoRuns({
          fixture,
          workflow: 'git-wrapper-release-check.yml',
        });
        await scriptNoRuns({
          fixture,
          workflow: 'cargo-publish.yml',
        });
        await fixture.script({
          key: runsKey('git-wrapper-zfs-worktree-tests.yml'),
          stdout: printedByGh(JSON.stringify({
            workflow_runs: [{
              id: 501,
              head_sha: checked,
              created_at: '2026-12-28T09:00:00Z',
              status: 'completed',
              conclusion: 'failure',
              html_url: 'https://github.com/o/r/actions/runs/501',
            }],
          })),
        });
        await fixture.script({
          key: `gh.api-repos_o_r_compare_${checked}...${target}`,
          stdout: printedByGh(JSON.stringify({ status: 'ahead' })),
        });
        await fixture.script({
          key: 'gh.api-repos_o_r_actions_runs_501_jobs?per_page=100&page=1',
          stdout: printedByGh(JSON.stringify({
            total_count: 1,
            jobs: [{
              id: 900,
              name: 'check every share and test',
              status: 'completed',
              conclusion: 'failure',
            }],
          })),
        });
        await fixture.script({
          key: `gh.api-repos_o_r_commits?sha=${target}&path=package%2Fgit-policy%2Fcli&since=2026-12-28T09%3A00%3A00Z&per_page=100&page=1`,
          stdout: printedByGh(JSON.stringify([{}])),
        });
        await fixture.script({
          key: 'gh.api-repos_o_r_actions_jobs_900_logs',
          stdout: printedByGh([
            '     FAIL [   0.3s] (  1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::a_dirty_checkout_add_counts_the_git_listings_it_starts',
            '     Summary [   1.0s] 1 tests run: 0 passed, 1 failed',
          ].join('\n')),
        });
        const child = runReport(fixture);
        expect(child.status).toBe(0);
        expect(child.stderr).toBe('');
        expect(child.stdout).toContain('last release check: no finished run at GitHub');
        expect(child.stdout).toContain('last ZFS run:');
        expect(child.stdout).toContain('red tests: zfs_add_guest::a_dirty_checkout_add_counts_the_git_listings_it_starts');
        expect(child.stdout).toContain('runs/501');
      },
    }),
    it({
      name: 'says none counts and names the newest run of another branch, and ends with 0',
      fn: async () => {
        await using fixture = await createStubFixture();
        await fixture.script({
          key: runsKey('git-wrapper-release-check.yml'),
          stdout: printedByGh(JSON.stringify({
            workflow_runs: [{
              id: 700,
              head_sha: other,
              created_at: '2026-12-28T09:00:00Z',
              status: 'completed',
              conclusion: 'success',
              html_url: 'https://github.com/o/r/actions/runs/700',
            }],
          })),
        });
        await scriptNoRuns({
          fixture,
          workflow: 'git-wrapper-zfs-worktree-tests.yml',
        });
        await scriptNoRuns({
          fixture,
          workflow: 'cargo-publish.yml',
        });
        await fixture.script({
          key: `gh.api-repos_o_r_compare_${other}...${target}`,
          stdout: printedByGh(JSON.stringify({ status: 'behind' })),
        });
        const child = runReport(fixture);
        expect(child.status).toBe(0);
        expect(child.stderr).toBe('');
        expect(child.stdout).toContain(`last release check: no finished run counts for commit ${target}; the newest run looked at another branch: https://github.com/o/r/actions/runs/700`);
        expect(child.stdout).toContain('last ZFS run: no finished run at GitHub');
      },
    }),
    it({
      name: 'says GitHub did not answer in one plain line per check and ends with 0',
      fn: async () => {
        await using fixture = await createStubFixture();
        await Promise.all([
          'git-wrapper-release-check.yml',
          'git-wrapper-zfs-worktree-tests.yml',
        ].map(async function scriptFailure(workflow) {
          await fixture.script({
            key: runsKey(workflow),
            stderr: 'gh: Could not resolve host: api.github.com\n',
            status: 1,
          });
        }));
        const child = runReport(fixture);
        expect(child.status).toBe(0);
        expect(child.stderr).toBe('');
        const lines = child.stdout.trimEnd().split('\n');
        expect(lines).toEqual([
          'last release check: could not ask GitHub: gh: Could not resolve host: api.github.com',
          'last ZFS run: could not ask GitHub: gh: Could not resolve host: api.github.com',
        ]);
      },
    }),
  ],
});
