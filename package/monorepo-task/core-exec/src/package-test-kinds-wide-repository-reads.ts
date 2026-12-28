/**
 The tests that read much of the repository: what each reads and who notices meanwhile.

 @module
 */

/**
 One test that reads much of the repository and stays in the unit suite.
 */
export type WideRepositoryReadTest = {
  /**
   The test file that reads much of the repository.
   */
  readonly test: string;
  /**
   What it reads, as repository-relative paths or descriptions of whole trees.
   */
  readonly reads: readonly string[];
  /**
   Who notices a change to what it reads while no declaration starts the suite for it.
   */
  readonly noticedMeanwhile: string;
};

/**
 Who notices a change to a wide read while no declaration starts the suite for it.
 */
export const WIDE_READ_NOTICED_MEANWHILE = 'each start of the suite and the nightly run, which runs everything';

/**
 The tests that read much of the repository and stay in the suite. Their wide reads are not declared in the root
 `BUILD`, because a declaration of them would start the five-minute suite on almost every push; each start of the suite
 and the nightly run, which runs everything, notice a change to them meanwhile.
 */
export const WIDE_REPOSITORY_READ_TESTS: readonly WideRepositoryReadTest[] = [
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-android-app-selection.unit.test.ts',
    reads: [
      'package/**/package.json',
      'package/**/Cargo.toml',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-catalogue-coverage.unit.test.ts',
    reads: [
      'package/**/BUILD',
      'package/**/Cargo.toml',
      'package/**/package.json',
      'package/**/tsconfig.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-closure-rust-inputs.unit.test.ts',
    reads: [
      'package/**/package.json',
      'package/**/Cargo.toml',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-container-tests.unit.test.ts',
    reads: [
      'package/**/BUILD',
      'package/**/Cargo.toml',
      'package/**/package.json',
      'package/**/tsconfig.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-job-files-as-shared-inputs.unit.test.ts',
    reads: [
      'package/**/BUILD',
      'package/**/Cargo.toml',
      'package/**/package.json',
      'package/**/tsconfig.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-job-program-sample.unit.test.ts',
    reads: [
      'package/**/BUILD',
      'package/**/Cargo.toml',
      'package/**/package.json',
      'package/**/tsconfig.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-linter-kotlin-selection.unit.test.ts',
    reads: [
      'package/**/BUILD',
      'package/**/Cargo.toml',
      'package/**/package.json',
      'package/**/tsconfig.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-oxlint-shared-inputs.unit.test.ts',
    reads: [
      'package/**/BUILD',
      'package/**/Cargo.toml',
      'package/**/package.json',
      'package/**/tsconfig.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-package-tests-import-guard.unit.test.ts',
    reads: [
      'package/**/BUILD',
      'package/**/Cargo.toml',
      'package/**/package.json',
      'package/**/tsconfig.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-package-tests.unit.test.ts',
    reads: [
      'package/**/BUILD',
      'package/**/Cargo.toml',
      'package/**/package.json',
      'package/**/tsconfig.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests.unit.test.ts',
    reads: [
      'package/**/BUILD',
      'package/**/Cargo.toml',
      'package/**/package.json',
      'package/**/tsconfig.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-version-and-changelog-only-changes.unit.test.ts',
    reads: [
      'package/**/package.json',
      'package/**/Cargo.toml',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/ci-push-checks-what-a-root-build-change-reaches.unit.test.ts',
    reads: [
      'package/**/BUILD',
      'package/**/Cargo.toml',
      'package/**/package.json',
      'package/**/tsconfig.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/every-command-of-the-repository-runs-its-own-source.unit.test.ts',
    reads: [
      'package/*/*/package.json',
      'every file named by their bin and publishConfig.bin fields',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/kotlin-kdoc-reached-by-lint.unit.test.ts',
    reads: ['package/**/BUILD'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/no-mac-or-windows-job-runs-a-sandboxed-pants-step.unit.test.ts',
    reads: ['package/**/BUILD'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/npm-publish-offers-every-public-package.unit.test.ts',
    reads: [
      'package/*/*/package.json',
      'pnpm-workspace.yaml',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/package-build-and-lint-types-declarations.unit.test.ts',
    reads: ['package/**/BUILD'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/package-lifecycle-inventory.unit.test.ts',
    reads: [
      'package-paused/**/package.json',
      'package-deprecated/**/package.json',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/package-declared-dependencies-have-references.unit.test.ts',
    reads: [
      'package/**/package.json',
      'every tracked file under package/',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/package-declared-imports.unit.test.ts',
    reads: [
      'package/**/package.json',
      'every tracked source file under package/',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/package-test-kinds-foreign-reads.unit.test.ts',
    reads: [
      'BUILD',
      'every tracked TypeScript test file',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/pants-goal-target-compatibility.unit.test.ts',
    reads: [
      '**/BUILD',
      'every tracked live file',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/dependency-catalog/core-native/tests/golden.rs',
    reads: [
      'rust-catalog.toml',
      'package/**/Cargo.toml',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/pnpm-filter.unit.test.ts',
    reads: ['package/**/package.json'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/throwaway-repository-git-environment-guard.unit.test.ts',
    reads: ['package/**/*.ts'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/typescript-compiler-callers.unit.test.ts',
    reads: ['every tracked callable file outside doc/, package-deprecated/ and package-paused/'],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
  {
    test: 'package/monorepo-task/core-exec/src/workspace-import-built-output-sites.unit.test.ts',
    reads: [
      'package/**/package.json',
      'every tracked source file under package/',
    ],
    noticedMeanwhile: WIDE_READ_NOTICED_MEANWHILE,
  },
];
