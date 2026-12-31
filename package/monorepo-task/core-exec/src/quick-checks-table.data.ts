/**
 The table of quick checks the command before `main` runs, one row per check: its name, what in a change calls for it,
 and what runs.

 A row whose check the push-checks catalogue already chooses names that check's id, so the plan's own reads, shared
 inputs and dependency graph close choose it here too. A row the catalogue has no check for states its own reads
 and runs a check that exists in the repository. The next red `main` adds one row.

 @module
 */

import type { QuickCheck, } from './quick-checks-types.ts';

/**
 Every quick check, in the order the command reports them.

 @example
 ```ts
 QUICK_CHECKS.filter((check) => check.id === 'lint');
 ```
 */
export const QUICK_CHECKS: readonly QuickCheck[] = [
  {
    id: 'lint',
    name: 'the repository linter over the changed static files and the workflow security check',
    calledBy: {
      kind: 'changed-paths',
      catalogueCheckId: 'lint',
    },
    runs: [
      {
        kind: 'program',
        program: 'node',
        args: ['package/monorepo-task/core-exec/src/ci-push-checks-lint-changed.ts',],
        setsSince: true,
      },
    ],
  },
  {
    id: 'package-test-kinds',
    name: 'the tests every package needs, the test tasks a job runs, foreign reads and Pants reading BUILD files',
    calledBy: {
      kind: 'changed-paths',
      catalogueCheckId: 'package-test-kinds',
    },
    runs: [
      {
        kind: 'program',
        program: 'node',
        args: ['package/monorepo-task/core-exec/src/package-test-kinds.ts',],
        setsSince: true,
      },
    ],
  },
  {
    id: 'plugin-bundles',
    name: 'every committed plugin bundle against the source it was built from',
    calledBy: {
      kind: 'changed-paths',
      catalogueCheckId: 'plugin-bundles',
    },
    runs: [
      {
        kind: 'program',
        program: 'node',
        args: ['package/monorepo-task/core-exec/src/ci-push-checks-plugin-bundles-changed.ts',],
        setsSince: true,
      },
    ],
  },
  {
    id: 'repository-document-claims',
    name: 'the claims repository Markdown makes about the current tree',
    calledBy: {
      kind: 'changed-paths',
      reads: ['**/*.md',],
      sharedInputs: [],
    },
    runs: [
      {
        kind: 'unit-tests',
        files: ['package/monorepo-task/core-exec/src/repository-document-claims.unit.test.ts',],
      },
    ],
  },
  {
    id: 'workflow-and-action-readers',
    name: 'every core-exec unit test that names the workflow or action folder',
    calledBy: {
      kind: 'changed-paths',
      reads: [
        '.github/workflows/',
        '.github/actions/',
      ],
      sharedInputs: [],
    },
    runs: [
      { kind: 'workflow-folder-tests', },
    ],
    buildsCoreExecFirst: true,
  },
  {
    id: 'rust-toolchain-file',
    name: 'the Dylint toolchain file against the Rust version in chromapm.lock.json',
    calledBy: {
      kind: 'rust-toolchain-version-changed',
    },
    runs: [
      {
        kind: 'unit-tests',
        files: ['package/monorepo-task/core-exec/src/rust-toolchain-file.unit.test.ts',],
      },
    ],
    buildsCoreExecFirst: true,
  },
  {
    id: 'container-start-sites',
    name: 'the ledger of tracked files that name podman or docker and the limits of every container start',
    calledBy: {
      kind: 'changed-files-name-a-program',
      programs: [
        'podman',
        'docker',
      ],
    },
    runs: [
      {
        kind: 'unit-tests',
        files: ['package/container-limit/core/src/container-start-sites.unit.test.ts',],
      },
    ],
  },
  {
    id: 'site-publish-sparse-checkout',
    name: 'the site-publish sparse checkouts against every workspace package the site reaches',
    calledBy: {
      kind: 'changed-paths',
      reads: [
        'package/ssg/aquati.cat/',
        '**/package.json',
        'pnpm-workspace.yaml',
        '.github/workflows/site-publish.yml',
      ],
      sharedInputs: [],
    },
    runs: [
      {
        kind: 'unit-tests',
        files: ['package/ssg/aquati.cat/publish/site-publish-sparse-checkout.unit.test.ts',],
      },
    ],
  },
  {
    id: 'sandbox-deps-follows-lock',
    name: 'sandbox-deps.json against the manifest built from pnpm-lock.yaml',
    calledBy: {
      kind: 'changed-paths',
      reads: [
        'pnpm-lock.yaml',
        'sandbox-deps.json',
        'pnpm-workspace.yaml',
        '**/package.json',
      ],
      sharedInputs: [],
    },
    runs: [
      {
        kind: 'program',
        program: 'pants',
        args: [
          '--no-pantsd',
          'run',
          '//package/monorepo-task/pants-build:check.builds',
        ],
      },
    ],
  },
  {
    id: 'sandboxed-tests-loading-test-harness',
    name: 'the sandboxed tasks that load package/test-harness/core sources',
    calledBy: {
      kind: 'changed-paths',
      reads: [
        'package/toml-edit/core.fuzz/',
        'package/pi-plugin/openai-fast/',
        'package/test-harness/core/',
      ],
      sharedInputs: [],
    },
    runs: [
      {
        kind: 'program',
        program: 'pants',
        args: [
          '--no-pantsd',
          'export-codegen',
          '//package/toml-edit/core.fuzz:test.scope',
        ],
      },
      {
        kind: 'program',
        program: 'pants',
        args: [
          '--no-pantsd',
          'export-codegen',
          '//package/pi-plugin/openai-fast:verify.extension',
        ],
      },
    ],
  },
];
