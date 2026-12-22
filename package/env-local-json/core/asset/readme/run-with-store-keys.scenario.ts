/**
 Records `env-local-json exec` giving a child only the requested store keys
 and masking their values in its output.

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
 Shell start-up that writes the invented project files and a fresh age
 identity and encrypted store before the first prompt.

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
 Text of the child program that prints the environment variables it looks at.

 @returns module text for the sample file
 */
function printKeysText(): string {
  return [
    "const names = ['EXA_API_KEY', 'LINKUP_API_KEY', 'SMTP_PASSWORD'];",
    'for (const name of names) {',
    "  console.log(name + '=' + (process.env[name] ?? '(unset)'));",
    '}',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'run-with-store-keys',
  title: 'env-local-json runs a child with the requested store keys and masks their values',
  columns: 100,
  rows: 21,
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
      path: 'app/keys.mjs',
      content: printKeysText(),
    },
    {
      path: '.bashrc',
      content: bashrcWithFreshStore(),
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
      text: "stat --format='%a %n' .config/monochromatic-dev/age.txt",
    },
    {
      kind: 'waitFor',
      text: '600 .config/monochromatic-dev/age.txt',
      label: 'mode of the fresh age identity',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the identity mode',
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
      text: 'SMTP_PASSWORD',
      label: 'encrypted values of the store',
    },
    {
      kind: 'waitFor',
      text: APP_PROMPT,
      label: 'prompt after the encrypted store',
    },
    {
      kind: 'type',
      text: 'cat keys.mjs',
    },
    {
      kind: 'waitFor',
      text: "console.log(name + '=' + (process.env[name] ?? '(unset)'));",
      label: 'child program source',
    },
    {
      kind: 'waitFor',
      text: APP_PROMPT,
      label: 'prompt after the child program',
    },
    {
      kind: 'type',
      text: 'env-local-json exec --keys EXA_API_KEY,LINKUP_API_KEY -- node keys.mjs',
    },
    {
      kind: 'waitFor',
      text: 'SMTP_PASSWORD=(unset)',
      label: 'masked output of the child',
    },
    {
      kind: 'waitFor',
      text: APP_PROMPT,
      label: 'prompt after the masked output',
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
