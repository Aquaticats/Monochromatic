/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// What: the jobs whose IDE tasks run on the runner itself are decided in one place.
// Why: moving a job onto the host path must move every task with it, and a target that named the job itself could drift.
import assert from 'node:assert/strict';
import {
  describe,
  it,
} from 'node:test';

import {
  CI_JOBS_RUNNING_WITHOUT_A_CONTAINER,
  ciJobRunsWithoutAContainer,
} from './ci-job-runs-without-a-container.ts';

describe('ciJobRunsWithoutAContainer', () => {
  it('runs the tasks on the host in the rust-lint and rust-tests jobs', () => {
    for (const job of ['rust-lint', 'rust-tests']) {
      assert.equal(CI_JOBS_RUNNING_WITHOUT_A_CONTAINER.includes(job), true);
      assert.equal(ciJobRunsWithoutAContainer({ environment: { GITHUB_JOB: job } }), true);
    }
  });

  it('keeps the container path outside those jobs', () => {
    for (const environment of [{}, { GITHUB_JOB: '' }, { GITHUB_JOB: 'tests' }, { GITHUB_JOB: 'quick' }, { GITHUB_JOB: 'closure-rust' }]) {
      assert.equal(ciJobRunsWithoutAContainer({ environment }), false);
    }
  });
});
