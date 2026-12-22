/**
 Records `mutation-test --dry-run` listing the mutants and selected test of
 the invented package without containers, with one mutant suppressed by a
 directive.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell in the invented project folder.
 */
const PROMPT = 'recorder@recording:~/Projects/ring-size$ ';

/**
 Source of the invented package, with a directive that suppresses its
 boundary swap.
 */
const CLASSIFY_SOURCE = [
  'export function classify(value: number,): string {',
  '  // mutation-test-disable-next-line equality:>= -- positive inputs never reach the boundary',
  '  if (value > 0)',
  "    return 'positive';",
  '',
  "  return 'not positive';",
  '}',
  '',
].join('\n',);

/**
 Test of the invented package, which never calls `classify` with zero.
 */
const CLASSIFY_TEST = [
  "import assert from 'node:assert/strict';",
  '',
  "import { classify, } from './classify.ts';",
  '',
  "assert.equal(classify(-1,), 'not positive',);",
  "assert.equal(classify(1,), 'positive',);",
  '',
].join('\n',);

/**
 Shell start-up that creates the invented Git repository and puts the
 labelled stand-in `podman` first on `PATH`.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    '# Invented shell start-up for the recording: creates the Git repository, puts the stand-in podman first on PATH, and keeps the shared logger console quiet.',
    'export MONOCHROMATIC_LOG_CONSOLE=off',
    'cd "$HOME/Projects/ring-size"',
    'mkdir --parents "$HOME/bin"',
    'chmod u+x "$HOME/stand-in/podman.ts"',
    'ln --symbolic --force -- "$HOME/stand-in/podman.ts" "$HOME/bin/podman"',
    'export PATH="$HOME/bin:$PATH"',
    'git init -q -b main',
    'git config user.name demo',
    'git config user.email demo@example.invalid',
    'git config color.ui false',
    'git config core.pager cat',
    "export GIT_AUTHOR_DATE='2020-01-01T00:00:00 +0000'",
    'export GIT_COMMITTER_DATE="$GIT_AUTHOR_DATE"',
    'git add .',
    "git commit -q -m 'initial'",
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'preview-mutants',
  title: 'mutation-test --dry-run lists mutants and counts a suppressed one',
  columns: 100,
  rows: 22,
  knownDefectLines: [
    {
      issue: 7_174,
      text: 'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"',
      maxOccurrences: 1,
    },
  ],
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
    {
      path: 'stand-in/podman.ts',
      from: 'files/standin-podman.ts',
    },
    {
      path: 'Projects/ring-size/package.json',
      from: 'files/workspace-root-package.json',
    },
    {
      path: 'Projects/ring-size/pnpm-lock.yaml',
      from: 'files/workspace-pnpm-lock.yaml',
    },
    {
      path: 'Projects/ring-size/package/demo/core/package.json',
      from: 'files/workspace-core-package.json',
    },
    {
      path: 'Projects/ring-size/package/demo/core/tsconfig.json',
      from: 'files/workspace-tsconfig.json',
    },
    {
      path: 'Projects/ring-size/package/demo/core/src/classify.ts',
      content: CLASSIFY_SOURCE,
    },
    {
      path: 'Projects/ring-size/package/demo/core/src/classify.unit.test.ts',
      content: CLASSIFY_TEST,
    },
    {
      path: 'Projects/ring-size/package/mutation-test/cli/runtime/Containerfile',
      from: 'files/workspace-repository-stub.txt',
    },
    {
      path: 'Projects/ring-size/package/mutation-test/cli/runtime/containerignore',
      from: 'files/workspace-repository-stub.txt',
    },
    {
      path: 'Projects/ring-size/package/mutation-test/cli/src/container/main.ts',
      from: 'files/workspace-repository-stub.txt',
    },
    {
      path: 'Projects/ring-size/package/mutation-test/cli/src/engine/enumerate.ts',
      from: 'files/workspace-repository-stub.txt',
    },
    {
      path: 'Projects/ring-size/package/mutation-test/cli/src/shard-schema.ts',
      from: 'files/workspace-repository-stub.txt',
    },
    {
      path: 'Projects/ring-size/package/mutation-test/cli/src/mounts.ts',
      from: 'files/workspace-repository-stub.txt',
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cat package/demo/core/src/classify.ts',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the source',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'cat package/demo/core/src/classify.unit.test.ts',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the test',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'mutation-test --package package/demo/core --dry-run',
    },
    {
      kind: 'waitFor',
      text: 'Ignored by suppression: 1',
      label: 'dry-run listing',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the dry run',
      readingPauseMs: 0,
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
