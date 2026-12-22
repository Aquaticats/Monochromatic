/**
 Records `file-enforcer check` reporting a missing generated file, `file-enforcer write` creating it, and a second check passing.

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
 Configuration of the invented project: one `concat` rule generating `CLAUDE.md`.
 */
const CONFIGURATION = [
  '{',
  '  "rules": [',
  '    {',
  '      "kind": "concat",',
  '      "id": "claude-md",',
  '      "output": "CLAUDE.md",',
  '      "parts": [',
  '        { "file": ".config/claude-preamble.md" },',
  '        "\\n",',
  '        { "file": "AGENTS.md" }',
  '      ]',
  '    }',
  '  ]',
  '}',
  '',
].join('\n',);

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'check-write-and-check',
  title: 'file-enforcer reports drift, writes the generated file and checks clean',
  columns: 110,
  rows: 19,
  sampleFiles: [
    {
      path: 'file-enforcer.config.jsonc',
      content: CONFIGURATION,
    },
    {
      path: '.config/claude-preamble.md',
      content: 'Read AGENTS.md first.\n',
    },
    {
      path: 'AGENTS.md',
      content: 'The project guide lives here.\n',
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
      text: 'file-enforcer check; echo "exit $?"',
    },
    {
      kind: 'waitFor',
      text: '"code":"check-drift"',
      label: 'drift result',
    },
    {
      kind: 'waitFor',
      text: 'exit 1',
      label: 'exit status of a drifting check',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the drifting check',
    },
    {
      kind: 'type',
      text: 'file-enforcer write',
    },
    {
      kind: 'waitFor',
      text: '"code":"write-done"',
      label: 'write result',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after write',
    },
    {
      kind: 'type',
      text: 'file-enforcer check; echo "exit $?"',
    },
    {
      kind: 'waitFor',
      text: '"code":"check-clean"',
      label: 'clean check result',
    },
    {
      kind: 'waitFor',
      text: 'exit 0',
      label: 'exit status of a clean check',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the clean check',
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
