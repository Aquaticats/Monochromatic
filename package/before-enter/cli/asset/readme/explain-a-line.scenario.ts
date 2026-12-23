/**
 Records `before-enter explain` showing which rule matches a line and what
 the line becomes, without running it.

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
 Line that loads the hook the way the README tells a person to.
 */
const HOME_BASHRC = 'eval "$(before-enter init bash)"\n';

/**
 Rule file read from the invented home.
 */
const RULE_FILE = '.config/monochromatic-dev/before-enter/sort.jsonc';

/**
 Rule file text that makes `sort` sort numbers numerically.
 */
const SORT_RULE = [
  '{',
  '  "rules": [',
  '    {',
  String.raw`      "name": "sort-numeric", "when": "^sort(?:\\s|$)",`,
  String.raw`      "rewrite": { "replace": "^sort(\\s)", "with": "sort --numeric-sort$1" },`,
  '    },',
  '  ],',
  '}',
  '',
].join('\n');

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'explain-a-line',
  title: 'before-enter explain shows what a rule does to a line without running it',
  columns: 80,
  rows: 20,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: RULE_FILE,
      content: SORT_RULE,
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
      text: `cat ${RULE_FILE}`,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after reading the rule file',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'echo sort numbers.txt | before-enter explain --shell=bash',
    },
    {
      kind: 'waitFor',
      text: 'final line: sort --numeric-sort numbers.txt',
      label: 'explained final line',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the explanation',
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
