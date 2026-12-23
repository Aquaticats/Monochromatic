/**
 Records `mvm` creating a Beam machine, listing it, running a command in it,
 and destroying it, against labelled stand-in `beam` and `systemd-run` commands.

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
 Shell start-up that puts the stand-in `beam` and `systemd-run` first on `PATH`
 and writes the dated Beam price-list copy before the first prompt.

 @returns `.bashrc` text for the invented home folder
 */
function sampleBashrc(): string {
  return [
    'export PATH="$HOME/bin:$PATH"',
    'mkdir --parents "$HOME/bin"',
    'chmod u+x "$HOME/stand-in/beam.ts" "$HOME/stand-in/systemd-run.ts"',
    'ln --symbolic --force -- "$HOME/stand-in/beam.ts" "$HOME/bin/beam"',
    'ln --symbolic --force -- "$HOME/stand-in/systemd-run.ts" "$HOME/bin/systemd-run"',
    'node "$HOME/setup/write-beam-price-list.ts"',
    '',
  ].join('\n',);
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'create-exec-destroy',
  title: 'mvm creates a Beam machine, runs a command in it, and destroys it',
  columns: 100,
  rows: 15,
  sampleFiles: [
    {
      path: '.bashrc',
      content: sampleBashrc(),
    },
    {
      path: 'stand-in/beam.ts',
      from: 'files/standin-beam.ts',
    },
    {
      path: 'stand-in/systemd-run.ts',
      from: 'files/standin-systemd-run.ts',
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
      text: 'mvm --backend beam create dev-01',
    },
    {
      kind: 'waitFor',
      text: 'VM dev-01 is ready on Beam\'s spot tier.',
      label: 'ready line',
      readingPauseMs: 1_200,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the create',
    },
    {
      kind: 'type',
      text: 'mvm --backend beam list',
    },
    {
      kind: 'waitFor',
      text: 'running  (4 vCPUs, 8 GiB)',
      label: 'created machine in the listing',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the listing',
    },
    {
      kind: 'type',
      text: 'mvm --backend beam exec dev-01 -- \'echo hello from dev-01\'',
    },
    {
      kind: 'waitFor',
      text: 'hello from dev-01\r\n',
      label: 'guest command output',
      readingPauseMs: 1_200,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the guest command',
    },
    {
      kind: 'type',
      text: 'mvm --backend beam destroy dev-01',
    },
    {
      kind: 'waitFor',
      text: 'VM dev-01 destroyed: Beam\'s listing no longer names mvm-dev-01',
      label: 'destroy confirmation',
      readingPauseMs: 1_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the destroy',
    },
    {
      kind: 'type',
      text: 'mvm --backend beam list',
    },
    {
      kind: 'waitFor',
      text: 'no VMs found',
      label: 'empty listing after the destroy',
      readingPauseMs: 1_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the empty listing',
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
