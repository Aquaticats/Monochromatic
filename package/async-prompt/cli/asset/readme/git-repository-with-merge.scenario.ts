/**
 Records moving into a Git repository under `~/Projects` with a merge in
 progress, so the prompt shows the folder, branch, merge operation and status
 marks read by real Git.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Repository folder under `~/Projects`, where the recording image lets Git
 read and write under AppArmor.
 */
const REPOSITORY_FOLDER = 'Projects/example-repo';

/**
 Main-line note committed before the merge conflict.
 */
const MAIN_NOTE = 'main note';

/**
 Feature-branch note committed before the merge conflict.
 */
const FEATURE_NOTE = 'feature note';

/**
 Note left untracked while the merge is unfinished.
 */
const UNTRACKED_NOTE = 'follow up on the merge';

/**
 Line that loads the hook the way the README tells a person to.
 */
const HOME_BASHRC = [
  'mkdir --parents ~/Projects/example-repo',
  'cd ~/Projects/example-repo',
  'git init --quiet --initial-branch=main',
  'git config user.name "Example Author"',
  'git config user.email "author@example.com"',
  'git config commit.gpgsign false',
  `printf 'first note\\n' > notes.txt`,
  'git add notes.txt',
  'git commit --quiet --message "Start the notes project"',
  'git switch --quiet --create feature',
  `printf '${FEATURE_NOTE}\\n' > notes.txt`,
  'git commit --quiet --all --message "Write the feature note"',
  'git switch --quiet main',
  `printf '${MAIN_NOTE}\\n' > notes.txt`,
  'git commit --quiet --all --message "Write the main note"',
  'git merge feature >/dev/null 2>&1 || true',
  `printf '${UNTRACKED_NOTE}\\n' > todo.txt`,
  'cd ~',
  'eval "$(async-prompt init bash)"',
  '',
].join('\n',);

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'git-repository-with-merge',
  title: 'async-prompt shows the Git branch, unfinished merge and status marks after moving into a repository',
  columns: 80,
  rows: 16,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: '❯',
      label: 'first prompt outside the repository',
    },
    {
      kind: 'type',
      text: `head ${REPOSITORY_FOLDER}/*.txt`,
    },
    {
      kind: 'waitFor',
      text: UNTRACKED_NOTE,
      label: 'conflicted notes and untracked note shown before moving in',
    },
    {
      kind: 'waitFor',
      text: '❯',
      label: 'prompt after showing the repository files',
    },
    {
      kind: 'type',
      text: `cd ${REPOSITORY_FOLDER}`,
    },
    {
      kind: 'waitFor',
      text: '~/Projects/example-repo',
      label: 'prompt shows the repository folder',
    },
    {
      kind: 'waitFor',
      text: 'main',
      label: 'prompt shows the branch from HEAD',
      readingPauseMs: 200,
    },
    {
      kind: 'waitFor',
      text: 'MERGING',
      label: 'prompt shows the merge operation in progress',
      readingPauseMs: 200,
    },
    {
      kind: 'waitFor',
      text: '[=?]',
      label: 'prompt shows the conflicted and untracked status marks painted late',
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
