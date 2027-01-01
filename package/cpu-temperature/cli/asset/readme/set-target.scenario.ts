/**
 Records `setMaxCpuTemp` writing a Celsius target and turning control off in a
 sample `/run/set-max-cpu-temp` folder.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Command that prints the target with a trailing line break.
 */
const SHOW_TARGET = 'bat sample-run/set-max-cpu-temp/target; echo';

/**
 Shell start-up that mounts the sample runtime folder over `/run` inside a
 private user and mount namespace, the way the installed service's
 `RuntimeDirectory` provides it.
 */
const HOME_BASHRC = [
  '# Invented shell start-up for the recording: enters a private user and mount',
  '# namespace and mounts the sample runtime folder over /run.',
  "exec unshare --user --map-root-user --mount --propagation private /bin/bash --noprofile --norc -c '",
  'mount --bind "$HOME/sample-run" /run',
  'eval "exec $RECORDING_START"',
  "'",
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'set-target',
  title: 'setMaxCpuTemp sets and turns off the live CPU temperature target',
  columns: 80,
  rows: 10,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'sample-run/set-max-cpu-temp/target',
      content: 'off',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: SHOW_TARGET,
      inShell: {
        pwsh: `${SHOW_TARGET} ""`,
      },
    },
    {
      kind: 'waitFor',
      text: 'off',
      label: 'target starts off',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the starting target',
    },
    {
      kind: 'type',
      text: 'setMaxCpuTemp 80',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after setting the target',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: SHOW_TARGET,
      inShell: {
        pwsh: `${SHOW_TARGET} ""`,
      },
    },
    {
      kind: 'waitFor',
      text: '80',
      label: 'target holds 80',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the target',
    },
    {
      kind: 'type',
      text: 'setMaxCpuTemp off',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after turning control off',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: SHOW_TARGET,
      inShell: {
        pwsh: `${SHOW_TARGET} ""`,
      },
    },
    {
      kind: 'waitFor',
      text: 'off',
      label: 'target is off again',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the off target',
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
