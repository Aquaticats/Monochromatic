/**
 Records `setMaxCpuTemp` writing a Celsius target and turning control off in a
 sample `/run/set-max-cpu-temp` folder.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Command that prints the target with a trailing line break.
 */
const CAT_TARGET = 'cat sample-run/set-max-cpu-temp/target; echo';

/**
 Shell start-up that mounts the sample runtime folder over `/run` inside a
 private user and mount namespace, the way the installed service's
 `RuntimeDirectory` provides it.
 */
const HOME_BASHRC = [
  '# Invented shell start-up for the recording: enters a private user and mount',
  '# namespace and mounts the sample runtime folder over /run.',
  'if [[ -z "$SAMPLE_SYSTEM_MOUNTED" ]]; then',
  '  export SAMPLE_SYSTEM_MOUNTED=1',
  '  exec unshare --user --map-root-user --mount --propagation private /bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
  'fi',
  String.raw`PS1='recorder@recording:\w$ '`,
  'mount --bind "$HOME/sample-run" /run',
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
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: CAT_TARGET,
    },
    {
      kind: 'waitFor',
      text: 'off',
      label: 'target starts off',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the starting target',
    },
    {
      kind: 'type',
      text: 'setMaxCpuTemp 80',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after setting the target',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: CAT_TARGET,
    },
    {
      kind: 'waitFor',
      text: '80',
      label: 'target holds 80',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after reading the target',
    },
    {
      kind: 'type',
      text: 'setMaxCpuTemp off',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after turning control off',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: CAT_TARGET,
    },
    {
      kind: 'waitFor',
      text: 'off',
      label: 'target is off again',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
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
