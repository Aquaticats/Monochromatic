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
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'check-and-update-the-lock',
  title: 'chromapm checks a plan and lock and rewrites declaration fields offline',
  columns: 100,
  rows: 25,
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
      text: 'cat chromapm.plan.jsonc',
    },
    {
      kind: 'waitFor',
      text: 'github:invented/trimly@1.4.0',
      label: 'invented plan entry',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the plan',
    },
    {
      kind: 'type',
      text: 'cat chromapm.lock.json',
    },
    {
      kind: 'waitFor',
      text: 'https://127.0.0.1:8443/downloads/trimly-1.4.0-linux-x64',
      label: 'lock download URL',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the lock',
    },
    {
      kind: 'type',
      text: String.raw`sed -i 's/"trimly"\]/"trimly", "trimly-fmt"]/' chromapm.plan.jsonc`,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the edit',
    },
    {
      kind: 'type',
      text: 'grep \'"bins"\' chromapm.plan.jsonc',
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
