/**
 Records `terminal-exec` preferring the entry named in `xdg-terminals.list`
 over the terminal KDE names in `kdeglobals`.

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

 @param name - short name of the stand-in printed in its header

 @returns script text for the sample file
 */
function standInTerminalText({ name, }: { readonly name: string; },): string {
  return [
    '#!/bin/bash',
    '# Stand-in terminal emulator: prints the arguments it receives.',
    String.raw`printf 'stand-in terminal (${name}) argv:\n'`,
    String.raw`printf '  %s\n' "$@"`,
    '',
  ].join('\n',);
}

/**
 Desktop entry for one invented stand-in terminal.

 @param name - short name of the stand-in

 @param displayName - name a desktop menu shows

 @param instanceFlag - single-instance switch kept from the terminal's Exec line

 @returns desktop entry text for the sample file
 */
function desktopEntry({
  name,
  displayName,
  instanceFlag,
}: {
  readonly name: string;
  readonly displayName: string;
  readonly instanceFlag: string;
},): string {
  return [
    '[Desktop Entry]',
    'Type=Application',
    `Name=${displayName} Terminal (stand-in)`,
    `Exec=/home/recorder/stand-ins/${name}-terminal ${instanceFlag}`,
    'Categories=System;TerminalEmulator;',
    'X-TerminalArgExec=-e',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'explicit-terminal-list',
  title: 'terminal-exec prefers xdg-terminals.list over the KDE default terminal',
  columns: 100,
  rows: 26,
  sampleFiles: [
    {
      path: '.bashrc',
      content: 'chmod u+x "$HOME/stand-ins/northstar-terminal" "$HOME/stand-ins/ember-terminal"\n',
    },
    {
      path: 'stand-ins/northstar-terminal',
      content: standInTerminalText({ name: 'northstar', },),
    },
    {
      path: 'stand-ins/ember-terminal',
      content: standInTerminalText({ name: 'ember', },),
    },
    {
      path: '.config/xdg-terminals.list',
      content: 'org.example.northstar.desktop\n',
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
      path: '.local/share/applications/org.example.northstar.desktop',
      content: desktopEntry({
        name: 'northstar',
        displayName: 'Northstar',
        instanceFlag: '--gtk-single-instance=true',
      },),
    },
    {
      path: '.local/share/applications/org.example.ember.desktop',
      content: desktopEntry({
        name: 'ember',
        displayName: 'Ember',
        instanceFlag: '--gtk-single-instance=false',
      },),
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
      text: 'head --lines=5 .config/xdg-terminals.list .config/kdeglobals',
    },
    {
      kind: 'waitFor',
      text: 'TerminalService=org.example.ember.desktop',
      label: 'KDE default terminal ignored in favour of the explicit list',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the config files',
    },
    {
      kind: 'type',
      text: 'head --lines=5 .local/share/applications/org.example.northstar.desktop',
    },
    {
      kind: 'waitFor',
      text: 'Exec=/home/recorder/stand-ins/northstar-terminal --gtk-single-instance=true',
      label: 'desktop entry the explicit list names',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the desktop entry',
    },
    {
      kind: 'type',
      text: 'xdg-terminal-exec bash -l',
    },
    {
      kind: 'waitFor',
      text: 'stand-in terminal (northstar) argv:',
      label: 'arguments printed by the stand-in terminal',
    },
    {
      kind: 'waitFor',
      text: '  -l',
      label: 'shell argument passed to the stand-in terminal',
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
