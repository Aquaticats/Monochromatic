/**
 Serves one built site on loopback, drives the sweep's four arms over it, and writes the report.

 This is what `pants --no-pantsd run //:node -- package/ssg/aquati.cat/sweep/run-the-sweep-over-a-build.ts --dist <dir>` runs:

 ```sh
 node sweep/run-the-sweep-over-a-build.ts --dist dist
 ```

 It opens every page of the tree at 320px and at 1280px, in the light and in the dark scheme, with
 `sweep.ts` driving `agent-browser`; keeps one JSONL record per load; writes `summary.json` and
 `report.md`; and fails on any finding the design's failure list names. The four arms run side by side,
 each in a browser session of its own against the one served build. The server and the browsers are
 closed when it ends, whether it passed or failed.

 @module
 */

import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';

import {
  findingsOfArm,
  type Finding
} from './findings-of-a-page-load.ts';
import { readPageList } from './read-the-page-list-of-a-build.ts';
import { readSweepOptions } from './read-the-sweep-command-line.ts';
import { startServedBuild } from './serve-a-built-tree-with-caddy.ts';
import { closeBrowserSession } from './browse-with-agent-browser.ts';
import {
  runSweepArm,
  type SweepArmResult
} from './sweep.ts';
import {
  fatalKindCounts,
  writeSummary,
  type ArmSummary,
  type SweepSummary
} from './summarize-the-sweep.ts';

/**
 The served build and the arms' browser sessions, with the cleanup they need when the scope ends.
 */
