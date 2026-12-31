/**
 Records `task-depends` running a command when its source is newer than its
 output, hiding the command's output on success, and skipping the command
 when the output is fresh.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Shell start-up that maps the package's bin name to its installed bundle.

 @returns `.bashrc` text for the invented home folder
 */
function bashrcText(): string {
  return [
    // A command file, and no function, so that every recorded shell finds it.
    'mkdir --parents "$HOME/.local/bin" && export PATH="$HOME/.local/bin:$PATH"',
    String.raw`printf '#!/bin/sh\nexec node "%s" "$@"\n' "$HOME/node_modules/@monochromatic-dev/monorepo-task-core-exec/dist/readme-depends.mjs" > "$HOME/.local/bin/task-depends"`,
    'chmod +x "$HOME/.local/bin/task-depends"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'task-depends-only-when-stale',
  title: 'task-depends runs its command when stale and skips it when fresh',
  columns: 100,
  rows: 17,
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
    {
      path: 'src/memo',
      content: 'new text\n',
      modifiedAt: '2026-01-02T00:00:00Z',
    },
    {
      path: 'dist/memo',
      content: 'old text\n',
      modifiedAt: '2026-01-01T00:00:00Z',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'head src/memo dist/memo',
    },
    {
      kind: 'waitFor',
      text: '==> dist/memo <==',
      label: 'shown source and output files',
      readingPauseMs: 900,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the files',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: "task-depends -s src/memo -o dist/memo -- sh -c 'cp -p src/memo dist/memo; echo built'",
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the stale run',
      readingPauseMs: 800,
    },
    {
      kind: 'type',
      text: 'head dist/memo',
    },
    {
      kind: 'waitFor',
      text: 'new text',
      label: 'shown updated output file',
      readingPauseMs: 700,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the updated output file',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'task-depends -v -s src/memo -o dist/memo -- echo should-not-run',
    },
    {
      kind: 'waitFor',
      text: 'all checks passed, skipping command',
      label: 'skip line of the fresh check',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the fresh check',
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
