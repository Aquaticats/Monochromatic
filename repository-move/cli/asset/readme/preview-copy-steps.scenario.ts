/**
 Records `repository-move-copy` printing every step of a first pass and running nothing.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Shell start-up that prepares the sample repository and empty move folders.

 @returns `.bashrc` text for the invented home folder
 */
function sampleRepositoryBashrc(): string {
  return [
    'cd "$HOME/Projects/demo"',
    'git init --quiet --initial-branch=main',
    'git config user.name demo',
    'git config user.email demo@example.invalid',
    'git config commit.gpgsign false',
    "export GIT_AUTHOR_DATE='2020-01-01T00:00:00 +0000'",
    'export GIT_COMMITTER_DATE="$GIT_AUTHOR_DATE"',
    String.raw`printf '.claude/\n' > .gitignore`,
    'git add .gitignore README.md',
    "git commit --quiet --message 'first draft'",
    'mkdir --parents "$HOME/snapshots" "$HOME/drive/received" "$HOME/state"',
    'cd "$HOME"',
    // A command file, and no function, so that every recorded shell finds it.
    'mkdir --parents "$HOME/.local/bin" && export PATH="$HOME/.local/bin:$PATH"',
    String.raw`printf '#!/bin/sh\nexec node "%s" "$@"\n' "$HOME/node_modules/@monochromatic-dev/repository-move-cli/dist/final/node/move-repository.mjs" > "$HOME/.local/bin/repository-move-copy"`,
    'chmod +x "$HOME/.local/bin/repository-move-copy"',
    '',
  ].join('\n',);
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'preview-copy-steps',
  title: 'repository-move-copy prints every step of a first pass and runs nothing',
  columns: 100,
  rows: 24,
  sampleFiles: [
    {
      path: '.bashrc',
      content: sampleRepositoryBashrc(),
    },
    {
      path: 'Projects/demo/README.md',
      content: 'first draft\n',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat Projects/demo/README.md',
    },
    {
      kind: 'waitFor',
      text: 'first draft',
      label: 'shown sample file',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the sample file',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git -C Projects/demo worktree list',
    },
    {
      kind: 'waitFor',
      text: 'Projects/demo',
      label: 'shown registered worktree',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the worktree list',
      readingPauseMs: 700,
    },
    {
      kind: 'type',
      text: 'repository-move-copy --pass=first --main=Projects/demo \\',
      inShell: {
        pwsh: "repository-move-copy --pass=first --main=Projects/demo `",
      },
    },
    {
      kind: 'waitFor',
      text: '> ',
      inShell: {
        fish: '\n',
      },
      label: 'continuation prompt of the typed command',
      readingPauseMs: 200,
    },
    {
      kind: 'type',
      text: '  --snapshots=snapshots --received=drive/received \\',
      inShell: {
        pwsh: "  --snapshots=snapshots --received=drive/received `",
      },
    },
    {
      kind: 'waitFor',
      text: '> ',
      inShell: {
        fish: '\n',
      },
      label: 'continuation prompt after the second line',
      readingPauseMs: 200,
    },
    {
      kind: 'type',
      text: '  --final=drive/Monochromatic --state=state',
    },
    {
      kind: 'waitFor',
      text: 'print mode: nothing was run',
      label: 'last line of the printed steps',
      readingPauseMs: 2_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the printed steps',
      readingPauseMs: 300,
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
