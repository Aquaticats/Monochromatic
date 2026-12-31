/**
 Records `wg-quicker` refusing a mistyped interface name and its present
 error output.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'mistyped-name',
  title: 'wg-quicker refuses a mistyped interface name',
  columns: 110,
  rows: 30,
  container: {
    capabilities: ['NET_ADMIN',],
    sysctls: ['net.ipv4.conf.all.src_valid_mark=1',],
    packages: ['wireguard-tools',],
    kernelModules: ['wireguard',],
  },
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: "wg-quicker up 'wg 0'",
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the refused name',
      timeoutMs: 60_000,
    },
    {
      kind: 'type',
      text: 'exit',
      inShell: {
        // Plain `exit` ends PowerShell with 0 whatever the last command returned.
        pwsh: 'exit $LASTEXITCODE',
      },
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
