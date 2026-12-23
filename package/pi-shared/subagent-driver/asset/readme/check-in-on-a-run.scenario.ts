/**
 Records `check-in-on-pi-runs` describing one running run from its feed and
 the invented process table.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type {
  Scenario,
} from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Startup of the invented home's `.bashrc`: exposes the labelled stand-ins and
 the command on `PATH`, and makes the running feed quiet for six minutes.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    'mkdir --parents "$HOME/bin"',
    'chmod u+x "$HOME/stand-ins/subagent-driver-standins.ts"',
    'for name in systemctl ps; do',
    '  ln --symbolic --force -- "$HOME/stand-ins/subagent-driver-standins.ts" "$HOME/bin/$name"',
    'done',
    'chmod u+x "$HOME/node_modules/@monochromatic-dev/pi-shared-subagent-driver/dist/final/node/check-in-on-pi-runs.mjs"',
    'ln --symbolic --force -- "$HOME/node_modules/@monochromatic-dev/pi-shared-subagent-driver/dist/final/node/check-in-on-pi-runs.mjs" "$HOME/bin/check-in-on-pi-runs"',
    'export PATH="$HOME/bin:$PATH"',
    'touch --date="7 minutes ago" "$HOME/pi-runs/copy-route-4/feed.jsonl"',
    '',
  ].join('\n',);
}

/**
 Feed of the running run: one finished read and the bash call open since
 41 minutes into the run.
 */
const RUNNING_FEED = [
  '{"t":0,"kind":"tool_start","tool":"read","args":"README.md"}',
  '{"t":2000,"kind":"tool_end","tool":"read"}',
  '{"t":2460000,"kind":"tool_start","tool":"bash","args":"node tools/lint.mjs"}',
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'check-in-on-a-run',
  title: 'check-in-on-pi-runs describes a running run and the processes under it',
  columns: 100,
  rows: 24,
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
    {
      path: 'stand-ins/subagent-driver-standins.ts',
      from: 'files/subagent-driver-standins.ts',
    },
    {
      path: 'stand-ins/ps-table.txt',
      from: 'files/ps-table.txt',
    },
    {
      path: 'stand-ins/systemctl-properties.txt',
      from: 'files/systemctl-properties.txt',
    },
    {
      path: 'pi-runs/copy-route-4/feed.jsonl',
      content: RUNNING_FEED,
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
      text: 'cat pi-runs/copy-route-4/feed.jsonl',
    },
    {
      kind: 'waitFor',
      text: '"tool":"bash"',
      label: 'running run feed',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the feed',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'check-in-on-pi-runs --runs-folder=pi-runs --unit=pi-copy-route.service',
    },
    {
      kind: 'waitFor',
      text: '=== pi-copy-route.service',
      label: 'run report header',
    },
    {
      kind: 'waitFor',
      text: 'processes under the agent:',
      label: 'process list under the agent',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the check-in',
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
