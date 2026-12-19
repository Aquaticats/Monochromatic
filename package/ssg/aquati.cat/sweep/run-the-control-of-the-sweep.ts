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

 Run it with `pants --no-pantsd export-codegen //package/ssg/aquati.cat:test.sweep.control`.

 @module
 */

import { spawn } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  array,
  number,
  object,
  parse,
  string
} from 'valibot';

import { readPageList } from './read-the-page-list-of-a-build.ts';
import {
  DEFAULT_COLOUR_SCHEMES,
  DEFAULT_VIEWPORT_WIDTHS
} from './read-the-sweep-command-line.ts';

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
   The process's exit status, which the control's first check reads, settled once the process ends.
   */
  const closed = Promise.withResolvers<number>();
  child.once(
    'close',
    function settle(exitCode,) {
      closed.resolve(exitCode ?? (-1),);
    },
  );
  return {
    exitCode: await closed.promise,
    standardError: collectedError.join('',),
  };
}

/**
 One finding of the summary, in the fields the control's checks read.
 */
const CONTROL_FINDING_SHAPE = object({
  kind: string(),
  viewportWidth: number(),
  colourScheme: string(),
},);

/**
 The summary's fields the control's checks read, checked when the file is read.

 The summary arrives as JSON text from a run of another program, so it arrives as `unknown`; a summary that does not
 fit is a summary this control cannot judge, and reading it here is what keeps the checks from comparing fields a run
 never wrote.
 */
const CONTROL_SUMMARY_SHAPE = object({
  loads: number(),
  fatalFindingCount: number(),
  findings: array(CONTROL_FINDING_SHAPE,),
},);

/**
 One finding of the summary, in the fields the control's checks read.
 */
type ControlFinding = {
  /**
   The kind the run gave the finding.
   */
  readonly kind: string;
  /**
   The viewport width the arm ran at.
   */
  readonly viewportWidth: number;
  /**
   The colour scheme the arm ran at.
   */
  readonly colourScheme: string;
};

/**
 The summary's fields the control's checks read.
 */
type ControlSummary = {
  /**
   How many page loads the run attempted across its arms.
   */
  readonly loads: number;
  /**
   How many findings blocked a publish.
   */
  readonly fatalFindingCount: number;
  /**
   Every finding the run recorded.
   */
  readonly findings: readonly ControlFinding[];
};

/**
 Reads the summary one run wrote.

 @param outDir - Absolute path of the folder the run wrote to.

 @returns The summary's fields the checks read.

 @throws When the file does not hold a summary of that shape.
 */
async function readSummary({ outDir }: { readonly outDir: string; },): Promise<ControlSummary> {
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
  /**
   The summary's fields, which the parse checks before any check reads them.
   */
  const parsed = parse(
    CONTROL_SUMMARY_SHAPE,
    JSON.parse(text,),
  );
  return {
    loads: parsed.loads,
    fatalFindingCount: parsed.fatalFindingCount,
    findings: parsed.findings,
  };
}

/**
 How many page loads the sweep attempts over one fixture: every page, at every default width, in every default scheme.

 The number is derived from the tree and from the sweep's own defaults rather than written down, so a fixture that gains
 a page or a default that gains a width reddens the check below instead of passing on a stale count.

 @param tree - Absolute path of the fixture tree the sweep serves.

 @returns The number of loads one run over that tree records.
 */
async function expectedLoadsOf({ tree }: { readonly tree: string; },): Promise<number> {
  /**
   The pages the fixture tree serves.
   */
  const pages = await readPageList({ tree, },);
  return pages.length * DEFAULT_VIEWPORT_WIDTHS.length
    * DEFAULT_COLOUR_SCHEMES.length;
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
  readonly summary: ControlSummary;
  readonly kind: string;
}): readonly ControlFinding[] {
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
   The planted fixture this run serves.
   */
  const tree = join(
    import.meta.dirname,
    PLANTED_TREE,
  );
  /**
   What the planted run answered.
   */
  const run = await runSweep({
    tree,
    outDir,
  },);
  /**
   How many loads the run attempts over this fixture.
   */
  const expectedLoads = await expectedLoadsOf({ tree, },);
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
      description: 'it measured every load the fixture asks for, which is each page at each width in each scheme',
      held: summary.loads === expectedLoads,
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
   The clean fixture this run serves.
   */
  const tree = join(
    import.meta.dirname,
    CLEAN_TREE,
  );
  /**
   What the clean run answered.
   */
  const run = await runSweep({
    tree,
    outDir,
  },);
  /**
   How many loads the run attempts over this fixture.
   */
  const expectedLoads = await expectedLoadsOf({ tree, },);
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
      description: 'it measured every load the fixture asks for, which is each page at each width in each scheme',
      held: summary.loads === expectedLoads,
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
