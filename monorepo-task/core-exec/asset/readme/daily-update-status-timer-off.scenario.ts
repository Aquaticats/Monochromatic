/**
 Records `task-daily-update-status` reporting a disabled daily update timer
 from labelled service manager stand-ins and a prepared Git repository.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Invented repository folder under the recorded home.
 */
const REPOSITORY = 'Projects/update-demo';

/**
 Shell start-up that installs the labelled stand-ins, prepares the invented
 Git repository, and maps the package bin name to its installed bundle.

 @returns `.bashrc` text for the invented home folder
 */
function bashrcText(): string {
  return [
    'mkdir --parents "$HOME/bin"',
    'chmod u+x "$HOME/stand-in/systemctl.ts" "$HOME/stand-in/systemd-analyze.ts"',
    'ln --symbolic --force -- "$HOME/stand-in/systemctl.ts" "$HOME/bin/systemctl"',
    'ln --symbolic --force -- "$HOME/stand-in/systemd-analyze.ts" "$HOME/bin/systemd-analyze"',
    'export PATH="$HOME/bin:$PATH"',
    `cd "$HOME/${REPOSITORY}"`,
    'git init --quiet --initial-branch=main',
    'git config user.name demo',
    'git config user.email demo@example.invalid',
    'git config commit.gpgsign false',
    "export GIT_AUTHOR_DATE='2020-01-01T00:00:00 +0000'",
    'export GIT_COMMITTER_DATE="$GIT_AUTHOR_DATE"',
    'git add chromapm.lock.json',
    "git commit --quiet --message 'first draft' -- chromapm.lock.json",
    // A command file, and no function, so that every recorded shell finds it.
    'mkdir --parents "$HOME/.local/bin" && export PATH="$HOME/.local/bin:$PATH"',
    String.raw`printf '#!/bin/sh\nexec node "%s" "$@"\n' "$HOME/node_modules/@monochromatic-dev/monorepo-task-core-exec/dist/readme-daily-update-status.mjs" > "$HOME/.local/bin/task-daily-update-status"`,
    'chmod +x "$HOME/.local/bin/task-daily-update-status"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'daily-update-status-timer-off',
  title: 'task-daily-update-status reports a disabled daily update timer',
  columns: 100,
  rows: 13,
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
    {
      path: 'stand-in/systemctl.ts',
      from: 'files/standin-systemctl.ts',
    },
    {
      path: 'stand-in/systemd-analyze.ts',
      from: 'files/standin-systemd-analyze.ts',
    },
    {
      path: `${REPOSITORY}/chromapm.lock.json`,
      from: 'files/daily-update-demo-chromapm-lock.json',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt in the prepared repository',
    },
    {
      kind: 'type',
      text: 'bat chromapm.lock.json',
    },
    {
      kind: 'waitFor',
      text: '"schemaVersion": 1',
      label: 'shown toolchain lock file',
      readingPauseMs: 700,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the lock file',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git --no-pager log --format=%s',
    },
    {
      kind: 'waitFor',
      text: 'first draft',
      label: 'shown repository history',
      readingPauseMs: 700,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the history',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'task-daily-update-status',
    },
    {
      kind: 'waitFor',
      text: 'The daily update timer is off',
      label: 'status sentence',
      readingPauseMs: 2_500,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the status sentence',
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
