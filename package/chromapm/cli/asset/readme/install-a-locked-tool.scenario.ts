/**
 Records `chromapm install --frozen-lockfile` downloading a locked tool from a
 local stand-in server, linking its program and running it.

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
 Invented tool's program output, which the downloaded file prints.
 */
const PROGRAM_OUTPUT = 'trimly 1.4.0: checked 3 files';

/**
 Shell text of the stand-in download file, whose SHA-256 the lock records.
 */
const STANDIN_DOWNLOAD = [
  '#!/bin/sh',
  '# Stand-in download for the recording: an invented trimly 1.4.0.',
  `echo "${PROGRAM_OUTPUT}"`,
  '',
].join('\n',);

/**
 Startup of the invented home's `.bashrc`, which prepares the stand-in server
 and puts the exposure folder on `PATH` before the first prompt.
 */
const STANDIN_SETUP = [
  '# Stand-in setup for the recording: openssl serves the invented file on loopback and the exposure folder joins PATH.',
  'export SSL_CERT_FILE="$HOME/standin/cert.pem"',
  'export PATH="$HOME/.cache/chromapm-bin:$PATH"',
  'openssl req -x509 -newkey rsa:2048 -nodes -keyout "$HOME/standin/key.pem" -out "$HOME/standin/cert.pem" -days 1 -subj /CN=127.0.0.1 -addext subjectAltName=IP:127.0.0.1 -addext basicConstraints=critical,CA:FALSE -addext keyUsage=critical,digitalSignature -addext extendedKeyUsage=serverAuth >/dev/null 2>&1',
  '(cd "$HOME/standin" && openssl s_server -quiet -accept 8443 -cert cert.pem -key key.pem -WWW >"$HOME/standin/server.log" 2>&1 &)',
  'until curl --insecure --silent --output /dev/null --max-time 2 https://127.0.0.1:8443/downloads/trimly-1.4.0-linux-x64; do sleep 0.05; done',
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'install-a-locked-tool',
  title: 'chromapm installs a locked tool and links its program',
  columns: 100,
  rows: 16,
  sampleFiles: [
    {
      path: '.bashrc',
      content: STANDIN_SETUP,
    },
    {
      path: 'chromapm.plan.jsonc',
      from: 'files/workspace-chromapm-plan.jsonc',
    },
    {
      path: 'chromapm.lock.json',
      from: 'files/workspace-chromapm-lock.json',
    },
    {
      path: 'standin/downloads/trimly-1.4.0-linux-x64',
      content: STANDIN_DOWNLOAD,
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
      text: 'cat chromapm.plan.jsonc',
    },
    {
      kind: 'waitFor',
      text: 'github:invented/trimly@1.4.0',
      label: 'invented plan entry',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the plan',
    },
    {
      kind: 'type',
      text: 'cat chromapm.lock.json',
    },
    {
      kind: 'waitFor',
      text: 'https://127.0.0.1:8443/downloads/trimly-1.4.0-linux-x64',
      label: 'lock download URL',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the lock',
    },
    {
      kind: 'type',
      text: 'cat standin/downloads/trimly-1.4.0-linux-x64',
    },
    {
      kind: 'waitFor',
      text: PROGRAM_OUTPUT,
      label: 'stand-in download content',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the download file',
    },
    {
      kind: 'type',
      text: 'chromapm install --frozen-lockfile',
    },
    {
      kind: 'waitFor',
      text: 'chromapm install: 1 installed, 0 unchanged, 0 failed',
      label: 'install summary',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after install',
    },
    {
      kind: 'type',
      text: 'trimly',
    },
    {
      kind: 'waitFor',
      text: PROGRAM_OUTPUT,
      label: 'linked program output',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the linked program',
    },
    {
      kind: 'type',
      text: 'chromapm list',
    },
    {
      kind: 'waitFor',
      text: 'chromapm list: 1 tool in sync with chromapm.lock.json',
      label: 'list summary',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after list',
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
