/**
 Records `cli-fy` calling a function from a small invented module with
 coerced arguments.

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
 Last line of the invented module, shown before the call.
 */
const MODULE_LAST_LINE = "export const currency = 'EUR';";

/**
 Result line the call prints for the chosen arguments.
 */
const RESULT_LINE = '3 x notebook at 12.50 EUR = 37.50 EUR';

/**
 Logger fallback notice printed in a folder with no `node_modules` above it.
 */
const LOGGER_NOTICE =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'call-function-with-arguments',
  title: 'cli-fy calls a function from a module with coerced arguments',
  columns: 110,
  rows: 27,
  sampleFiles: [
    {
      path: MODULE_FILE,
      content: MODULE_TEXT,
    },
  ],
  unorderedLines: [LOGGER_NOTICE,],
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
      label: 'invented module shown before the call',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after showing the module',
    },
    {
      kind: 'type',
      text: `cli-fy ./${MODULE_FILE} order notebook 3 12.5`,
    },
    {
      kind: 'waitFor',
      text: RESULT_LINE,
      label: 'result of the coerced call',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the call',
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
