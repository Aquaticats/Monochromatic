/**
 Records `mvm` printing Beam's machine sizes and their hourly prices without
 making a machine, from a dated copy of Beam's published price list.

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
 Shell start-up that writes the dated Beam price-list copy before the first
 prompt.

 @returns `.bashrc` text for the invented home folder
 */
function sampleBashrc(): string {
  return [
    'node "$HOME/setup/write-beam-price-list.ts"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'sizes',
  title: 'mvm prints the sizes a Beam create would take and what an hour costs',
  columns: 100,
  rows: 22,
  sampleFiles: [
    {
      path: '.bashrc',
      content: sampleBashrc(),
    },
    {
      path: 'setup/write-beam-price-list.ts',
      from: 'files/write-beam-price-list.ts',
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
      text: 'cat ~/.cache/mvm/price-lists/beam.json',
    },
    {
      kind: 'waitFor',
      text: '"performance": { "cpuPerHour": 0.05',
      label: 'dated Beam price-list copy',
      readingPauseMs: 500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the price list',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'mvm --backend beam sizes',
    },
    {
      kind: 'waitFor',
      text: 'the one a create would take',
      label: 'marked Beam size row',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the listing',
      readingPauseMs: 2_000,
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
