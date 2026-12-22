/**
 Records `git-clone-size --default-branch-only` measuring a local complete
 repository that has a side branch.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell inside the prepared sample repository.
 */
const PROJECT_PROMPT = 'recorder@recording:~/Projects/demo-project$ ';

/**
 Shell startup that prepares the sample repository before the first prompt.

 @returns `.bashrc` text for the invented home folder
 */
function sampleRepositoryBashrc(): string {
  return [
    'cd "$HOME/Projects/demo-project"',
    'git init -q -b main',
    'git config user.name demo',
    'git config user.email demo@example.invalid',
    'git config color.ui false',
    'git config core.pager cat',
    "export GIT_AUTHOR_DATE='2020-01-01T00:00:00 +0000'",
    'export GIT_COMMITTER_DATE="$GIT_AUTHOR_DATE"',
    'git add README.md',
    "git commit -q -m 'first draft'",
    String.raw`printf 'second draft\n' >> README.md`,
    "git commit -q -am 'second draft'",
    'git switch -q -c feature',
    String.raw`printf 'draft the welcome page\n' > welcome.txt`,
    'git add welcome.txt',
    "git commit -q -m 'add welcome'",
    'git switch -q main',
    String.raw`printf 'prepare the release notes\n' > notes.txt`,
    'git add notes.txt',
    "git commit -q -m 'add notes'",
    '',
  ].join('\n',);
}

/**
 Longest pause, in milliseconds, for the viewer to read the commit graph.
 */
const INPUT_READING_PAUSE_MS = 2_500;

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'default-branch-only',
  title: 'git-clone-size --default-branch-only measures the default branch metric',
  columns: 100,
  rows: 16,
  sampleFiles: [
    {
      path: '.bashrc',
      content: sampleRepositoryBashrc(),
    },
    {
      path: 'Projects/demo-project/README.md',
      content: 'first draft\n',
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'first prompt in the prepared repository',
    },
    {
      kind: 'type',
      text: 'git log --oneline --graph --all',
    },
    {
      kind: 'waitFor',
      text: 'add welcome',
      label: 'commit graph',
      readingPauseMs: INPUT_READING_PAUSE_MS,
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt after the commit graph',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git-clone-size --color=never --default-branch-only .',
    },
    {
      kind: 'waitFor',
      text: 'default branch, full history',
      label: 'default-branch-only measurement',
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt after the measurement',
      readingPauseMs: 1_500,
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
