/**
 Records `wg-allowedips` subtracting disallowed ranges from an allowed set.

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
 Logger fallback notice the process writes while its file sink verifies
 concurrently with the command's own output (issue 7174).
 */
const LOGGER_FALLBACK =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Allowed input with IPv4 and IPv6 documentation ranges.
 */
const ALLOWED = [
  '10.0.0.0/8',
  '2001:db8::/126',
  '',
].join('\n',);

/**
 Disallowed input whose ranges leave the loopback space covered.
 */
const DISALLOWED = [
  '10.0.0.0/9',
  '2001:db8::/127',
  '127.0.0.0/8',
  '::1/128',
  '',
].join('\n',);

/**
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'subtract-disallowed',
  title: 'wg-allowedips subtracts disallowed ranges from the allowed set',
  columns: 90,
  rows: 16,
  sampleFiles: [
    {
      path: 'allowed.txt',
      content: ALLOWED,
    },
    {
      path: 'disallowed.txt',
      content: DISALLOWED,
    },
  ],
  unorderedLines: [LOGGER_FALLBACK,],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'head allowed.txt disallowed.txt',
    },
    {
      kind: 'waitFor',
      text: '::1/128',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after showing the files',
    },
    {
      kind: 'type',
      text: 'wg-allowedips --allowed allowed.txt --disallowed disallowed.txt',
    },
    {
      kind: 'waitFor',
      text: '10.128.0.0/9, 2001:db8::2/127',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the value',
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
