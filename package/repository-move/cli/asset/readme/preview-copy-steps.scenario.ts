/**
 Records `repository-move-copy` printing every step of a first pass and running nothing.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell in the invented home folder.
 */
const PROMPT = 'recorder@recording:~$ ';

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
    'git config color.ui false',
    'git config commit.gpgsign false',
    "export GIT_AUTHOR_DATE='2020-01-01T00:00:00 +0000'",
    'export GIT_COMMITTER_DATE="$GIT_AUTHOR_DATE"',
    String.raw`printf '.claude/\n' > .gitignore`,
    'git add .gitignore README.md',
    "git commit --quiet --message 'first draft'",
    'mkdir --parents "$HOME/snapshots" "$HOME/drive/received" "$HOME/state"',
    'cd "$HOME"',
    'repository-move-copy() {',
    '  node "$HOME/node_modules/@monochromatic-dev/repository-move-cli/dist/final/node/move-repository.mjs" "$@"',
    '}',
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
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cat Projects/demo/README.md',
    },
    {
      kind: 'waitFor',
      text: 'first draft',
      label: 'shown sample file',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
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
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the worktree list',
      readingPauseMs: 700,
    },
    {
      kind: 'type',
      text: 'repository-move-copy --pass=first --main=Projects/demo \\',
    },
    {
      kind: 'waitFor',
      text: '> ',
      label: 'continuation prompt of the typed command',
      readingPauseMs: 200,
    },
    {
      kind: 'type',
      text: '  --snapshots=snapshots --received=drive/received \\',
    },
    {
      kind: 'waitFor',
      text: '> ',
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
      kind: 'waitFor',
      text: PROMPT,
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
