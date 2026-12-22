/**
 Records `cli-fy` refusing an export name a small invented module does not
 export and listing the names it does.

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
 File name of the invented module in the recorded home.
 */
const MODULE_FILE = 'basket.mjs';

/**
 Text of the invented ESM module placed in the recorded home.
 */
const MODULE_TEXT = [
  'export function order(item, count, price) {',
  '  const total = (count * price).toFixed(2);',
  `  return \`\${count.toFixed(0)} x \${item} at \${price.toFixed(2)} EUR = \${total} EUR\`;`,
  '}',
  '',
  "export const currency = 'EUR';",
  '',
].join('\n',);

/**
 Last line of the invented module, shown before the refused lookup.
 */
const MODULE_LAST_LINE = "export const currency = 'EUR';";

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'unknown-export',
  title: 'cli-fy refuses an unknown export and lists the available ones',
  columns: 110,
  rows: 22,
  sampleFiles: [
    {
      path: MODULE_FILE,
      content: MODULE_TEXT,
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
      text: `cat ${MODULE_FILE}`,
    },
    {
      kind: 'waitFor',
      text: MODULE_LAST_LINE,
      label: 'invented module shown before the refused lookup',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after showing the module',
    },
    {
      kind: 'type',
      text: `cli-fy ./${MODULE_FILE} discount`,
    },
    {
      kind: 'waitFor',
      text: 'Available exports: currency, order',
      label: 'available export names in the refusal',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the refused lookup',
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
