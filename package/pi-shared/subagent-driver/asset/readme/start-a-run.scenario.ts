/**
 Records `start-pi-run-in-a-worktree` starting a run with a stand-in Pi and
 clearing its scratch folder once it ends.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type {
  Scenario,
} from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell inside the invented project folder.
 */
const PROMPT = 'recorder@recording:~/Projects/agent-demo$ ';

/**
 Startup of the invented home's `.bashrc`: commits one invented project file,
 exposes the labelled stand-ins and the command on `PATH`, and enters the
 project folder.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    'cd "$HOME/Projects/agent-demo"',
    'mkdir --parents "$HOME/temp/agent/pi-runs"',
    'git init --quiet --initial-branch=main .',
    'git -c user.name=Recorder -c user.email=recorder@invented.example add README.md',
    'git -c user.name=Recorder -c user.email=recorder@invented.example commit --quiet --message="initial commit" -- README.md',
    'mkdir --parents "$HOME/bin"',
    'chmod u+x "$HOME/stand-ins/subagent-driver-standins.ts"',
    'for name in git pi systemctl systemd-run; do',
    '  ln --symbolic --force -- "$HOME/stand-ins/subagent-driver-standins.ts" "$HOME/bin/$name"',
    'done',
    'chmod u+x "$HOME/node_modules/@monochromatic-dev/pi-shared-subagent-driver/dist/final/node/start-pi-run-in-a-worktree.mjs"',
    'ln --symbolic --force -- "$HOME/node_modules/@monochromatic-dev/pi-shared-subagent-driver/dist/final/node/start-pi-run-in-a-worktree.mjs" "$HOME/bin/start-pi-run-in-a-worktree"',
    'export PATH="$HOME/bin:$PATH"',
    '',
  ].join('\n',);
}

/**
 The start command typed in the recording.
 */
const START_COMMAND = [
  'start-pi-run-in-a-worktree',
  '--name=hello-agent',
  '--branch=none',
  '--prompt=prompt.md',
  '--cpu-percent=100',
  '--memory=1G',
  '--tasks=100',
  '--wall=60',
  '--turn-cap=3',
  '--provider=example',
  '--model=demo',
].join(' ',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'start-a-run',
  title: 'start-pi-run-in-a-worktree starts a run and waits for it to end',
  columns: 100,
  rows: 26,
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
      path: 'stand-ins/systemctl-properties.txt',
      from: 'files/systemctl-properties.txt',
    },
    {
      path: 'Projects/agent-demo/README.md',
      content: 'An invented project for the recording.\n',
    },
    {
      path: 'Projects/agent-demo/prompt.md',
      content: 'Reply with exactly: the stand-in Pi took the prompt\n',
    },
    {
      path: 'Projects/agent-demo/.chromapm/environment.list',
      content: '',
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
      timeoutMs: 60_000,
    },
    {
      kind: 'type',
      text: 'head --lines=5 prompt.md README.md',
    },
    {
      kind: 'waitFor',
      text: 'An invented project for the recording.',
      label: 'shown project files',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the project files',
    },
    {
      kind: 'type',
      text: START_COMMAND,
    },
    {
      kind: 'waitFor',
      text: 'answers as the policy wrapper',
      label: 'git wrapper preflight answer',
      timeoutMs: 60_000,
    },
    {
      kind: 'waitFor',
      text: 'was empty, so it was removed',
      label: 'cleared scratch folder line',
      timeoutMs: 60_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the run ended',
      readingPauseMs: 1_000,
    },
    {
      kind: 'type',
      text: 'rg --color=never \'"endReason"|"turns"|"lastAssistantText"\' ~/temp/agent/pi-runs/hello-agent-1/summary.json',
    },
    {
      kind: 'waitFor',
      text: '"lastAssistantText": "the stand-in Pi took the prompt"',
      label: 'summary fields of the run',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the summary fields',
      readingPauseMs: 1_000,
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
