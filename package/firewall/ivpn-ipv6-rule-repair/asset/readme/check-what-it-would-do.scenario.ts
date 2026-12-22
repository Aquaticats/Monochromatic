/**
 Records `ivpn-ipv6-rule-repair --check` reporting the repair it would make
 and leaving the chains as they are.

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
 Startup of the invented home's `.bashrc`, which writes the invented chains
 and the `wg0` interface in the container's own network namespace before the
 first prompt.

 @returns `.bashrc` text for the sample file
 */
function setup(): string {
  return [
    'node "$HOME/setup/setup-ivpn-chains.ts" >"$HOME/setup.log" 2>&1 || cat "$HOME/setup.log"',
    '',
  ].join('\n',);
}

/**
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'check-what-it-would-do',
  title: 'ivpn-ipv6-rule-repair --check reports the repair without changing a rule',
  columns: 100,
  rows: 14,
  container: {
    capabilities: ['NET_ADMIN',],
    kernelModules: ['wireguard',],
  },
  sampleFiles: [
    {
      path: 'setup/setup-ivpn-chains.ts',
      from: 'files/setup-ivpn-chains.ts',
    },
    {
      path: '.bashrc',
      content: setup(),
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
      timeoutMs: 60_000,
    },
    {
      kind: 'type',
      text: 'ip6tables -t nat -S IVPN_ST_POSTROUTING',
    },
    {
      kind: 'waitFor',
      text: '-A IVPN_ST_POSTROUTING -o 1 -m cgroup',
      label: 'nat rule naming the missing interface',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the nat chain',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: 'ivpn-ipv6-rule-repair --check',
    },
    {
      kind: 'waitFor',
      text: '[ivpn-ipv6-rule-repair] info: would repaired:',
      label: 'would repair line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the check',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'ip6tables -t nat -S IVPN_ST_POSTROUTING',
    },
    {
      kind: 'waitFor',
      text: '-A IVPN_ST_POSTROUTING -o 1 -m cgroup',
      label: 'unchanged nat rule',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the unchanged nat chain',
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
