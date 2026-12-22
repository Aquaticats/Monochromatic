/**
 Records `git-clone-size` estimating one remote repository from cheap probes,
 with a labelled local stand-in for the remote.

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
 Longest pause, in milliseconds, for the viewer to read the input files.
 */
const INPUT_READING_PAUSE_MS = 1_200;

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'remote-repository',
  title: 'git-clone-size estimates a remote repository from cheap probes',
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
      text: 'git clone --bare -q .cache/demo-project .cache/demo-remote.git',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after creating the bare stand-in remote',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'git-clone-size file:///home/recorder/.cache/demo-remote.git | tail -n 1',
    },
    {
      kind: 'waitFor',
      text: 'deepen-extrapolation(repack-corrected)+branch correction',
      label: 'final remote estimate',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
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
