/**
 Records `spawn-claude` starting a child session in another folder and with
 extra arguments.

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
 Shell start-up that puts the stand-in launcher and session first on `PATH`
 and creates the pipe the stand-in terminal writes its window output to.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    '# Invented shell start-up for the recording: puts the stand-in terminal and claude first on PATH and creates the window output pipe.',
    'mkdir --parents "$HOME/bin"',
    'chmod u+x "$HOME/stand-in/terminal-exec.ts" "$HOME/stand-in/claude.ts"',
    'ln --symbolic --force -- "$HOME/stand-in/terminal-exec.ts" "$HOME/bin/terminal-exec"',
    'ln --symbolic --force -- "$HOME/stand-in/claude.ts" "$HOME/bin/claude"',
    'mkfifo "$HOME/stand-in/window.log"',
    'export PATH="$HOME/bin:$PATH"',
    '',
  ].join('\n',);
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'spawn-in-another-folder',
  title: 'spawn-claude starts a child session in another folder with extra arguments',
  columns: 100,
  rows: 26,
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
    {
      path: 'stand-in/terminal-exec.ts',
      from: 'files/standin-terminal-exec.ts',
    },
    {
      path: 'stand-in/claude.ts',
      from: 'files/standin-claude.ts',
    },
    {
      path: '.claude/spawn-results/.by-pid/4242',
      content: PARENT_MAPPING,
    },
    {
      path: '.claude/projects/notes/parent-session-1.jsonl',
      content: '{"sessionId":"parent-session-1"}\n',
    },
    {
      path: 'Projects/notes/NOTES.md',
      content: [
        'Retry the page fetch once.',
        'Cache the project lookup.',
        'Keep the timeout at two seconds.',
        '',
      ].join('\n',),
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
      text: 'bat ~/Projects/notes/NOTES.md',
    },
    {
      kind: 'waitFor',
      text: 'Keep the timeout at two seconds.',
      label: 'shown invented notes file',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the notes file',
    },
    {
      kind: 'type',
      text: 'spawn-claude --cwd ~/Projects/notes --extra-arguments "--model sonnet" "summarise NOTES.md"',
    },
    {
      kind: 'waitFor',
      text: '{"spawnId":"',
      label: 'printed spawn identifier',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the spawn',
    },
    {
      kind: 'type',
      text: 'bat ~/stand-in/window.log',
    },
    {
      kind: 'waitFor',
      text: 'claude (stand-in): answered: Retry the fetch, cache the lookup, keep two seconds.',
      label: 'what the stand-in terminal window shows',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the terminal window closed',
    },
    {
      kind: 'type',
      text: 'bat ~/.claude/spawn-results/spawns/*.json; echo',
      inShell: {
        pwsh: 'bat ~/.claude/spawn-results/spawns/*.json; echo ""',
      },
    },
    {
      kind: 'waitFor',
      text: '"status":"stopped"',
      label: 'spawn record with the stopped result',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the spawn record',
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
