/**
 Records `file-enforcer explain` naming the rule that generates one path and the rule that reads another.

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
 Content of the source file the rule reads.
 */
const AGENTS = 'The project guide lives here.\n';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'explain-path-rule',
  title: 'file-enforcer explain names the rule that reads or writes a path',
  columns: 110,
  rows: 18,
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
      text: 'file-enforcer explain CLAUDE.md',
    },
    {
      kind: 'waitFor',
      text: '"code":"explain-output"',
      label: 'rule that generates the path',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after explaining the output',
    },
    {
      kind: 'type',
      text: 'file-enforcer explain AGENTS.md',
    },
    {
      kind: 'waitFor',
      text: '"code":"explain-input"',
      label: 'rule that reads the path',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after explaining the input',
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
