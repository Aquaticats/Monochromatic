/**
 The control that shows the sweep can fail, and can pass, before it is trusted on a real build.

 It runs the sweep twice over two fixtures in this folder:

 - `fixtures-of-a-build-with-planted-defects`, a page with a box 900px wide, a date at 2.85:1 on
   white and an image whose bytes are a Git LFS pointer, which the sweep must fail on, naming
   overflow, contrast and the broken image, with the overflow only in the 320px arms, the contrast
   only in the light ones and the broken image in every arm;
 - `fixtures-of-a-clean-build`, a page with nothing planted and one image that decodes, which the
   sweep must pass, having measured all four arms of one page.

 The design's step 10 asks for exactly this before the sweep is trusted on a real build
 (`AGENTS.md` rule `QPC`: a null result counts only from a probe proven able to show one).

 Run it with `mise run //package/ssg/aquati.cat:test:sweep:control`.

 @module
 */

import { spawn } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

import type { Finding } from './findings-of-a-page-load.ts';
import type { SweepSummary } from './summarize-the-sweep.ts';

/**
 How long one sweep of a one-page fixture may take before the control gives up on it.

 A one-page tree is four loads, which measured 204 to 285 ms each in the survey
 (`page-measurements-width-320-scheme-light.jsonl`); four minutes leaves room for a browser launch
 and still ends a hung run.
 */
const CONTROL_RUN_DEADLINE_MILLISECONDS = 240_000;

/**
 The folder the two runs' records and reports are written to, inside the package's ignored cache.
 */
const CONTROL_OUTPUT_FOLDER = '.cache/sweep-control';

/**
 The fixture the sweep must fail on.
 */
const PLANTED_TREE = 'fixtures-of-a-build-with-planted-defects';

/**
 The fixture the sweep must pass.
 */
const CLEAN_TREE = 'fixtures-of-a-clean-build';

/**
 The width at which the planted box, 900px wide, runs past the viewport.
 */
const OVERFLOWING_WIDTH = 320;

/**
 What one run of the sweep answered.

 @internal
 */
type SweepRun = {
  /**
   The process exit status.
   */
  readonly exitCode: number;
  /**
   Everything the run wrote to standard error, which carries its progress and its verdict.
   */
  readonly standardError: string;
};

/**
 One check the control makes.

 @internal
 */
type ControlCheck = {
  /**
   What the check proves, in plain words.
   */
  readonly description: string;
  /**
   Whether the run did what the check requires.
   */
  readonly held: boolean;
};

/**
 Runs the sweep over one tree and answers with its exit status and its standard error.

 @param tree - Absolute path of the tree to sweep.
 
 @param outDir - Absolute path of the folder to write the records and the report to.

 @returns What the run answered.
 */
async function runSweep({
  tree,
  outDir
}: {
  readonly tree: string;
  readonly outDir: string;
}): Promise<SweepRun> {
  /**
   The sweep's own program, which this control drives as a user does.
   */
  const runnerPath = join(
    import.meta.dirname,
    'run-the-sweep-over-a-build.ts',
  );
  /**
   The sweep process under test.
   */
  const child = spawn(
    'node',
    [
      runnerPath,
      '--dist',
      tree,
      '--out',
      outDir,
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    }
  );
  /**
   The process's standard error, which carries the verdict.
   */
  const standardError = child.stderr;
  if (standardError === null) throw new Error('the sweep was started without its error stream',);
  standardError.setEncoding('utf8',);
  /**
   The run's standard error as it arrives.
   */
  const collectedError: string[] = [];
  standardError.on(
    'data',
    function collectStandardError(chunk: string,): void {
      collectedError.push(chunk,);
    },
  );
  /**
   The deadline that ends a run which hangs.
   */
  const deadline = AbortSignal.timeout(CONTROL_RUN_DEADLINE_MILLISECONDS,);
  deadline.addEventListener(
    'abort',
    function endTheChild(): void {
      child.kill('SIGKILL',);
    },
    { once: true, },
  );
  /**
   The process's exit status, which the control's first check reads.
   */
  const closed = new Promise<number>(function resolveOnClose(resolve,) {
    child.once(
      'close',
      function settle(exitCode,) {
        resolve(exitCode ?? (-1),);
      },
    );
  },);
  return {
    exitCode: await closed,
    standardError: collectedError.join('',),
  };
}

/**
 Reads the summary one run wrote.

 @param outDir - Absolute path of the folder the run wrote to.

 @returns The summary the run wrote.
 */
async function readSummary({ outDir }: { readonly outDir: string; },): Promise<SweepSummary> {
  /**
   The summary as text, which the run wrote before it failed or passed.
   */
  const text = await readFile(
    join(
      outDir,
      'summary.json',
    ),
    'utf8',
  );
  return JSON.parse(text,) as SweepSummary;
}

/**
 Selects the findings of one kind.

 @param summary - The run's summary.
 
 @param kind - The kind to select.

 @returns The findings of that kind.
 */
