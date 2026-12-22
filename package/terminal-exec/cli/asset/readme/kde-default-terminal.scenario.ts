/**
 Records `terminal-exec` opening the terminal emulator KDE names in
 `kdeglobals` and passing it the options and command given on the command line.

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
 Desktop entry for the invented stand-in terminal that KDE selects.

 @returns desktop entry text for the sample file
 */
function emberDesktopEntry(): string {
  return [
    '[Desktop Entry]',
    'Type=Application',
    'Name=Ember Terminal (stand-in)',
    'Exec=/home/recorder/stand-ins/ember-terminal --gtk-single-instance=false',
    'Categories=System;TerminalEmulator;',
    'X-TerminalArgExec=-e',
    'X-TerminalArgTitle=--title=',
    'X-TerminalArgDir=--dir=',
    'X-TerminalArgHold=--hold',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'kde-default-terminal',
  title: 'terminal-exec opens the terminal KDE selects and passes its options',
  columns: 100,
  rows: 29,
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
      path: '.config/kdeglobals',
      content: [
        '[General]',
        'TerminalService=org.example.ember.desktop',
        '',
      ].join('\n',),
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
      text: 'cat .config/kdeglobals',
    },
    {
      kind: 'waitFor',
      text: 'TerminalService=org.example.ember.desktop',
      label: 'KDE default terminal entry',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after kdeglobals',
    },
    {
      kind: 'type',
      text: 'cat .local/share/applications/org.example.ember.desktop',
    },
    {
      kind: 'waitFor',
      text: 'X-TerminalArgHold=--hold',
      label: 'desktop entry of the KDE terminal',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the desktop entry',
    },
    {
      kind: 'type',
      text: 'terminal-exec --title="Build log" --dir=/home/recorder --hold -- echo "build done"',
    },
    {
      kind: 'waitFor',
      text: 'stand-in terminal (ember) argv:',
      label: 'arguments printed by the stand-in terminal',
    },
    {
      kind: 'waitFor',
      text: '  build done',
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
