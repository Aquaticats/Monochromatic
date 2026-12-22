/**
 Records `wg-quicker up` bringing a tunnel up and showing what it made.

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
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'up',
  title: 'wg-quicker brings a WireGuard tunnel up',
  columns: 110,
  rows: 36,
  container: {
    capabilities: ['NET_ADMIN',],
    sysctls: ['net.ipv4.conf.all.src_valid_mark=1',],
    packages: ['wireguard-tools',],
    kernelModules: ['wireguard',],
  },
  sampleFiles: [
    {
      path: 'wg0.conf',
      from: 'files/wg0.conf',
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
      text: 'wg-quicker up wg0.conf',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after up',
      timeoutMs: 60_000,
    },
    {
      kind: 'type',
      text: 'wg show wg0',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after wg show',
    },
    {
      kind: 'type',
      text: 'ip -4 rule show',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after ip rule',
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
