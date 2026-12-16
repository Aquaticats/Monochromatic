/**
 The `name:` each job of `.github/workflows/push-checks.yml` declares, by the job's own id.

 The last job reads the annotations of a job GitHub replaced while it waited, and the Actions jobs API names a job only by
 that `name:`: the replaced job's steps never ran, so nothing it publishes reaches the last job. `src/
 push-checks-workflow.unit.test.ts` pins every value here against the file, and pins the file's every job here, so a
 rename fails a test instead of leaving a replaced job unreadable.

 @module
 */

/**
 The workflow's job names, by the job id the plan and the workflow both use.

 Copied from `.github/workflows/push-checks.yml`'s `name:` lines, and pinned there by a case.
 */
export const JOB_NAMES: Readonly<Record<string, string>> = {
  'quick': 'quick checks',
  'oxlint-packages': 'Oxlint package lint',
  'heavy-linux': 'heavy Linux checks',
  'semantic-bridge-linux': 'readonly semantic bridge host evidence (linux)',
  'semantic-bridge-macos': 'readonly semantic bridge host evidence (macos)',
  'semantic-bridge-windows': 'readonly semantic bridge host evidence (windows)',
  'fs-id-linux': 'filesystem identity host evidence (linux)',
  'fs-id-macos': 'filesystem identity host evidence (macos)',
  'fs-id-windows': 'filesystem identity host evidence (windows)',
  'env-local-json-host': 'env-local-json reader against real sops and age',
  'env-local-json-container': 'env-local-json reader container matrix',
  'status': 'one status for this commit',
};
