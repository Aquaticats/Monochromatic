/**
 Records `file-enforcer watch` regenerating `CLAUDE.md` when its source changes and warning when the generated file is edited by hand.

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
 Initial content of the source file the rule reads.
 */
const AGENTS = 'The project guide lives here.\n';

/**
 Changed content of the source file.
 */
const CHANGED_AGENTS = 'The project guide changed.\n';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'watch-updates-and-warns',
  title: 'file-enforcer watch keeps the generated file current and warns about a hand edit',
  columns: 110,
  rows: 34,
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
      kind: 'waitFor',
      text: PROMPT,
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
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after showing the inputs',
    },
    {
      kind: 'type',
      text: 'file-enforcer watch',
    },
    {
      kind: 'waitFor',
      text: '"code":"watch-started"',
      label: 'watcher started',
    },
    {
      kind: 'waitFor',
      text: '"code":"write-done"',
      label: 'first run wrote the missing generated file',
    },
    {
      kind: 'writeFile',
      path: 'AGENTS.md',
      content: CHANGED_AGENTS,
      caption: 'edit AGENTS.md to "The project guide changed."',
    },
    {
      kind: 'waitFor',
      text: 'edit AGENTS.md',
      label: 'outside change caption for the source file',
    },
    {
      kind: 'waitFor',
      text: '"code":"file-written"',
      label: 'generated file rewritten after the source changed',
    },
    {
      kind: 'waitFor',
      text: '"code":"write-done"',
      label: 'result after the source changed',
    },
    {
      kind: 'writeFile',
      path: 'CLAUDE.md',
      content: 'edited by hand\n',
      caption: 'edit CLAUDE.md by hand',
    },
    {
      kind: 'waitFor',
      text: 'edit CLAUDE.md by hand',
      label: 'outside change caption for the generated file',
    },
    {
      kind: 'waitFor',
      text: '"code":"generated-file-edited"',
      label: 'warning about the hand edit',
    },
    {
      kind: 'waitFor',
      text: '"code":"file-written"',
      label: 'generated file restored after the hand edit',
    },
    {
      kind: 'waitFor',
      text: '"code":"write-done"',
      label: 'result after the hand edit',
    },
    {
      kind: 'key',
      key: 'Control-C',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the watcher stopped',
    },
    {
      kind: 'type',
      text: 'exit 0',
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
