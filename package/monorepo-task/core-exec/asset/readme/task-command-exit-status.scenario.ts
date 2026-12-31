/**
 Records `task-command` running a failing command, reporting its exit status,
 and keeping exit status 0 with `--allowFailure`.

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
    String.raw`printf '#!/bin/sh\nexec node "%s" "$@"\n' "$HOME/node_modules/@monochromatic-dev/monorepo-task-core-exec/dist/readme-command.mjs" > "$HOME/.local/bin/task-command"`,
    'chmod +x "$HOME/.local/bin/task-command"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'task-command-exit-status',
  title: 'task-command runs a failing command and --allowFailure exits 0',
  columns: 100,
  rows: 10,
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: "task-command -- sh -c 'echo build ran; exit 3'",
    },
    {
      kind: 'waitFor',
      text: 'build ran',
      label: 'output preserved from the wrapped command',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the failing command',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'echo "status: $?"',
      inShell: {
        fish: 'echo "status: $status"',
        pwsh: 'echo "status: $LASTEXITCODE"',
      },
    },
    {
      kind: 'waitFor',
      text: 'status: 3',
      label: 'exit status propagated from the wrapped command',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the exit status',
      readingPauseMs: 700,
    },
    {
      kind: 'type',
      text: "task-command --allowFailure -- sh -c 'echo build ran; exit 3'",
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the allowed failure',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'echo "status: $?"',
      inShell: {
        fish: 'echo "status: $status"',
        pwsh: 'echo "status: $LASTEXITCODE"',
      },
    },
    {
      kind: 'waitFor',
      text: 'status: 0',
      label: 'exit status suppressed by allowFailure',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt before leaving the recording',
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
