/**
 Pins what `.github/workflows/push-checks.yml` itself must declare for the forbidden-strings scan, now that the scan is one
 program of the push-checks workflow.

 The replaced `forbidden-strings.yml` held five scan steps of shell; its own suite pinned their headings backwards (that
 they were gone) and pinned what stayed: the step that runs the program, the variables it binds, the workflow's own scan
 scope marker, the checkout history the link steps read blobs from, and the read-only permission the record read needs.
 This suite pins the same things where they now live.

 @module
 */

import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 The workflow file, read once from the repository this suite lives in.
 */
const WORKFLOW_PATH = join(
  import.meta.dirname,
  '../../../../.github/workflows/push-checks.yml',
);

/**
 The workflow file's text.
 */
const WORKFLOW = readFileSync(
  WORKFLOW_PATH,
  'utf8',
);

/**
 The program the scan step runs, as the step names it.
 */
const SCAN_STEP_PROGRAM = 'run: node package/monorepo-task/core-exec/src/forbidden-strings-cli-scan.ts';

/**
 The heading of the step that runs the scan program.
 */
const SCAN_STEP_HEADING = '      - name: Scan for forbidden strings\n';

/**
 The heading of the step that installs the scanner the scan runs.
 */
const INSTALL_STEP_HEADING = '      - name: Install the pinned forbidden-strings scanner\n';

/**
 The marker a workflow revision's push runs carry when they scan the tree-to-tree delta from their baseline.
 */
const VALIDATED_TREE_MARKER = 'validated-tree-watermark-v1';

/**
 Answers one step's own text, from its heading to the end of that step.

 @param heading - the step's heading, as the file spells it

 @returns the step's own text, heading included

 @throws {@link Error} When the workflow declares no such step

 @example
 ```ts
 const step = stepText({ heading: SCAN_STEP_HEADING });
 ```
 */
function stepText({ heading, }: { readonly heading: string; },): string {
  /**
   Where the step's heading starts.
   */
  const start = WORKFLOW.indexOf(heading,);
  if (start === (-1)) {
    throw new Error(
      `The workflow declares no step headed "${heading.trim()}", so nothing runs what this suite pins. Restore the step, or update this case with the heading it has now.`,
    );
  }
  /**
   Where the next step starts, or the end of the file when this step is the last one of its job.
   */
  const next = WORKFLOW.indexOf('\n      - name: ', start + heading.length,);
  return WORKFLOW.slice(
    start,
    (next === (-1)) ? WORKFLOW.length : next,
  );
}

/**
 One step's `run:` line, without the field name.

 @param heading - the step's heading, as the file spells it

 @returns the command the step runs

 @throws {@link Error} When the step declares no `run:` line

 @example
 ```ts
 const command = stepCommand({ heading: SCAN_STEP_HEADING });
 ```
 */
function stepCommand({ heading, }: { readonly heading: string; },): string {
  /**
   The step's own text.
   */
  const step = stepText({ heading, },);
  /**
   The first `run:` field the step declares.
   */
  const run = step.split('\n',)
    .find(function isRunField(line: string,): boolean {
      return line.startsWith('        run:',);
    },);
  if (run === undefined) {
    throw new Error(
      `The step headed "${heading.trim()}" declares no \`run:\` field, so it runs no program.`,
    );
  }
  return run.slice('        run:'.length,)
    .trim();
}

await describe({
  name: 'the push-checks workflow\'s forbidden-strings scan',
  concurrency: 1,
  children: [
    it({
      name: 'installs the pinned scanner and then runs the scan as one program call with its variables',
      fn: async function declaresScanProgramStep() {
        expect(WORKFLOW,).toContain(INSTALL_STEP_HEADING.trim(),);
        expect(stepCommand({ heading: INSTALL_STEP_HEADING, },),)
          .toBe('node package/monorepo-task/core-exec/src/forbidden-strings-cli-install.ts',);
        expect(WORKFLOW,).toContain(SCAN_STEP_PROGRAM,);
        expect(stepCommand({ heading: SCAN_STEP_HEADING, },),)
          .toBe('node package/monorepo-task/core-exec/src/forbidden-strings-cli-scan.ts',);
        // One command is one code line, so the step stays inside the workflow shell budget without any ratchet.
        expect(stepText({ heading: SCAN_STEP_HEADING, },),).not.toContain('run: |',);
        /**
         The scan step's own text, which binds the secret, the token and the plan's baseline.
         */
        const scan = stepText({ heading: SCAN_STEP_HEADING, },);
        expect(scan,).toContain('FORBIDDEN_STRINGS_LIST:',);
        expect(scan,).toContain('secrets.FORBIDDEN_STRINGS_LIST',);
        expect(scan,).toContain('GH_TOKEN:',);
        expect(scan,).toContain('github.token',);
        expect(scan,).toContain('FORBIDDEN_STRINGS_BASELINE: ${{ steps.plan.outputs.check-forbidden-strings-since }}',);
        expect(scan,).toContain('continue-on-error: true',);
      },
    },),
    it({
      name: 'keeps the marker, the checkout history, the read-only permissions and the four triggers the scope needs',
      fn: async function keepsBaselinePrerequisites() {
        // A candidate revision is trusted only when its own copy of the workflow carries the marker, and this very file
        // must carry it too, or no run can ever prove a tree and every push would scan the whole tree.
        expect(WORKFLOW,).toContain(VALIDATED_TREE_MARKER,);
        // The link steps read each link's stored target text out of the tree's blobs, which needs the whole history.
        expect(WORKFLOW,).toContain('filter: blob:none',);
        expect(WORKFLOW,).toContain('Fetch the history the ranges are measured against',);
        expect(WORKFLOW,).toContain('fetch-depth: 1',);
        // The record read is the read-only `actions: read`; a status or a tag would need write scope.
        expect(WORKFLOW,).toContain('  actions: read',);
        expect(WORKFLOW,).toContain('  contents: read',);
        expect(WORKFLOW,).toContain('  pull_request:\n    branches: [\'main\']\n',);
        expect(WORKFLOW,).toContain('  merge_group:\n    branches: [\'main\']\n',);
        expect(WORKFLOW,).toContain('  push:\n    branches: [\'main\']\n',);
        // The five shell steps are gone, so none of their headings may come back beside the program.
        for (const heading of [
          '    - name: Materialize deny-list\n',
          '    - name: List changed files\n',
          '    - name: Scan changed files\n',
          "    - name: Write each link's stored target text to a file\n",
          "    - name: Scan each link's stored target text and each gitlink's name\n",
        ]) {
          expect(WORKFLOW,).not.toContain(heading,);
        }
      },
    },),
  ],
},);
