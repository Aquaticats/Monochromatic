/**
 The burst-capacity memory-retention guard runs in a CI workflow.
 
 `src/burst-capacity.test.ts` is not discovered by the shared `test:unit` glob,
 so only a workflow step that names its task keeps the regression guard running.
 
 @module
 */

import { readFileSync, } from 'node:fs';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 The workflow every push check runs.
 */
const WORKFLOW_PATH = fileURLToPath(
  new URL('../../../../.github/workflows/push-checks.yml', import.meta.url,),
);

/**
 The task line the workflow must carry inside the logger-fuzz step's `TASKS` list.
 */
const BURST_CAPACITY_TASK_LINE = '//package/logger/core:test:burst-capacity';

/**
 The `id:` line that opens the logger check's step in the heavy Linux job.
 */
const LOGGER_FUZZ_STEP_ID = 'id: logger-fuzz';

/**
 The prefix that opens the following workflow step.
 */
const NEXT_STEP_PREFIX = '- name:';

await describe({
  name: 'burst-capacity CI wiring',
  children: [
    it({
      name: 'the push-checks logger step runs test:burst-capacity in its task list',
      fn: async () => {
        const lines = readFileSync(WORKFLOW_PATH, 'utf8',)
          .split('\n',)
          .map(function trimmed(line: string,): string {
            return line.trim();
          },);
        const stepAt = lines.indexOf(LOGGER_FUZZ_STEP_ID,);
        expect(stepAt,).toBeGreaterThanOrEqual(0,);
        const nextStepAt = lines.indexOf(NEXT_STEP_PREFIX, stepAt + 1,);
        const stepLines = lines.slice(
          stepAt,
          nextStepAt === (-1) ? lines.length : nextStepAt,
        );
        expect(stepLines,).toContain('TASKS: |',);
        expect(stepLines,).toContain(BURST_CAPACITY_TASK_LINE,);
      },
    },),
  ],
},);
