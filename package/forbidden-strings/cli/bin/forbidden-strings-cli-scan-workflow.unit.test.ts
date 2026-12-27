/**
 Pins what `.github/workflows/push-checks.yml` itself must declare for the forbidden-strings scan, now that its five scan
 steps are one program: the step that runs the program, the variables it binds, the workflow's own scan-scope marker,
 the checkout the scan reads blobs from, and the read-only permissions the run list needs.

 The two cases here are the ported successors of `the_workflow_declares_a_step_that_writes_each_links_stored_target_text`
 and `the_workflow_declares_a_step_that_scans_links_and_gitlinks`: those read extracted shell bodies, so with the shell gone
 they read the workflow text that replaces it. What they pinned is still pinned: every entry the file scan sets aside reaches
 the link step (the program's own cases cover the behaviour), and the workflow declares the step that makes it happen.

 They read the step in `.github/workflows/push-checks.yml` because `.github/workflows/forbidden-strings.yml`, which held it
 until 2026-12-06, was deleted that day when the one workflow replaced it. Two things moved with the step and are pinned
 where they now stand: `fetch-depth: 0`, the whole history the link steps read stored blob text out of, became a blobless
 partial clone (`filter: blob:none`) that Git fetches a blob into on demand, plus the history deepening
 `package/monorepo-task/core-exec/src/ci-push-checks-history.ts` runs for the range; and `attestations: read` is now
 declared for the step that installs the scanner as well as for the scan.

 @module
 */

import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';

const { describe, expect, it, } = await import(
  '../../../test-harness/core/src/index.ts',
);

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
 The heading that opens the next step, at the depth a job's steps sit at in this workflow.
 */
const NEXT_STEP_HEADING = '\n      - name: ';

/**
 The marker a workflow revision's push runs carry when they scan the tree-to-tree delta from their baseline.
 */
const VALIDATED_TREE_MARKER = 'validated-tree-watermark-v1';

/**
 Answers the workflow's text from the scan step's heading to the end of that step.

 @returns The step's own text, heading included

 @throws {@link Error} When the workflow declares no such step

 @example
 ```ts
 const step = scanStepText();
 ```
 */
function scanStepText(): string {
  /**
   Where the scan step's heading starts.
   */
  const start = WORKFLOW.indexOf(SCAN_STEP_HEADING,);
  if (start === (-1)) {
    throw new Error(
      `The workflow declares no step headed "${SCAN_STEP_HEADING.trim()}", so nothing runs the scan program. Restore the step, or update this case with the heading it has now.`,
    );
  }
  /**
   Where the next step starts, or the end of the file when the scan step is the last one.
   */
  const next = WORKFLOW.indexOf(NEXT_STEP_HEADING, start + SCAN_STEP_HEADING.length,);
  return WORKFLOW.slice(
    start,
    (next === (-1)) ? WORKFLOW.length : next,
  );
}

/**
 The scan step's `run:` line, without the field name.

 @returns The command the step runs

 @throws {@link Error} When the step declares no `run:` line

 @example
 ```ts
 const command = scanStepCommand();
 ```
 */
function scanStepCommand(): string {
  /**
   The step's own text.
   */
  const step = scanStepText();
  /**
   The first `run:` field the step declares.
   */
  const run = step.split('\n',)
    .find(function isRunField(line: string,) {
      return line.startsWith('        run:',);
    },);
  if (run === undefined) {
    throw new Error(
      'The scan step declares no `run:` field, so it runs no program. The step must run the checked-in scan program with `run: node <program path>`.',
    );
  }
  return run.slice('        run:'.length,)
    .trim();
}

await describe({
  name: 'forbidden-strings scan step of the push-checks workflow',
  concurrency: 1,
  children: [
    it({
      name: 'declares the step that writes each link target text and scans it, as one program call with its variables',
      fn: async function declaresScanProgramStep() {
        expect(WORKFLOW,).toContain(SCAN_STEP_PROGRAM,);
        expect(scanStepCommand(),).toBe('node package/monorepo-task/core-exec/src/forbidden-strings-cli-scan.ts',);
        // One command is one code line, so the step stays inside the workflow shell budget without any ratchet.
        expect(scanStepText(),).not.toContain('run: |',);
        expect(scanStepText(),).toContain('FORBIDDEN_STRINGS_LIST:',);
        expect(scanStepText(),).toContain('secrets.FORBIDDEN_STRINGS_LIST',);
        expect(scanStepText(),).toContain('GH_TOKEN:',);
        expect(scanStepText(),).toContain('github.token',);
      },
    },),
    it({
      name: 'keeps the marker, a checkout whose blobs it can read, the read-only permissions and the three triggers the scope needs',
      fn: async function keepsBaselinePrerequisites() {
        // A candidate revision is trusted only when its own workflow copy carries the marker, and this very file must
        // carry it too, or no run can ever prove a tree and every push would scan the whole tree.
        expect(WORKFLOW,).toContain(VALIDATED_TREE_MARKER,);
        // The link steps read each link's stored target text out of the tree's blobs. This checkout holds no blob until a
        // run asks for one, which a partial clone answers from the remote, so the history the ranges are measured
        // against is a separate fetch.
        expect(WORKFLOW,).toContain('          filter: blob:none\n',);
        expect(WORKFLOW,).toContain(
          'run: git fetch --no-tags --prune origin +refs/heads/main:refs/remotes/origin/main\n',
        );
        // `gh run list` is the read-only read of this workflow's past runs; statuses and tags would need write scope.
        expect(WORKFLOW,).toContain('  actions: read',);
        expect(WORKFLOW,).toContain('  contents: read',);
        expect(WORKFLOW,).toContain('  attestations: read',);
        expect(WORKFLOW,).toContain('  pull_request:\n    branches: [\'main\']\n',);
        expect(WORKFLOW,).toContain('  merge_group:\n    branches: [\'main\']\n',);
        expect(WORKFLOW,).toContain('  push:\n    branches: [\'main\']\n',);
        // The five shell steps are gone, so none of their headings may come back beside the program.
        for (const heading of [
          '      - name: Materialize deny-list\n',
          '      - name: List changed files\n',
          '      - name: Scan changed files\n',
          "      - name: Write each link's stored target text to a file\n",
          "      - name: Scan each link's stored target text and each gitlink's name\n",
        ]) {
          expect(WORKFLOW,).not.toContain(heading,);
        }
      },
    },),
  ],
},);
