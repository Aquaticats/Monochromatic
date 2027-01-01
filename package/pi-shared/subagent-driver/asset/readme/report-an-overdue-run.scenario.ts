/**
 Records `watch-overdue-pi-runs --once` reporting a run and a call past the
 limits that an invented runs folder's finished runs set.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type {
  Scenario,
} from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Startup of the invented home's `.bashrc`: exposes the labelled stand-ins and
 the command on `PATH`, and makes the running feed quiet for four minutes.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    'mkdir --parents "$HOME/bin"',
    'chmod u+x "$HOME/stand-ins/subagent-driver-standins.ts"',
    'for name in systemctl ps; do',
    '  ln --symbolic --force -- "$HOME/stand-ins/subagent-driver-standins.ts" "$HOME/bin/$name"',
    'done',
    'chmod u+x "$HOME/node_modules/@monochromatic-dev/pi-shared-subagent-driver/dist/final/node/watch-overdue-pi-runs.mjs"',
    'ln --symbolic --force -- "$HOME/node_modules/@monochromatic-dev/pi-shared-subagent-driver/dist/final/node/watch-overdue-pi-runs.mjs" "$HOME/bin/watch-overdue-pi-runs"',
    'export PATH="$HOME/bin:$PATH"',
    'touch --date="7 minutes ago" "$HOME/pi-runs/copy-route-4/feed.jsonl"',
    '',
  ].join('\n',);
}

/**
 The open call in the running run's feed, started 41 minutes into the run.
 */
const RUNNING_FEED = [
  '{"t":2460000,"kind":"tool_start","tool":"bash","args":"node tools/lint.mjs"}',
  '',
].join('\n',);

/**
 A finished call pair whose duration is five minutes.
 */
const FINISHED_FEED_ONE = [
  '{"t":0,"kind":"tool_start","tool":"bash","args":"pants --no-pantsd export-codegen //package/example/core:build"}',
  '{"t":300000,"kind":"tool_end","tool":"bash"}',
  '',
].join('\n',);

/**
 A finished call pair whose duration is one minute.
 */
const FINISHED_FEED_TWO = [
  '{"t":0,"kind":"tool_start","tool":"read","args":"README.md"}',
  '{"t":60000,"kind":"tool_end","tool":"read"}',
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'report-an-overdue-run',
  title: 'watch-overdue-pi-runs reports a run and a call past their limits',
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
    {
      path: 'pi-runs/copy-route-2/summary.json',
      content: '{"endReason":"idle","totalMilliseconds":1800000}\n',
    },
    {
      path: 'pi-runs/copy-route-2/feed.jsonl',
      content: FINISHED_FEED_ONE,
    },
    {
      path: 'pi-runs/copy-route-3/summary.json',
      content: '{"endReason":"idle","totalMilliseconds":2400000}\n',
    },
    {
      path: 'pi-runs/copy-route-3/feed.jsonl',
      content: FINISHED_FEED_TWO,
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat pi-runs/copy-route-4/feed.jsonl',
    },
    {
      kind: 'waitFor',
      text: '"tool":"bash"',
      label: 'running run feed',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the running run feed',
      readingPauseMs: 400,
    },
    {
      kind: 'type',
      text: 'head --lines=1 pi-runs/copy-route-{2,3}/summary.json',
      inShell: {
        pwsh: 'head --lines=1 pi-runs/copy-route-2/summary.json pi-runs/copy-route-3/summary.json',
      },
    },
    {
      kind: 'waitFor',
      text: '"totalMilliseconds":2400000',
      label: 'finished run summaries',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the summaries',
      readingPauseMs: 400,
    },
    {
      kind: 'type',
      text: 'bat pi-runs/copy-route-{2,3}/feed.jsonl',
      inShell: {
        pwsh: 'bat pi-runs/copy-route-2/feed.jsonl pi-runs/copy-route-3/feed.jsonl',
      },
    },
    {
      kind: 'waitFor',
      text: '"tool":"read"',
      label: 'finished run feeds',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the finished run feeds',
      readingPauseMs: 400,
    },
    {
      kind: 'type',
      text: 'watch-overdue-pi-runs --runs-folder=pi-runs --deadline-seconds=60 --once',
    },
    {
      kind: 'waitFor',
      text: 'STUCK? pi-copy-route.service',
      label: 'stuck call line',
    },
    {
      kind: 'waitFor',
      text: 'OVERDUE pi-copy-route.service',
      label: 'overdue run line',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the watch',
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
