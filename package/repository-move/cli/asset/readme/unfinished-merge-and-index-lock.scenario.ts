/**
 Records `repository-move-scan` listing a stopped merge and a held index lock.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell inside the prepared repository.
 */
const PROMPT = 'recorder@recording:~/Projects/demo$ ';

/**
 Output file of the scan under the invented home folder.
 */
const TABLE_FILE = '~/work.tsv';

/**
 Shell start-up that prepares a conflicted merge and a held index lock before
 the first prompt.

 @returns `.bashrc` text for the invented home folder
 */
function sampleRepositoryBashrc(): string {
  return [
    'mkdir --parents "$HOME/Projects/demo"',
    'cd "$HOME/Projects/demo"',
    'git init --quiet --initial-branch=main',
    'git config user.name demo',
    'git config user.email demo@example.invalid',
    'git config color.ui false',
    'git config commit.gpgsign false',
    "export GIT_AUTHOR_DATE='2020-01-01T00:00:00 +0000'",
    'export GIT_COMMITTER_DATE="$GIT_AUTHOR_DATE"',
    String.raw`printf '.claude/\n' > .gitignore`,
    String.raw`printf 'base\n' > app.js`,
    'git add .gitignore app.js',
    "git commit --quiet --message 'first draft'",
    'mkdir --parents .claude/worktrees',
    'git worktree add --quiet -b a .claude/worktrees/a',
    String.raw`printf 'feature change\n' > .claude/worktrees/a/app.js`,
    'git -C .claude/worktrees/a commit --quiet --all --message \'feature edit\'',
    String.raw`printf 'main change\n' > app.js`,
    'git commit --quiet --all --message \'main edit\'',
    'git -C .claude/worktrees/a merge --quiet main >/dev/null 2>&1 || true',
    'git worktree add --quiet -b b .claude/worktrees/b',
    'touch .git/index.lock',
    'repository-move-scan() {',
    '  node "$HOME/node_modules/@monochromatic-dev/repository-move-cli/dist/final/node/list-uncommitted-work.mjs" "$@"',
    '}',
    '',
  ].join('\n',);
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'unfinished-merge-and-index-lock',
  title: 'repository-move-scan lists a stopped merge and a held index lock',
  columns: 100,
  rows: 21,
  sampleFiles: [
    {
      path: '.bashrc',
      content: sampleRepositoryBashrc(),
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt in the prepared repository',
    },
    {
      kind: 'type',
      text: 'git -C .claude/worktrees/a status --short',
    },
    {
      kind: 'waitFor',
      text: 'UU app.js',
      label: 'conflicted file in worktree a',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the worktree status',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cat .claude/worktrees/a/app.js',
    },
    {
      kind: 'waitFor',
      text: '>>>>>>> main',
      label: 'conflict markers in app.js',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the conflicted file',
      readingPauseMs: 700,
    },
    {
      kind: 'type',
      text: 'head --lines=1 .git/index.lock .git/worktrees/a/MERGE_HEAD',
    },
    {
      kind: 'waitFor',
      text: '.git/worktrees/a/MERGE_HEAD <==',
      label: 'marker files that make the merge unfinished',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the marker files',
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
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the scan',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: `cut --fields=1-6 ${TABLE_FILE} | column --table --separator $'\\t'`,
    },
    {
      kind: 'waitFor',
      text: 'unfinished  indexLock',
      label: 'shown table header',
      readingPauseMs: 2_500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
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
