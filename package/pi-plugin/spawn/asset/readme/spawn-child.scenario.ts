/**
 Records `spawn-pi` answering a question about an invented notes file, with the
 labelled child session stand-in and the parent result message.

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
 Invented parent Pi session mapping the extension writes before spawn-pi runs.
 */
const SESSION_MAPPING = JSON.stringify({
  sessionId: 'parent-session-01',
  sessionFile: '/home/recorder/.pi/agent/sessions/parent.jsonl',
  cwd: '/home/recorder/Projects/demo',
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
 invented parent Pi session, writes the sample notes file and enters the
 invented project folder.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    '# Sample shell start-up for the recording: expose the stand-ins and package entry, and record an invented parent Pi session.',
    'mkdir --parents "$HOME/bin" "$HOME/stand-ins" "$HOME/.pi/agent/sessions" "$HOME/.pi/agent/spawn-results/.by-pid" "$HOME/stand-ins/node_modules/@monochromatic-dev/pi-plugin-spawn/dist/final/node" "$HOME/Projects/demo"',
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
    String.raw`printf 'fruit: pears\n' > "$HOME/Projects/demo/notes.txt"`,
    ': > "$HOME/stand-in.log"',
    'cd "$HOME/Projects/demo"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'spawn-child',
  title: 'spawn-pi starts a child Pi session with a prompt',
  columns: 100,
  rows: 20,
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
      text: 'cat notes.txt',
    },
    {
      kind: 'waitFor',
      text: 'fruit: pears',
      label: 'invented notes file shown first',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the notes file',
    },
    {
      kind: 'type',
      text: 'spawn-pi "Which fruit does notes.txt list?"',
    },
    {
      kind: 'waitFor',
      text: '{"spawnId":"',
      label: 'spawn identifier printed by spawn-pi',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after spawn-pi returned',
    },
    {
      kind: 'type',
      text: 'until grep -q session ~/stand-in.log; do sleep 0.1; done',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the child session completed',
    },
    {
      kind: 'type',
      text: 'cat ~/stand-in.log',
    },
    {
      kind: 'waitFor',
      text: 'pi (stand-in): completed invented session child-session-01',
      label: 'child invocation reported by the stand-in terminal and pi',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the stand-in log',
    },
    {
      kind: 'type',
      text: 'parent-pi',
    },
    {
      kind: 'waitFor',
      text: 'parent pi (stand-in): notes.txt lists pears.',
      label: 'last assistant message forwarded to the parent Pi session',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the forwarded result',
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