type RunningSweep = {
  /**
   Origin to open pages against, without a trailing slash.
   */
  readonly baseUrl: string;
  /**
   Closes every arm's browser session, then stops the server.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 One arm's browser shape and the browser session it runs in.
 */
type ArmShape = {
  /**
   Viewport width the arm asks for.
   */
  readonly viewportWidth: number;
  /**
   Colour scheme the arm asks for.
   */
  readonly colourScheme: 'light' | 'dark';
  /**
   The arm's own browser session.
   */
  readonly sessionName: string;
};

/**
 One arm's browser shape and result, which the report is written from.
 */
type CompletedArm = {
  /**
   Viewport width the arm asked for.
   */
  readonly viewportWidth: number;
  /**
   Colour scheme the arm asked for.
   */
  readonly colourScheme: string;
  /**
   What the arm measured.
   */
  readonly result: SweepArmResult;
};

/**
 Names the arm's JSONL file the way the survey named its own, so a reader can compare the two.

 @param viewportWidth - Viewport width of the arm.
 
 @param colourScheme - Colour scheme of the arm.

 @returns The file name.
 */
function armFileName({
  viewportWidth,
  colourScheme
}: {
  readonly viewportWidth: number;
  readonly colourScheme: string;
}): string {
  return `page-measurements-width-${String(viewportWidth,)}-scheme-${colourScheme}.jsonl`;
}

/**
 Counts findings of each kind in one line, for the terminal.

 @param findings - Every finding.

 @returns The kinds with a fatal finding, each with how many, or that none is fatal.
 */
function verdictLine({ findings }: { readonly findings: readonly Finding[]; },): string {
  /**
   How many findings each fatal kind holds.
   */
  const counts = fatalKindCounts({ findings, },);
  if (counts.size === 0) return 'no fatal finding';
  /**
   One `kind count` part per fatal kind.
   */
  const parts: string[] = [];
  for (const [kind, count,] of counts) parts.push(`${kind} ${String(count,)}`,);
  return parts.join(', ',);
}

/**
 Writes the summary and the report, prints the verdict, and fails on a fatal finding.

 @param tree - The build tree that was served.
 
 @param outDir - Where the report and the arm records go.
 
 @param baseUrl - The origin the arms opened pages against.
 
 @param pageCount - How many pages each arm was asked to open.
 
 @param arms - Every arm's shape and result.

 @returns The report's path.

 @throws When any finding blocks a publish.
 */
async function reportAndJudge({
  tree,
  outDir,
  baseUrl,
  pageCount,
  arms
}: {
  readonly tree: string;
  readonly outDir: string;
  readonly baseUrl: string;
  readonly pageCount: number;
  readonly arms: readonly CompletedArm[];
}): Promise<string> {
  /**
   Every finding of every arm.
   */
  const findings: Finding[] = [];
  /**
   One summary entry per arm.
   */
  const armSummaries: ArmSummary[] = [];
  /**
   How many page loads the arms attempted, counted as the arms are read.
   */
  const totals = { loads: 0, };
  for (const arm of arms) {
    findings.push(...findingsOfArm({
      arm: arm.result,
      baseUrl,
    },),);
    totals.loads += arm.result
      .records
      .length
      + arm.result
        .notMeasuredPages
        .length;
    armSummaries.push({
      viewportWidth: arm.viewportWidth,
      colourScheme: arm.colourScheme,
      measuredPages: arm.result
        .records
        .length,
      notMeasuredPages: arm.result
        .notMeasuredPages,
      jsonl: arm.result
        .outputPath,
    },);
  }
  /**
   How many findings block a publish.
   */
  const fatalFindingCount = findings.filter(function isFatal(finding,) {
    return finding.fatal;
  },)
    .length;
  /**
   The machine-readable result, and what the report is written from.
   */
  const summary: SweepSummary = {
    schemaVersion: 1,
    distDir: tree,
    outDir,
    baseUrl,
    pageCount,
    loads: totals.loads,
    arms: armSummaries,
    findings,
    fatalFindingCount,
    reportedOnlyFindingCount: findings.length - fatalFindingCount,
  };
  /**
   The paths the summary and the report were written to.
   */
  const written = await writeSummary({ summary, },);
  process.stderr
    .write(
    `sweep verdict: ${verdictLine({ findings, },)}; `
      + `${String(findings.length,)} findings, report at ${written.reportPath}\n`,
    );
  if (fatalFindingCount > 0) {
    throw new Error(
      `${String(fatalFindingCount,)} findings block a publish: ${verdictLine({ findings, },)}; `
        + `each is listed in ${written.reportPath}`,
    );
  }
  return written.reportPath;
}

/**
 Starts the server over one tree, and the cleanup of the arms' browser sessions, in one scope.

 The browsers are closed before the server they were reading from, which is why both lifecycles are one
 value: the scope's end runs them in that order whether the sweep passed or threw. Every session is asked
 to close and the server is stopped even when a close fails; the first failed close is then thrown.

 @param tree - The build tree to serve.
 
 @param outDir - Where the wrapper Caddyfile and Caddy's state go.
 
 @param sessionNames - The browser session of each arm.
 
 @param commandTimeoutMilliseconds - How long each browser close may take.

 @returns The running sweep.
 */
async function startSweepRun({
  tree,
  outDir,
  sessionNames,
  commandTimeoutMilliseconds
}: {
  readonly tree: string;
  readonly outDir: string;
  readonly sessionNames: readonly string[];
  readonly commandTimeoutMilliseconds: number;
}): Promise<RunningSweep> {
  /**
   The build served on loopback.
   */
  const served = await startServedBuild({
    tree,
    outDir,
  },);
  return {
    baseUrl: served.baseUrl,
    [Symbol.asyncDispose]: async function endTheSweep(): Promise<void> {
      /**
       How each session's close ended.
       */
      const closings = await Promise.allSettled(sessionNames.map(async function closeOne(sessionName: string,) {
        await closeBrowserSession({
          sessionName,
          commandTimeoutMilliseconds,
        },);
      },),);
      await served[Symbol.asyncDispose]();
      for (const closing of closings) {
        if (closing.status === 'rejected') {
          throw new Error(
            'closing a browser session of the sweep failed',
            { cause: closing.reason, },
          );
        }
      }
    },
  };
}

/**
 Serves one tree, drives every arm over it, writes the report and closes the server and browser.

 @param options - The tree, the output folder and the browser shapes to run.

 @throws When the tree holds no page, or when any finding blocks a publish.
 */
async function sweepBuild(options: {
  readonly tree: string;
  readonly outDir: string;
  readonly viewportWidths: readonly number[];
  readonly colourSchemes: readonly ('light' | 'dark')[];
  readonly sessionName: string;
  readonly settleMilliseconds: number;
  readonly commandTimeoutMilliseconds: number;
  readonly deadlineAtEpochMilliseconds: number;
}): Promise<void> {
  /**
   The pages every arm opens.
   */
  const pages = await readPageList({ tree: options.tree, },);
  if (pages.length === 0) throw new Error(`${options.tree} holds no *.html page to sweep`,);
  await mkdir(
    options.outDir,
    { recursive: true, },
  );
  process.stderr
    .write(
    `${String(pages.length,)} pages, ${String(options.viewportWidths
      .length,)} widths and `
      + `${String(options.colourSchemes
        .length,)} schemes to sweep\n`,
    );

  /**
   Every arm's browser shape and its own browser session, in the order the report lists the arms.
   */
  const armShapes = options.viewportWidths
    .flatMap(function armsAtWidth(viewportWidth: number,): readonly ArmShape[] {
      return options.colourSchemes
        .map(function armOfScheme(colourScheme: 'light' | 'dark',): ArmShape {
          return {
            viewportWidth,
            colourScheme,
            sessionName: `${options.sessionName}-${String(viewportWidth,)}-${colourScheme}`,
          };
        },);
    },);
  /**
   The served build and the arms' browser sessions, ended when this scope ends.
   */
  await using running = await startSweepRun({
    tree: options.tree,
    outDir: options.outDir,
    sessionNames: armShapes.map(function sessionOf(shape: ArmShape,) {
      return shape.sessionName;
    },),
    commandTimeoutMilliseconds: options.commandTimeoutMilliseconds,
  },);
  /**
   How each arm ended. The arms run side by side, each in its own browser session against the one served build, so
   one arm's clears never touch another arm's pages (the owner, 2026-12-06: "Run passes side by side (Recommended)";
   at four CPUs four arms took 45 s and 50 s where one after another took 147 s and 140 s). Every arm settles before
   the report is written or the cleanup closes a browser.
   */
  const outcomes = await Promise.allSettled(armShapes.map(async function runArm(shape: ArmShape,): Promise<CompletedArm> {
    return {
      viewportWidth: shape.viewportWidth,
      colourScheme: shape.colourScheme,
      result: await runSweepArm({
        baseUrl: running.baseUrl,
        pages,
        viewportWidth: shape.viewportWidth,
        colourScheme: shape.colourScheme,
        sessionName: shape.sessionName,
        outputPath: join(
          options.outDir,
          armFileName({
            viewportWidth: shape.viewportWidth,
            colourScheme: shape.colourScheme,
          },),
        ),
        settleMilliseconds: options.settleMilliseconds,
        commandTimeoutMilliseconds: options.commandTimeoutMilliseconds,
        deadlineAtEpochMilliseconds: options.deadlineAtEpochMilliseconds,
      },),
    };
  },),);
  /**
   Every arm's shape and result, which the report is written from.
   */
  const arms: CompletedArm[] = [];
  for (const outcome of outcomes) {
    if (outcome.status === 'rejected') {
      throw new Error(
        'an arm of the sweep failed',
        { cause: outcome.reason, },
      );
    }
    arms.push(outcome.value,);
  }
  await reportAndJudge({
    tree: options.tree,
    outDir: options.outDir,
    baseUrl: running.baseUrl,
    pageCount: pages.length,
    arms,
  },);
}

await sweepBuild(await readSweepOptions({ words: process.argv
  .slice(2,), },),);
