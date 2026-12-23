/**
 Records `ivpn-ipv6-rule-repair` replacing the nat rule that names the missing
 interface `1` with the interface of the IPv6 default route, and adding the
 group's drop rule to the two IPv6 filter chains.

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
  name: 'repair-rule-and-blocks',
  title: 'ivpn-ipv6-rule-repair repairs the nat rule and adds the drop rule',
  columns: 100,
  rows: 25,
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
      text: 'ivpn-ipv6-rule-repair',
    },
    {
      kind: 'waitFor',
      text: '[ivpn-ipv6-rule-repair] info: repaired:',
      label: 'repaired line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the repair',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'ip6tables -t nat -S IVPN_ST_POSTROUTING',
    },
    {
      kind: 'waitFor',
      text: '-A IVPN_ST_POSTROUTING -o wg0 -m cgroup',
      label: 'repaired nat rule',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the repaired nat chain',
      readingPauseMs: 600,
    },
    {
      kind: 'type',
      text: 'ip6tables -t filter -S IVPN_ST_OUTPUT',
    },
    {
      kind: 'waitFor',
      text: '-A IVPN_ST_OUTPUT -m cgroup --cgroup 1230393422 -j DROP',
      label: 'added drop rule',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the filter chain',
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
