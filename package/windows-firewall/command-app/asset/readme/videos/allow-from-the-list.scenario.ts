/**
 Video of the terminal: wfwc lists a stopped program, a person allows it, looks at the decision and takes it back.
 */
import type { Scenario, } from '@monochromatic-dev/terminal-recording-windows-desktop-video/ts';

import {
  PHOTO_BACKUP_WAS_STOPPED_AND_NOBODY_ANSWERED,
  WFWC_PROGRAMS,
} from './windows-machine-for-the-videos.ts';

/**
 Scenario the video tool plays.
 */
const scenario: Scenario = {
  name: 'allow-from-the-list',
  sourceFolder: 'package/windows-firewall/rule-core-rust',
  posterAtMs: 5_000,
  sentences: [
    'Stopped today, because nothing allows them yet:',
    'Let one use the internet:   ',
    'will be able to use the internet.',
    'Windows asks for your permission in its own window.',
    'Done. Try again in ',
    'Changed your mind?  ',
    '  works for one minute.',
    'This forgets what you decided about ',
    'It will be stopped again until you decide.',
    'To find any other rule on this PC:  ',
  ],
  pushFiles: WFWC_PROGRAMS,
  commands: PHOTO_BACKUP_WAS_STOPPED_AND_NOBODY_ANSWERED,
  steps: [
    {
      kind: 'wait',
      ms: 800,
    },
    {
      kind: 'type',
      text: 'wfwc',
    },
    {
      kind: 'wait',
      ms: 5_500,
    },
    {
      kind: 'type',
      text: 'wfwc allow 1',
    },
    {
      kind: 'wait',
      ms: 4_500,
    },
    {
      kind: 'type',
      text: 'y',
    },
    {
      kind: 'wait',
      ms: 3_500,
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
      ms: 5_000,
    },
    {
      kind: 'type',
      text: 'wfwc rules',
    },
    {
      kind: 'wait',
      ms: 5_500,
    },
    {
      kind: 'key',
      key: 'enter',
    },
    {
      kind: 'wait',
      ms: 1_000,
    },
    {
      kind: 'type',
      text: 'wfwc undo',
    },
    {
      kind: 'wait',
      ms: 4_500,
    },
    {
      kind: 'type',
      text: 'y',
    },
    {
      kind: 'wait',
      ms: 3_000,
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
      ms: 5_000,
    },
  ],
};

export default scenario;
