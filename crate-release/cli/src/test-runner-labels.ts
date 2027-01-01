/**
 The machines the publish workflow's `test-crate` job runs on, and the registry field that picks the Namespace one.

 The labels of the Namespace machine stand here alone, so the workflow and the plan cannot name different machines.
 The machine and its cache volume are the ones the push checks' Rust tests use in `.github/workflows/push-checks.yml`:
 16 processors, 32 GiB, a 100 GB cache volume with the Cargo build folder, the crates registry and the file-time list.

 @module
 */

//region Runner labels

/**
 The GitHub machine every crate's tests run on unless its registry entry asks for the Namespace machine.
 */
export const githubTestRunner = 'ubuntu-latest';

/**
 Labels of the Namespace machine with the kept build cache of the push checks' Rust tests.

 @example
 ```ts
 namespaceTestRunnerLabels.includes('nscloud-cache-size-100gb'); // true
 ```
 */
export const namespaceTestRunnerLabels: readonly string[] = [
  'nscloud-ubuntu-26.04-amd64-16x32-with-cache-with-features',
  'nscloud-cache-size-100gb',
  'nscloud-cache-tag-push-checks-rust-tests-with-file-times',
  'namespace-features:container.privileged=true',
];

//endregion Runner labels
