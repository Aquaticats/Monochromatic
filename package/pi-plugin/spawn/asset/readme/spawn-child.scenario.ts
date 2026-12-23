/**
 Records `spawn-pi` starting a child Pi session with a prompt, linked to an
 invented parent Pi session.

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
 Shell start-up that puts the labelled stand-ins first on `PATH`, records the
 invented parent Pi session and enters the invented project folder.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    '# Sample shell start-up for the recording: expose the stand-ins and record an invented parent Pi session.',
    'mkdir --parents "$HOME/bin" "$HOME/stand-ins" "$HOME/.pi/agent/spawn-results/.by-pid" "$HOME/Projects/demo"',
    'chmod u+x "$HOME/stand-ins/standin-pi-and-terminal.ts"',
    'ln --symbolic --force -- "$HOME/stand-ins/standin-pi-and-terminal.ts" "$HOME/bin/terminal-exec"',
    'ln --symbolic --force -- "$HOME/stand-ins/standin-pi-and-terminal.ts" "$HOME/bin/pi"',
    'ln --symbolic --force -- "$HOME/stand-ins/standin-pi-and-terminal.ts" "$HOME/bin/parent-pi"',
    'export PATH="$HOME/bin:$PATH"',
    `printf '%s\\n' '${SESSION_MAPPING}' > "$HOME/.pi/agent/spawn-results/.by-pid/$$"`,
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
      text: 'cat ~/.pi/agent/spawn-results/.by-pid/*',
    },
    {
      kind: 'waitFor',
      text: '"sessionId":"parent-session-01"',
      label: 'invented parent Pi session mapping',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the parent session mapping',
    },
    {
      kind: 'type',
      text: 'spawn-pi "fix the failing test"',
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
      text: 'parent pi (stand-in): Spawned Pi session completed',
      label: 'forwarded result shown in the parent Pi session',
    },
    {
      kind: 'waitFor',
      text: 'parent pi (stand-in): The parser now accepts an empty line and the test passes.',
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
