/**
 Video of the first start of wfwc: its question, the permission window of Windows, and what holds afterwards.
 */
import type { Scenario, } from '@monochromatic-dev/terminal-recording-windows-desktop-video/ts';

import {
  TURN_FIREWALL_ON,
  WFWC_PROGRAMS,
} from './windows-machine-for-the-videos.ts';

/**
 Scenario the video tool plays.
 */
const scenario: Scenario = {
  name: 'first-start',
  sourceFolder: 'package/windows-firewall/rule-core-rust',
  posterAtMs: 7_000,
  sentences: [
    String.raw`put the programs in C:\Program Files\wfwc`,
    'install the background service',
    'start the background service',
    'remember what Windows stops, so wfwc can list it and ask about it',
    'make the word wfwc work in every terminal',
    'put wfwc in Installed apps in Windows settings',
    'Type y to do it, or press Enter to leave it: ',
    'Setting up needs an administrator. Windows asks for permission next.',
    'wfwc is set up.',
    String.raw`The programs are in C:\Program Files\wfwc.`,
    'The background service is installed and running.',
    'wfwc remembers what Windows stops.',
    'The word wfwc works in every new terminal.',
    'Windows Firewall is on.',
    'No program you did not decide on was stopped today.',
    'See what you have decided:  ',
  ],
  pushFiles: WFWC_PROGRAMS,
  commands: [TURN_FIREWALL_ON,],
  steps: [
    {
      kind: 'wait',
      ms: 800,
    },
    {
      kind: 'type',
      text: 'cd Downloads',
    },
    {
      kind: 'wait',
      ms: 700,
    },
    {
      kind: 'type',
      text: String.raw`.\wfwc`,
    },
    {
      kind: 'wait',
      ms: 6_000,
    },
    {
      kind: 'type',
      text: 'y',
    },
    {
      kind: 'wait',
      ms: 4_500,
    },
    {
      kind: 'key',
      key: 'left',
    },
    {
      kind: 'wait',
      ms: 700,
    },
    {
      kind: 'key',
      key: 'enter',
    },
    {
      kind: 'wait',
      ms: 8_000,
    },
  ],
};

export default scenario;
