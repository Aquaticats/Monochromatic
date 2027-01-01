/**
 Records `spawn-claude` refusing a spawn from a session at the spawn depth
 limit, without opening a terminal window or writing a spawn record.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Invented parent session mapping the CLI reads to learn which session called it.
 */
const PARENT_MAPPING =
  '{"sessionId":"parent-session-1","transcriptPath":"/home/recorder/.claude/projects/notes/parent-session-1.jsonl"}';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'refuse-past-the-depth-limit',
  title: 'spawn-claude refuses a session at the spawn depth limit',
  columns: 100,
  rows: 17,
  sampleFiles: [
    {
      path: '.claude/spawn-results/.by-pid/4242',
      content: PARENT_MAPPING,
    },
    {
      path: '.claude/projects/notes/parent-session-1.jsonl',
      content: '{"sessionId":"parent-session-1"}\n',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat ~/.claude/spawn-results/.by-pid/4242; echo',
      inShell: {
        pwsh: 'bat ~/.claude/spawn-results/.by-pid/4242; echo ""',
      },
    },
    {
      kind: 'waitFor',
      text: '"sessionId":"parent-session-1"',
      label: 'shown invented parent session mapping',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the mapping',
    },
    {
      kind: 'type',
      text: 'CLAUDE_SPAWN_DEPTH=3 spawn-claude "Refuse this spawn"',
      inShell: {
        pwsh: '$env:CLAUDE_SPAWN_DEPTH = 3; spawn-claude "Refuse this spawn"',
      },
    },
    {
      kind: 'waitFor',
      text: 'refusing to spawn: this session is 3 spawn generations deep and the limit is 3.',
      label: 'recursion guard refusal',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the refusal',
    },
    {
      kind: 'type',
      text: 'echo "exit status: $?"',
      inShell: {
        fish: 'echo "exit status: $status"',
        pwsh: 'echo "exit status: $LASTEXITCODE"',
      },
    },
    {
      kind: 'waitFor',
      text: 'exit status: 1',
      label: 'exit status of the refusal',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the exit status',
    },
    {
      kind: 'type',
      text: 'ls --almost-all ~/.claude/spawn-results',
    },
    {
      kind: 'waitFor',
      text: '.by-pid',
      label: 'no spawn record directory was created',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the listing',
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
