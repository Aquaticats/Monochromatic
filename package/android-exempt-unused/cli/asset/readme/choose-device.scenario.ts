/**
 Records `android-exempt-unused` asking which device to use when two are
 connected, against a labelled stand-in `adb`.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell inside the invented project folder.
 */
const PROMPT = 'recorder@recording:~/phone$ ';

/**
 Startup that puts the stand-in `adb` first on `PATH`.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    '# Invented shell start-up for the recording: puts the stand-in adb first on PATH and keeps progress lines static.',
    'export ACCESSIBLE=1',
    'mkdir --parents "$HOME/bin"',
    'chmod u+x "$HOME/stand-in/adb.ts"',
    'ln --symbolic --force -- "$HOME/stand-in/adb.ts" "$HOME/bin/adb"',
    'export PATH="$HOME/bin:$PATH"',
    'cd "$HOME/phone"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'choose-device',
  title: 'android-exempt-unused asks which device to use when two are connected',
  columns: 100,
  rows: 23,
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
    {
      path: 'stand-in/adb.ts',
      from: 'files/standin-adb.ts',
    },
    {
      path: 'stand-in/adb-state.txt',
      content: [
        [
          'emulator-5554',
          'device',
          'com.invented.radio',
          '-',
        ].join(' ',),
        [
          'emulator-5556',
          'device',
          'com.invented.maps,com.invented.notes',
          'com.invented.notes',
        ].join(' ',),
        '',
      ].join('\n',),
    },
    {
      path: 'phone/node_modules/sample-installed-package.js',
      content: "export const installed = 'sample';\n",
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
      text: 'adb devices',
    },
    {
      kind: 'waitFor',
      text: 'emulator-5556',
      label: 'stand-in device list with both devices',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the device list',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'android-exempt-unused',
    },
    {
      kind: 'waitFor',
      text: 'Select a device',
      label: 'device picker question',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: 'confirm',
      label: 'device picker instructions',
      readingPauseMs: 1_500,
    },
    {
      kind: 'key',
      key: 'Down',
    },
    {
      kind: 'waitFor',
      text: 'emulator-5556',
      label: 'second device highlighted in the picker',
      readingPauseMs: 1_000,
    },
    {
      kind: 'key',
      key: 'Enter',
    },
    {
      kind: 'waitFor',
      text: 'Found 2 third-party apps (1 currently exempted)',
      label: 'second device apps loaded',
      readingPauseMs: 1_200,
    },
    {
      kind: 'waitFor',
      text: 'Checked apps are exempt from auto-revoke',
      label: 'app picker on the second device',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: 'currently exempted',
      label: 'second device pre-checked app',
      readingPauseMs: 1_500,
    },
    {
      kind: 'key',
      key: 'Enter',
    },
    {
      kind: 'waitFor',
      text: 'No changes; the device already matches your selection.',
      label: 'no changes outro',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the run',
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
