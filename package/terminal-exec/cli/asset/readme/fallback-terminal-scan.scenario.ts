/**
 Records `terminal-exec` falling back to the installed terminal emulator
 desktop entry when neither configuration file names one.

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
 Text of the labelled stand-in terminal emulator. It prints the arguments
 `terminal-exec` passes to it, one per line.
 */
const EMBER_TERMINAL_TEXT = [
  '#!/bin/bash',
  '# Stand-in terminal emulator: prints the arguments it receives.',
  String.raw`printf 'stand-in terminal (ember) argv:\n'`,
  String.raw`printf '  %s\n' "$@"`,
  '',
].join('\n',);

/**
 Desktop entry for an invented application that is not a terminal emulator.

 @returns desktop entry text for the sample file
 */
function notesDesktopEntry(): string {
  return [
    '[Desktop Entry]',
    'Type=Application',
    'Name=Notes (stand-in)',
    'Exec=/home/recorder/stand-ins/ember-terminal',
    'Categories=Office;',
    '',
  ].join('\n',);
}

/**
 Desktop entry for the invented stand-in terminal found by the fallback scan.

 @returns desktop entry text for the sample file
 */
function emberDesktopEntry(): string {
  return [
    '[Desktop Entry]',
    'Type=Application',
    'Name=Ember Terminal (stand-in)',
    'Exec=/home/recorder/stand-ins/ember-terminal',
    'Categories=System;TerminalEmulator;',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'fallback-terminal-scan',
  title: 'terminal-exec falls back to an installed terminal emulator entry',
  columns: 100,
  rows: 26,
  sampleFiles: [
    {
      path: '.bashrc',
      content: 'chmod u+x "$HOME/stand-ins/ember-terminal"\n',
    },
    {
      path: 'stand-ins/ember-terminal',
      content: EMBER_TERMINAL_TEXT,
    },
    {
      path: '.local/share/applications/org.example.notes.desktop',
      content: notesDesktopEntry(),
    },
    {
      path: '.local/share/applications/org.example.ember.desktop',
      content: emberDesktopEntry(),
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
      text: 'head --lines=6 .local/share/applications/*.desktop',
    },
    {
      kind: 'waitFor',
      text: 'Categories=System;TerminalEmulator;',
      label: 'desktop entries scanned when no config names a terminal',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the desktop entries',
    },
    {
      kind: 'type',
      text: 'terminal-exec -- echo "from fallback"',
    },
    {
      kind: 'waitFor',
      text: 'stand-in terminal (ember) argv:',
      label: 'arguments printed by the stand-in terminal',
    },
    {
      kind: 'waitFor',
      text: '  from fallback',
      label: 'command passed to the stand-in terminal',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the terminal closed',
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
