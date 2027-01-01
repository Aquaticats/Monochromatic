/**
 Video of the window that asks: a program is stopped, a person allows it for an hour, and wfwc lists that decision.
 */
import type { Scenario, } from '@monochromatic-dev/terminal-recording-windows-desktop-video/ts';

import {
  WFWC_PROGRAMS,
  WFWC_RUNS_AND_PHOTO_BACKUP_WANTS_OUT,
} from './windows-machine-for-the-videos.ts';

/**
 Scenario the video tool plays.
 */
const scenario: Scenario = {
  name: 'answer-the-window',
  sourceFolder: 'package/windows-firewall/rule-core-rust',
  posterAtMs: 8_000,
  sentences: [
    'was stopped from reaching ',
    'Your answer also covers its updates.',
    'this program',
    'until the PC restarts',
    '1 hour',
    'What you decided:',
    'To find one in the list:  ',
    'Type a number to change or delete one, or press Enter to leave: ',
    'Signed by ',
  ],
  pushFiles: WFWC_PROGRAMS,
  commands: WFWC_RUNS_AND_PHOTO_BACKUP_WANTS_OUT,
  steps: [
    {
      kind: 'wait',
      ms: 800,
    },
    {
      kind: 'type',
      text: 'photo-backup',
    },
    {
      kind: 'wait',
      ms: 6_000,
    },
    {
      kind: 'click',
      x: 898,
      y: 611,
    },
    {
      kind: 'wait',
      ms: 2_500,
    },
    {
      kind: 'click',
      x: 898,
      y: 414,
    },
    {
      kind: 'wait',
      ms: 1_500,
    },
    {
      kind: 'click',
      x: 652,
      y: 669,
    },
    {
      kind: 'wait',
      ms: 2_500,
    },
    {
      kind: 'type',
      text: 'wfwc rules',
    },
    {
      kind: 'wait',
      ms: 6_500,
    },
    {
      kind: 'key',
      key: 'enter',
    },
    {
      kind: 'wait',
      ms: 1_500,
    },
  ],
};

export default scenario;
