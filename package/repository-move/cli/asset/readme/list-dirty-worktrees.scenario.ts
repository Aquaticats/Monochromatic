/**
 Records `repository-move-scan` listing the uncommitted work of a repository
 and its worktrees.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Output file of the scan under the invented home folder.
 */
const TABLE_FILE = '~/work.tsv';

/**
 Shell start-up that prepares the sample repository before the first prompt.

 @returns `.bashrc` text for the invented home folder
 */
function sampleRepositoryBashrc(): string {
  return [
    'mkdir --parents "$HOME/Projects/demo"',
    'cd "$HOME/Projects/demo"',
    'git init --quiet --initial-branch=main',
    'git config user.name demo',
    'git config user.email demo@example.invalid',
    'git config commit.gpgsign false',
    "export GIT_AUTHOR_DATE='2020-01-01T00:00:00 +0000'",
    'export GIT_COMMITTER_DATE="$GIT_AUTHOR_DATE"',
    String.raw`printf '.claude/\n' > .gitignore`,
    String.raw`printf "console.log('one');\n" > app.js`,
    'git add .gitignore app.js',
    "git commit --quiet --message 'first draft'",
    'mkdir --parents .claude/worktrees',
    'git worktree add --quiet -b a .claude/worktrees/a',
    'git worktree add --quiet -b b .claude/worktrees/b',
    String.raw`printf "console.log('two');\n" > .claude/worktrees/a/app.js`,
    String.raw`printf 'todo: finish the release notes\n' > .claude/worktrees/a/notes.txt`,
    // A command file, and no function, so that every recorded shell finds it.
    'mkdir --parents "$HOME/.local/bin" && export PATH="$HOME/.local/bin:$PATH"',
    String.raw`printf '#!/bin/sh\nexec node "%s" "$@"\n' "$HOME/node_modules/@monochromatic-dev/repository-move-cli/dist/final/node/list-uncommitted-work.mjs" > "$HOME/.local/bin/repository-move-scan"`,
    'chmod +x "$HOME/.local/bin/repository-move-scan"',
    '',
  ].join('\n',);
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'list-dirty-worktrees',
  title: 'repository-move-scan lists the uncommitted work of a repository and its worktrees',
  columns: 100,
  rows: 18,
  sampleFiles: [
    {
      path: '.bashrc',
      content: sampleRepositoryBashrc(),
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt in the prepared repository',
    },
    {
      kind: 'type',
      text: 'git status --short',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the clean main checkout',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git -C .claude/worktrees/a status --short',
    },
    {
      kind: 'waitFor',
      text: '?? notes.txt',
      label: 'changed and untracked files in worktree a',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the worktree status',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'bat .claude/worktrees/a/{app.js,notes.txt}',
      inShell: {
        pwsh: 'bat .claude/worktrees/a/app.js .claude/worktrees/a/notes.txt',
      },
    },
    {
      kind: 'waitFor',
      text: 'todo: finish the release notes',
      label: 'shown worktree files',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the worktree files',
      readingPauseMs: 700,
    },
    {
      kind: 'type',
      text: `repository-move-scan . ${TABLE_FILE}`,
    },
    {
      kind: 'waitFor',
      text: 'with something a move would strand',
      label: 'scan summary',
      readingPauseMs: 1_000,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the scan',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: `cut --fields=1-6 ${TABLE_FILE} | column --table --separator $'\\t'`,
      inShell: {
        fish: String.raw`cut --fields=1-6 ${TABLE_FILE} | column --table --separator \t`,
        pwsh: `cut --fields=1-6 ${TABLE_FILE} | column --table --separator "\`t"`,
      },
    },
    {
      kind: 'waitFor',
      text: 'unfinished  indexLock',
      label: 'shown table header',
      readingPauseMs: 2_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the table',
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
