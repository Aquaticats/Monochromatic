/**
 Records `file-enforcer check` reporting a missing generated file, `file-enforcer write` creating it, and a second check passing.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Configuration of the invented project: one `concat` rule generating `CLAUDE.md` from `AGENTS.md`.
 */
const CONFIGURATION = [
  '{',
  '  "rules": [{"kind": "concat", "id": "md", "output": "CLAUDE.md",',
  String.raw`    "parts": ["Read AGENTS.md first.\n\n", {"file": "AGENTS.md"}]}]`,
  '}',
  '',
].join('\n',);

/**
 Content of the source file the rule reads.
 */
const AGENTS = 'The project guide lives here.\n';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'check-write-and-check',
  title: 'file-enforcer reports drift, writes the generated file and checks clean',
  columns: 110,
  rows: 28,
  sampleFiles: [
    {
      path: 'file-enforcer.config.jsonc',
      content: CONFIGURATION,
    },
    {
      path: 'AGENTS.md',
      content: AGENTS,
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'head file-enforcer.config.jsonc AGENTS.md',
    },
    {
      kind: 'waitFor',
      text: 'The project guide lives here.',
      label: 'both input files shown',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after showing the inputs',
    },
    {
      kind: 'type',
      text: 'file-enforcer check; echo "exit $?"',
      inShell: {
        fish: 'file-enforcer check; echo "exit $status"',
        pwsh: 'file-enforcer check; echo "exit $LASTEXITCODE"',
      },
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
      kind: 'waitForPrompt',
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
      kind: 'waitForPrompt',
      label: 'prompt after write',
    },
    {
      kind: 'type',
      text: 'file-enforcer check; echo "exit $?"',
      inShell: {
        fish: 'file-enforcer check; echo "exit $status"',
        pwsh: 'file-enforcer check; echo "exit $LASTEXITCODE"',
      },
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
      kind: 'waitForPrompt',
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
