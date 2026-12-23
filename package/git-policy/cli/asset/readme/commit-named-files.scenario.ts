/**
 Records two staged edits where a commit without a pathspec is refused, the
 same commit naming one file succeeds, and the other file stays staged.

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
 Repository configuration that allows staging both edited notes with `git add .`.
 */
const POLICY_CONFIGURATION = [
  '{',
  '  "policies": {',
  '    "add-explicit": "off"',
  '  }',
  '}',
  '',
].join('\n',);

/**
 Shell startup that prepares the sample repository before the first prompt.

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
    String.raw`printf 'second note\n' > todo.txt`,
    'git add notes.txt todo.txt monochromatic-git-policy-cli.config.jsonc',
    'git commit --quiet --message "Start the notes" -- notes.txt todo.txt monochromatic-git-policy-cli.config.jsonc',
    String.raw`printf 'first note edited\n' > notes.txt`,
    String.raw`printf 'second note edited\n' > todo.txt`,
    '',
  ].join('\n',);
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'commit-named-files',
  title: 'A refused commit helps a named commit leave the other file uncommitted',
  columns: 100,
  rows: 29,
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
      label: 'edited note shown before committing it',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the note',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cat todo.txt',
    },
    {
      kind: 'waitFor',
      text: 'second note edited',
      label: 'edited todo shown before committing the note',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the todo',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git add .',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after staging both edits',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'git commit --message "Tidy notes"',
    },
    {
      kind: 'waitFor',
      text: 'pass --no-enforce-only to bypass for this invocation."}',
      label: 'refusal of a commit without a pathspec',
      readingPauseMs: 2_500,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the refused commit',
    },
    {
      kind: 'type',
      text: 'git commit --quiet --message "Tidy notes" -- notes.txt',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the named commit',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'git show --stat --format=%s HEAD',
    },
    {
      kind: 'waitFor',
      text: 'Tidy notes',
      label: 'subject of the named commit',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: '1 file changed, 1 insertion(+), 1 deletion(-)',
      label: 'named commit holds only notes.txt',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the named commit',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git status --short',
    },
    {
      kind: 'waitFor',
      text: 'M  todo.txt',
      label: 'todo left staged beside the named commit',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the status',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cat todo.txt',
    },
    {
      kind: 'waitFor',
      text: 'second note edited',
      label: 'todo still holding its edited text',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the todo still there',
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
