/**
 Records `git restore` refusing to discard an uncommitted edit, saving the edit
 as a patch, restoring the file with the named opt-out, and applying the patch
 to bring the edit back.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell inside the prepared sample repository.
 */
const REPO_PROMPT = 'recorder@recording:~/Projects/example-repo$ ';

/**
 Repository configuration listing the discarding rule the recording shows.
 */
const POLICY_CONFIGURATION = [
  '{',
  '  "policies": {',
  '    "linked-worktree-only": "error"',
  '  }',
  '}',
  '',
].join('\n',);

/**
 Shell startup that prepares the sample repository with one uncommitted edit.

 @returns `.bashrc` text for the invented home folder
 */
function sampleRepositoryBashrc(): string {
  return [
    'mkdir --parents "$HOME/Projects/example-repo"',
    'cd "$HOME/Projects/example-repo"',
    'git init --quiet --initial-branch=main',
    'git config user.name "Example Author"',
    'git config user.email "author@example.com"',
    'git config commit.gpgsign false',
    'git config color.ui false',
    'git config core.pager cat',
    String.raw`printf 'first note\n' > notes.txt`,
    'git add notes.txt monochromatic-git-policy-cli.config.jsonc',
    'git commit --quiet --message "Start the notes" -- notes.txt monochromatic-git-policy-cli.config.jsonc',
    String.raw`printf 'first note edited\n' > notes.txt`,
    '',
  ].join('\n',);
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'refuse-discarding-edit',
  title: 'git restore refuses an edit that the saved patch brings back',
  columns: 100,
  rows: 36,
  sampleFiles: [
    {
      path: '.bashrc',
      content: sampleRepositoryBashrc(),
    },
    {
      path: 'Projects/example-repo/monochromatic-git-policy-cli.config.jsonc',
      content: POLICY_CONFIGURATION,
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'first prompt in the prepared repository',
      timeoutMs: 60_000,
    },
    {
      kind: 'type',
      text: 'cat monochromatic-git-policy-cli.config.jsonc',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the policy configuration',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'cat notes.txt',
    },
    {
      kind: 'waitFor',
      text: 'first note edited',
      label: 'uncommitted edit shown before discarding it',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the edit',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'git restore notes.txt',
    },
    {
      kind: 'waitFor',
      text: '-- <path>."',
      label: 'refusal naming the opt-out that restores the file',
      readingPauseMs: 3_000,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the refused restore',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git diff -- notes.txt > backup.patch',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after saving the edit as a patch',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'cat backup.patch',
    },
    {
      kind: 'waitFor',
      text: '+first note edited',
      label: 'saved patch shown before applying it',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the saved patch',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git restore --no-enforce-worktree -- notes.txt',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the named opt-out restored the file',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'cat notes.txt',
    },
    {
      kind: 'waitFor',
      text: 'first note',
      label: 'committed text after the opt-out restored the file',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the restored file',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git apply backup.patch',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after applying the saved patch',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'cat notes.txt',
    },
    {
      kind: 'waitFor',
      text: 'first note edited',
      label: 'edit brought back by the saved patch',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the restored edit',
      readingPauseMs: 500,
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
