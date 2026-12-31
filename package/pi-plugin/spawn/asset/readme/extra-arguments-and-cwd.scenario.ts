/**
 Records `spawn-pi` passing extra Pi arguments and a working directory to the
 child Pi stand-in.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type {
  Scenario,
} from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Invented project folder the shell and parent Pi session start in.
 */
const PROJECT_DIRECTORY = '/home/recorder/Projects/demo';

/**
 Invented parent Pi session mapping the extension writes before spawn-pi runs.
 */
const SESSION_MAPPING = JSON.stringify({
  sessionId: 'parent-session-01',
  sessionFile: '/home/recorder/.pi/agent/sessions/parent.jsonl',
  cwd: PROJECT_DIRECTORY,
  extensionPath: '/home/recorder/.pi/agent/extensions/spawn-pi.mjs',
},);

/**
 Package manifest that lets the stand-in import the built package entry.
 */
const STAND_IN_PACKAGE = JSON.stringify({
  type: 'module',
  exports: { './ts': './dist/final/node/index.mjs', },
},);

/**
 Invented parent Pi session file content.
 */
const PARENT_SESSION_FILE = JSON.stringify({
  type: 'session',
  version: 1,
  id: 'parent-session-01',
},);

/**
 Shell start-up that exposes the stand-ins and package entry, records the
 invented parent Pi session and enters the invented project folder.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    '# Sample shell start-up for the recording: expose the stand-ins and package entry, and record an invented parent Pi session.',
    'mkdir --parents "$HOME/bin" "$HOME/stand-ins" "$HOME/.pi/agent/sessions" "$HOME/.pi/agent/spawn-results/.by-pid" "$HOME/stand-ins/node_modules/@monochromatic-dev/pi-plugin-spawn/dist/final/node" "$HOME/Projects/demo" "$HOME/Projects/notes"',
    'chmod u+x "$HOME/stand-ins/standin-pi-and-terminal.ts"',
    'ln --symbolic --force -- "$HOME/stand-ins/standin-pi-and-terminal.ts" "$HOME/bin/terminal-exec"',
    'ln --symbolic --force -- "$HOME/stand-ins/standin-pi-and-terminal.ts" "$HOME/bin/pi"',
    'ln --symbolic --force -- "$HOME/stand-ins/standin-pi-and-terminal.ts" "$HOME/bin/parent-pi"',
    'ln --symbolic --force -- /recording/input/bin/index.mjs "$HOME/stand-ins/node_modules/@monochromatic-dev/pi-plugin-spawn/dist/final/node/index.mjs"',
    `printf '%s\\n' '${STAND_IN_PACKAGE}' > "$HOME/stand-ins/node_modules/@monochromatic-dev/pi-plugin-spawn/package.json"`,
    'export PATH="$HOME/bin:$PATH"',
    `printf '%s\\n' '${SESSION_MAPPING}' > "$HOME/.pi/agent/spawn-results/.by-pid/$$"`,
    `printf '%s\\n' '${PARENT_SESSION_FILE}' > "$HOME/.pi/agent/sessions/parent.jsonl"`,
    String.raw`printf '%s\n' '{"type":"session","version":1,"id":"child-session-01"}' > "$HOME/.pi/agent/sessions/child.jsonl"`,
    String.raw`printf 'fruit: pears\n' > "$HOME/Projects/notes/notes.txt"`,
    ': > "$HOME/stand-in.log"',
    'cd "$HOME/Projects/demo"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'extra-arguments-and-cwd',
  title: 'spawn-pi passes extra Pi arguments and a working directory',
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
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'spawn-pi --cwd ~/Projects/notes \\',
      inShell: {
        pwsh: "spawn-pi --cwd ~/Projects/notes `",
      },
    },
    {
      kind: 'waitFor',
      text: '> ',
      inShell: {
        fish: '\n',
      },
      label: 'shell continuation prompt',
    },
    {
      kind: 'type',
      text: '--extra-arguments "--model openai/gpt-5.1 --thinking high" \\',
      inShell: {
        pwsh: "--extra-arguments \"--model openai/gpt-5.1 --thinking high\" `",
      },
    },
    {
      kind: 'waitFor',
      text: '> ',
      inShell: {
        fish: '\n',
      },
      label: 'shell continuation prompt before the prompt text',
    },
    {
      kind: 'type',
      text: '"review this module"',
    },
    {
      kind: 'waitFor',
      text: '{"spawnId":"',
      label: 'spawn identifier printed by spawn-pi',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after spawn-pi returned',
    },
    {
      kind: 'type',
      // sh runs the wait, because fish and PowerShell write such a loop in other words.
      text: "sh -c 'until grep -q session ~/stand-in.log; do sleep 0.1; done'",
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the child session completed',
    },
    {
      kind: 'type',
      text: 'bat ~/stand-in.log',
    },
    {
      kind: 'waitFor',
      text: 'pi (stand-in): environment',
      label: 'invocation reported by the stand-in terminal and pi',
    },
    {
      kind: 'waitForPrompt',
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
