/**
 Records `spawn-pi` warning and launching a child Pi without result forwarding
 when no parent Pi session mapping exists.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type {
  Scenario,
} from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell in the invented project folder.
 */
const PROMPT = 'recorder@recording:~/Projects/demo$ ';

/**
 Shell start-up that puts the labelled stand-ins first on `PATH` and enters an
 invented project folder, without any parent Pi session mapping.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    '# Sample shell start-up for the recording: expose the stand-ins and enter an invented project folder.',
    'mkdir --parents "$HOME/bin" "$HOME/stand-ins" "$HOME/Projects/demo"',
    'chmod u+x "$HOME/stand-ins/standin-pi-and-terminal.ts"',
    'ln --symbolic --force -- "$HOME/stand-ins/standin-pi-and-terminal.ts" "$HOME/bin/terminal-exec"',
    'ln --symbolic --force -- "$HOME/stand-ins/standin-pi-and-terminal.ts" "$HOME/bin/pi"',
    'ln --symbolic --force -- "$HOME/stand-ins/standin-pi-and-terminal.ts" "$HOME/bin/parent-pi"',
    'export PATH="$HOME/bin:$PATH"',
    ': > "$HOME/stand-in.log"',
    'cd "$HOME/Projects/demo"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'without-parent-session',
  title: 'spawn-pi warns and launches without result forwarding when no parent session is mapped',
  columns: 100,
  rows: 13,
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
    {
      path: 'stand-ins/standin-pi-and-terminal.ts',
      from: 'files/standin-pi-and-terminal.ts',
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
      text: 'spawn-pi "summarize the notes"',
    },
    {
      kind: 'waitFor',
      text: '{"resultForwarding":false}',
      label: 'unlinked result written by spawn-pi',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the unlinked spawn',
    },
    {
      kind: 'type',
      text: 'until grep -q environment ~/stand-in.log; do sleep 0.1; done',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the child session started',
    },
    {
      kind: 'type',
      text: 'cat ~/stand-in.log',
    },
    {
      kind: 'waitFor',
      text: 'pi (stand-in): environment',
      label: 'invocation reported by the stand-in terminal and pi',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the stand-in log',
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
