/**
 Records `env-local-json migrate-age-identity` copying the legacy mise age
 identity into the monochromatic-dev configuration folder and leaving a
 second run with nothing to copy.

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
 Shell start-up that writes a fresh legacy mise age identity before the first
 prompt.

 @returns `.bashrc` text for the sample file
 */
function bashrcWithLegacyAgeIdentity(): string {
  return [
    'mkdir --parents -- "$HOME/.config/mise"',
    'age-keygen -pq=false -o "$HOME/.config/mise/age.txt" >/dev/null 2>&1',
    'chmod 600 "$HOME/.config/mise/age.txt"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'migrate-age-identity',
  title: 'env-local-json migrate-age-identity copies the legacy mise age identity',
  columns: 100,
  rows: 13,
  container: {
    packages: ['age',],
  },
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcWithLegacyAgeIdentity(),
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
      text: "stat --format='%a %n' .config/mise/age.txt",
    },
    {
      kind: 'waitFor',
      text: '600 .config/mise/age.txt',
      label: 'mode of the legacy age identity',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the legacy identity mode',
    },
    {
      kind: 'type',
      text: 'env-local-json migrate-age-identity',
    },
    {
      kind: 'waitFor',
      text: 'copied the age identity from /home/recorder/.config/mise/age.txt',
      label: 'copy message of the migration',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the migration',
    },
    {
      kind: 'type',
      text: "stat --format='%a %n' .config/mise/age.txt .config/monochromatic-dev/age.txt",
    },
    {
      kind: 'waitFor',
      text: '600 .config/monochromatic-dev/age.txt',
      label: 'mode of both identity files',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the identity modes',
    },
    {
      kind: 'type',
      text: 'env-local-json migrate-age-identity',
    },
    {
      kind: 'waitFor',
      text: 'already at /home/recorder/.config/monochromatic-dev/age.txt',
      label: 'message of a second migration',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the second migration',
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
