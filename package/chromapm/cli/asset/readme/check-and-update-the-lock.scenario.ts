/**
 Records `chromapm install --lockfile-only --frozen-lockfile` refusing a plan
 whose declaration fields changed, and the offline rewrite that brings the lock
 up to date.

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
 Command showing the plan's `bins` line.
 */
const SHOW_PLAN_BINS = String.raw`grep '"bins"' chromapm.plan.jsonc`;

/**
 Command showing the lock's `bins` array.
 */
const SHOW_LOCK_BINS = String.raw`sed -n '/"bins": \[/,/\]/p' chromapm.lock.json`;

/**
 Command that adds a second bin name to the invented plan.
 */
const EDIT_PLAN_BINS = String.raw`sed -i 's/"trimly"\]/"trimly", "trimly-fmt"]/' chromapm.plan.jsonc`;

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'check-and-update-the-lock',
  title: 'chromapm checks a plan and lock and rewrites declaration fields offline',
  columns: 100,
  rows: 13,
  sampleFiles: [
    {
      path: 'chromapm.plan.jsonc',
      from: 'files/workspace-chromapm-plan.jsonc',
    },
    {
      path: 'chromapm.lock.json',
      from: 'files/workspace-chromapm-lock.json',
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
      text: SHOW_PLAN_BINS,
    },
    {
      kind: 'waitFor',
      text: '"bins": ["trimly"],',
      label: 'plan bins line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the plan bins',
    },
    {
      kind: 'type',
      text: SHOW_LOCK_BINS,
    },
    {
      kind: 'waitFor',
      text: '"trimly"',
      label: 'lock bins line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the lock bins',
    },
    {
      kind: 'type',
      text: EDIT_PLAN_BINS,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the edit',
    },
    {
      kind: 'type',
      text: SHOW_PLAN_BINS,
    },
    {
      kind: 'waitFor',
      text: '"bins": ["trimly", "trimly-fmt"],',
      label: 'changed bins line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the changed line',
    },
    {
      kind: 'type',
      text: 'chromapm install --lockfile-only --frozen-lockfile',
    },
    {
      kind: 'waitFor',
      text: 'run `chromapm install --lockfile-only --offline` (it works offline)',
      label: 'offline repair named by the refusal',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the refusal',
    },
    {
      kind: 'type',
      text: 'chromapm install --lockfile-only --offline',
    },
    {
      kind: 'waitFor',
      text: 'chromapm lock rewritten from the plan, 1 tool, resolution kept',
      label: 'offline rewrite summary',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the rewrite',
    },
    {
      kind: 'type',
      text: 'chromapm install --lockfile-only --frozen-lockfile',
    },
    {
      kind: 'waitFor',
      text: 'chromapm lock is current: 1 tool, digest verified',
      label: 'current lock summary',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the check',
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
