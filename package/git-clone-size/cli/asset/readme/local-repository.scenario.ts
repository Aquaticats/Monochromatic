/**
 Records `git-clone-size` measuring one complete local repository exactly.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell in the invented home folder.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Prompt of the recorded shell inside the sample repository.
 */
const PROJECT_PROMPT = 'recorder@recording:~/.cache/demo-project$ ';

/**
 Longest pause, in milliseconds, for the viewer to read the input files.
 */
const INPUT_READING_PAUSE_MS = 1_200;

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'local-repository',
  title: 'git-clone-size measures a complete local repository',
  columns: 110,
  rows: 14,
  sampleFiles: [
    {
      path: '.cache/demo-project/README.md',
      content: 'first draft\n',
    },
    {
      path: 'setup-demo-project.sh',
      from: 'files/setup-demo-project.sh',
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cat setup-demo-project.sh',
    },
    {
      kind: 'waitFor',
      text: 'git switch -q main',
      label: 'setup script text',
      readingPauseMs: INPUT_READING_PAUSE_MS,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the setup script text',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'bash setup-demo-project.sh',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after creating the sample repository',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cd .cache/demo-project',
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt inside the sample repository',
    },
    {
      kind: 'type',
      text: 'cat README.md notes.txt',
    },
    {
      kind: 'waitFor',
      text: 'prepare the release notes',
      label: 'sample file text',
      readingPauseMs: INPUT_READING_PAUSE_MS,
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt after the sample files',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git log --format=%s --all | sort',
    },
    {
      kind: 'waitFor',
      text: 'second draft',
      label: 'commit subjects',
      readingPauseMs: INPUT_READING_PAUSE_MS,
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt after the commit subjects',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git-clone-size --color=never .',
    },
    {
      kind: 'waitFor',
      text: 'local pack-objects (exact)',
      label: 'exact local measurement',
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
