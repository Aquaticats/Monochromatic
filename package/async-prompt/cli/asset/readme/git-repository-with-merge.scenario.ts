/**
 Records moving into a Git repository with a merge in progress, so the prompt
 shows the folder, branch and unfinished operation read from `.git` files.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Line that loads the hook the way the README tells a person to.
 */
const HOME_BASHRC = 'eval "$(async-prompt init bash)"\n';

/**
 Minimal repository configuration for the invented unborn branch.
 */
const REPOSITORY_CONFIG = [
  '[core]',
  '\trepositoryformatversion = 0',
  '\tfilemode = true',
  '\tbare = false',
  '\tlogallrefupdates = true',
  '',
].join('\n',);

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'git-repository-with-merge',
  title: 'async-prompt shows the Git branch and merge operation after moving into a repository',
  columns: 80,
  rows: 12,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'example-repo/.git/HEAD',
      content: 'ref: refs/heads/main\n',
    },
    {
      path: 'example-repo/.git/config',
      content: REPOSITORY_CONFIG,
    },
    {
      path: 'example-repo/.git/objects/.keep',
      content: '',
    },
    {
      path: 'example-repo/.git/refs/heads/.keep',
      content: '',
    },
    {
      path: 'example-repo/.git/MERGE_HEAD',
      content: 'pending merge\n',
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
      text: 'cd example-repo',
    },
    {
      kind: 'waitFor',
      text: '~/example-repo',
      label: 'prompt shows the repository folder',
    },
    {
      kind: 'waitFor',
      text: 'main',
      label: 'prompt shows the branch from HEAD',
    },
    {
      kind: 'waitFor',
      text: 'MERGING',
      label: 'prompt shows the merge operation in progress',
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
