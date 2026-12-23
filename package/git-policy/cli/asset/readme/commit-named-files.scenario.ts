/**
 Records commits that name their files succeeding while a commit without a
 pathspec is refused and `--no-only` commits the whole index.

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
    'git add notes.txt todo.txt',
    'git commit --quiet --message "Start the notes" -- notes.txt todo.txt',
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
  title: 'Named commits succeed and a commit without a pathspec is refused',
  columns: 100,
  rows: 28,
  sampleFiles: [
    {
      path: '.bashrc',
      content: sampleRepositoryBashrc(),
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
      label: 'edited todo shown before committing it',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the todo',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git add notes.txt',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after staging one named path',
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
      text: ' M todo.txt',
      label: 'todo left uncommitted beside the named file',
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
      text: 'git add todo.txt',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after staging the todo',
    },
    {
      kind: 'type',
      text: 'git commit --message "Update todo"',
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
      text: 'git commit --quiet --message "Update todo" --no-only',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after committing the whole index',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'git show --stat --format=%s HEAD',
    },
    {
      kind: 'waitFor',
      text: 'Update todo',
      label: 'subject of the whole-index commit',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after showing the whole-index commit',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git status --short',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the clean status',
      readingPauseMs: 1_000,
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
