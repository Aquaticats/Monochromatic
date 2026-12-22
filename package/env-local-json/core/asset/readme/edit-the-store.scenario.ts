/**
 Records `env-local-json edit` running a scripted editor on the decrypted
 store and encrypting the changed value back.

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
 Prompt of the recorded shell inside the invented project folder.
 */
const APP_PROMPT = 'recorder@recording:~/app$ ';

/**
 Logger fallback notice the CLI's file sink prints while its own sops or
 editor child is still producing output.
 */
const LOGGER_NOTICE =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Line the scripted editor prints through the sops child.
 */
const EDITOR_LINE = 'the editor wrote the new LINKUP_API_KEY value';

/**
 Shell start-up that writes the invented project files, a fresh age identity
 and the encrypted store for its public key before the first prompt.

 @returns `.bashrc` text for the sample file
 */
function bashrcWithFreshStore(): string {
  return [
    'mkdir --parents -- "$HOME/app" "$HOME/.config/monochromatic-dev"',
    'age-keygen -pq=false -o "$HOME/.config/monochromatic-dev/age.txt" >/dev/null 2>&1',
    'chmod 600 "$HOME/.config/monochromatic-dev/age.txt"',
    `printf '%s\\n' '{"EXA_API_KEY":"invented-exa-key-0001","LINKUP_API_KEY":"invented-linkup-key","SMTP_PASSWORD":"invented-smtp-password-0001"}' > "$HOME/plain-store.json"`,
    'sops --encrypt --age "$(age-keygen -y "$HOME/.config/monochromatic-dev/age.txt")" --input-type json --output-type json "$HOME/plain-store.json" > "$HOME/app/.env.local.json"',
    'rm "$HOME/plain-store.json"',
    '',
  ].join('\n',);
}

/**
 Text of the child program that prints the length of one masked key.

 @returns module text for the sample file
 */
function keyLengthText(): string {
  return [
    "const key = process.env.LINKUP_API_KEY ?? '';",
    "console.log('LINKUP_API_KEY has ' + key.length + ' characters');",
    '',
  ].join('\n',);
}

/**
 Text of the scripted editor that replaces one value and leaves the rest.

 @returns module text for the sample file
 */
function changeValueText(): string {
  return [
    "import { readFileSync, writeFileSync } from 'node:fs';",
    'const path = process.argv[2];',
    "const values = JSON.parse(readFileSync(path, 'utf8'));",
    "values.LINKUP_API_KEY = 'invented-linkup-key-replaced-by-the-editor';",
    'writeFileSync(path, JSON.stringify(values, null, 2));',
    "console.log('the editor wrote the new LINKUP_API_KEY value');",
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'edit-the-store',
  title: 'env-local-json edit changes a value in the encrypted store through an editor',
  columns: 100,
  rows: 27,
  container: {
    packages: [
      'sops',
      'age',
    ],
  },
  sampleFiles: [
    {
      path: 'app/pnpm-workspace.yaml',
      from: 'files/workspace-pnpm-workspace.yaml',
    },
    {
      path: 'app/key-length.mjs',
      content: keyLengthText(),
    },
    {
      path: 'app/change-value.mjs',
      content: changeValueText(),
    },
    {
      path: '.bashrc',
      content: bashrcWithFreshStore(),
    },
  ],
  unorderedLines: [
    LOGGER_NOTICE,
    EDITOR_LINE,
    'LINKUP_API_KEY has 19 characters',
    'LINKUP_API_KEY has 42 characters',
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cd app',
    },
    {
      kind: 'waitFor',
      text: APP_PROMPT,
      label: 'prompt in the project folder',
    },
    {
      kind: 'type',
      text: 'cut --characters=1-37 .env.local.json | head --lines=4',
    },
    {
      kind: 'waitFor',
      text: 'LINKUP_API_KEY',
      label: 'encrypted entry of the store',
    },
    {
      kind: 'waitFor',
      text: APP_PROMPT,
      label: 'prompt after the encrypted store',
    },
    {
      kind: 'type',
      text: 'cat change-value.mjs',
    },
    {
      kind: 'waitFor',
      text: EDITOR_LINE,
      label: 'shown scripted editor',
    },
    {
      kind: 'waitFor',
      text: APP_PROMPT,
      label: 'prompt after the shown editor',
    },
    {
      kind: 'type',
      text: 'env-local-json exec --keys LINKUP_API_KEY -- node key-length.mjs',
    },
    {
      kind: 'waitFor',
      text: 'LINKUP_API_KEY has 19 characters',
      label: 'length of the stored value before the edit',
    },
    {
      kind: 'waitFor',
      text: APP_PROMPT,
      label: 'prompt after the length before the edit',
    },
    {
      kind: 'type',
      text: 'EDITOR="node change-value.mjs" env-local-json edit .env.local.json',
    },
    {
      kind: 'waitFor',
      text: EDITOR_LINE,
      label: 'line printed by the scripted editor',
    },
    {
      kind: 'waitFor',
      text: APP_PROMPT,
      label: 'prompt after the edit',
    },
    {
      kind: 'type',
      text: 'env-local-json exec --keys LINKUP_API_KEY -- node key-length.mjs',
    },
    {
      kind: 'waitFor',
      text: 'LINKUP_API_KEY has 42 characters',
      label: 'length of the stored value after the edit',
    },
    {
      kind: 'waitFor',
      text: APP_PROMPT,
      label: 'prompt after the length after the edit',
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