function findingsOf({
  summary,
  kind
}: {
  readonly summary: SweepSummary;
  readonly kind: Finding['kind'];
}): readonly Finding[] {
  return summary.findings
    .filter(function isKind(finding,) {
      return finding.kind === kind;
    },);
}

/**
 Checks the run over the tree with planted defects.

 @param outDir - Absolute path of the folder the planted run wrote to.

 @returns One check per requirement, in the order the control reports them.
 */
async function checksOfThePlantedRun({ outDir }: { readonly outDir: string; },): Promise<readonly ControlCheck[]> {
  /**
   What the planted run answered.
   */
  const run = await runSweep({
    tree: join(
      import.meta.dirname,
      PLANTED_TREE,
    ),
    outDir,
  },);
  /**
   The summary the planted run wrote.
   */
  const summary = await readSummary({ outDir, },);
  /**
   The overflow findings it holds.
   */
  const overflow = findingsOf({
    summary,
    kind: 'overflow',
  },);
  /**
   The contrast findings it holds.
   */
  const contrast = findingsOf({
    summary,
    kind: 'contrast',
  },);
  /**
   The broken-image findings it holds.
   */
  const brokenImages = findingsOf({
    summary,
    kind: 'broken-image',
  },);
  return [
    {
      description: 'the run over the planted tree failed',
      held: run.exitCode !== 0,
    },
    {
      description: 'its failure names overflow, contrast and a broken image',
      held: (overflow.length > 0) && (contrast.length > 0)
        && (brokenImages.length > 0),
    },
    {
      description: 'it names the broken image once in every load, since the image breaks at any width and scheme',
      held: brokenImages.length === summary.loads,
    },
    {
      description: `every overflow finding is in the ${String(OVERFLOWING_WIDTH,)}px arms`,
      held: (overflow.length > 0)
        && overflow.every(function atTheNarrowWidth(finding,) {
          return finding.viewportWidth === OVERFLOWING_WIDTH;
        },),
    },
    {
      description: 'every contrast finding is in the light arm',
      held: (contrast.length > 0)
        && contrast.every(function inTheLightScheme(finding,) {
          return finding.colourScheme === 'light';
        },),
    },
    {
      description: 'it measured four loads, which is one page at two widths in two schemes',
      held: summary.loads === 4,
    },
  ];
}

/**
 Checks the run over the tree with nothing planted.

 @param outDir - Absolute path of the folder the clean run wrote to.

 @returns One check per requirement, in the order the control reports them.
 */
async function checksOfTheCleanRun({ outDir }: { readonly outDir: string; },): Promise<readonly ControlCheck[]> {
  /**
   What the clean run answered.
   */
  const run = await runSweep({
    tree: join(
      import.meta.dirname,
      CLEAN_TREE,
    ),
    outDir,
  },);
  /**
   The summary the clean run wrote.
   */
  const summary = await readSummary({ outDir, },);
  return [
    {
      description: 'the run over the clean tree passed',
      held: run.exitCode === 0,
    },
    {
      description: 'it found nothing fatal',
      held: summary.fatalFindingCount === 0,
    },
    {
      description: 'it found nothing at all, so the clean fixture plants nothing',
      held: summary.findings
        .length
        === 0,
    },
    {
      description: 'it measured four loads, which is one page at two widths in two schemes',
      held: summary.loads === 4,
    },
  ];
}

/**
 Runs both fixtures' checks, prints one line per check, and fails when any of them does not hold.

 @param checks - Every check the control made.
 */
function judge({ checks }: { readonly checks: readonly ControlCheck[]; },): void {
  for (const check of checks) {
    process.stderr
      .write(`${check.held ? 'held' : 'failed'}: ${check.description}\n`,);
  }
  /**
   The checks that did not hold, which a reader has to read.
   */
  const failed = checks.filter(function didNotHold(check,) {
    return !check.held;
  },);
  if (failed.length === 0) {
    process.stderr
      .write(`the sweep's control holds: ${String(checks.length,)} checks\n`,);
    return;
  }
  throw new Error(
    `${String(failed.length,)} of ${String(checks.length,)} control checks failed: ${
       failed.map(function asText(check,) {
      return check.description;
    },)
         .join('; ')}`,
  );
}

/**
 The folder the planted run writes its records and report to.
 */
const plantedOutDir = join(
  import.meta.dirname,
  CONTROL_OUTPUT_FOLDER,
  'planted-defects',
);
/**
 The folder the clean run writes its records and report to.
 */
const cleanOutDir = join(
  import.meta.dirname,
  CONTROL_OUTPUT_FOLDER,
  'clean',
);

/**
 The planted tree's checks, run first because its failure is what makes the clean run mean anything.
 */
const plantedChecks = await checksOfThePlantedRun({ outDir: plantedOutDir, },);
/**
 The clean tree's checks, which show the sweep can still pass.
 */
const cleanChecks = await checksOfTheCleanRun({ outDir: cleanOutDir, },);

judge({ checks: [
  ...plantedChecks,
  ...cleanChecks,
], },);
