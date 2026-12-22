/**
 Records `git-clone-size` estimating one remote repository from cheap probes,
 with a labelled local stand-in for the remote.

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
 Shell startup that prepares the sample repository and its bare stand-in
 remote before the first prompt.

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
    'git clone --bare -q . "$HOME/Projects/r.git"',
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
  name: 'remote-repository',
  title: 'git-clone-size estimates a remote repository from cheap probes',
  columns: 100,
  rows: 11,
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
      text: 'git-clone-size file://$HOME/Projects/r.git | tail -n 1',
    },
    {
      kind: 'waitFor',
      text: 'deepen-extrapolation(repack-corrected)+branch correction',
      label: 'final remote estimate',
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt after the remote estimate',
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
