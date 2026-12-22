/**
 Records `android-exempt-unused` exempting one app and reverting another in
 one selection, against a labelled stand-in `adb`.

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
 Appops operation the recorded CLI manages.
 */
const AUTO_REVOKE_OP = 'AUTO_REVOKE_PERMISSIONS_IF_UNUSED';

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
  name: 'exempt-and-revert',
  title: 'android-exempt-unused exempts one app and reverts another in one selection',
  columns: 100,
  rows: 30,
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
      content: `${[
        'emulator-5554',
        'device',
        'com.invented.maps,com.invented.notes,com.invented.photos,com.invented.radio',
        'com.invented.notes',
      ].join(' ',)}\n`,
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
      text: 'emulator-5554',
      label: 'stand-in device list',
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
      text: `adb shell cmd appops query-op ${AUTO_REVOKE_OP} ignore`,
    },
    {
      kind: 'waitFor',
      text: 'com.invented.notes',
      label: 'currently exempted app printed by adb',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the current exemption state',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'android-exempt-unused',
    },
    {
      kind: 'waitFor',
      text: 'Checked apps are exempt from auto-revoke',
      label: 'app picker question',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: 'confirm',
      label: 'app picker instructions',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: ' ',
      enter: false,
    },
    {
      kind: 'waitFor',
      text: 'com.invented.maps',
      label: 'maps checked in the picker',
      readingPauseMs: 1_000,
    },
    {
      kind: 'key',
      key: 'Down',
    },
    {
      kind: 'waitFor',
      text: 'currently exempted',
      label: 'notes highlighted in the picker',
      readingPauseMs: 1_000,
    },
    {
      kind: 'type',
      text: ' ',
      enter: false,
    },
    {
      kind: 'waitFor',
      text: 'com.invented.notes',
      label: 'notes unchecked in the picker',
      readingPauseMs: 1_000,
    },
    {
      kind: 'key',
      key: 'Enter',
    },
    {
      kind: 'waitFor',
      text: 'Pending changes',
      label: 'pending changes note',
      readingPauseMs: 1_200,
    },
    {
      kind: 'waitFor',
      text: 'Apply 2 change(s) to the device?',
      label: 'confirmation question',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'y',
      enter: false,
    },
    {
      kind: 'waitFor',
      text: 'Done.',
      label: 'applied changes',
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
      text: `adb shell cmd appops query-op ${AUTO_REVOKE_OP} ignore`,
    },
    {
      kind: 'waitFor',
      text: 'com.invented.maps',
      label: 'exempted app printed by adb after the run',
      readingPauseMs: 1_200,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the new exemption state',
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
