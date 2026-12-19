/**
 Writes the sweep's summary and the report a reader quotes.

 Nothing here starts a process and nothing decides what a finding is
 (`findings-of-a-page-load.ts` does that): it arranges the findings into the report's sections and
 writes both files, so a verdict can be re-read without running the sweep again.

 @module
 */

import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  countOfKind,
  FATAL_KINDS,
  KIND_ORDER,
  type Finding,
  type FindingKind
} from './findings-of-a-page-load.ts';

/**
 One arm as the summary records it.
 */
export type ArmSummary = {
  /**
   Viewport width the arm asked for.
   */
  readonly viewportWidth: number;
  /**
   Colour scheme the arm asked for.
   */
  readonly colourScheme: string;
  /**
   How many pages the arm measured.
   */
  readonly measuredPages: number;
  /**
   Pages its deadline left unmeasured.
   */
  readonly notMeasuredPages: readonly string[];
  /**
   The JSONL file holding its records.
   */
  readonly jsonl: string;
};

/**
 The machine-readable result of one sweep.
 */
export type SweepSummary = {
  /**
   Shape version, so a later reader can tell what it holds.
   */
  readonly schemaVersion: 1;
  /**
   The build tree that was served.
   */
  readonly distDir: string;
  /**
   Where the report and the per-arm records were written.
   */
  readonly outDir: string;
  /**
   Origin the arms opened pages against.
   */
  readonly baseUrl: string;
  /**
   Pages each arm was asked to open.
   */
  readonly pageCount: number;
  /**
   Page loads attempted across the arms.
   */
  readonly loads: number;
  /**
   One entry per arm.
   */
  readonly arms: readonly ArmSummary[];
  /**
   Every finding, fatal and reported only.
   */
  readonly findings: readonly Finding[];
  /**
   How many findings block a publish.
   */
  readonly fatalFindingCount: number;
  /**
   How many findings the report lists without failing on them.
   */
  readonly reportedOnlyFindingCount: number;
};

/**
 How many findings of one kind the report prints before it says how many more there are.

 A navigation link a page repeats appears on every page in both schemes, so one kind can hold
 hundreds of findings; `summary.json` keeps every one of them.
 */
const FINDINGS_PER_SECTION = 25;

/**
 Arranges findings into the report, which lists them under their kind.

 @param findings - Every finding.

 @returns One markdown section per kind that has a finding, most serious kinds first.
 */
function findingsSections({ findings }: { readonly findings: readonly Finding[]; },): string {
  /**
   One section per kind, in the report's order.
   */
  const sections: string[] = [];
  for (const kind of KIND_ORDER) {
    /**
     The findings of this kind.
     */
    const ofKind = findings.filter(function isKind(finding,) {
      return finding.kind === kind;
    },);
    if (ofKind.length === 0) continue;
    /**
     Whether this kind blocks a publish, which the heading says when it does not.
     */
    const fatal = ofKind.some(function isFatal(finding,) {
      return finding.fatal;
    },);
    sections.push(`### ${kind} (${String(ofKind.length,)}${fatal ? '' : ', reported only'})\n`,);
    /**
     The findings of this kind the report prints, which a large kind keeps from drowning it.
     */
    const printed = ofKind.slice(
      0,
      FINDINGS_PER_SECTION,
    );
    /**
     One line per printed finding of this kind.
     */
    const lines = printed.map(function asLine(finding,) {
      return `- \`${finding.page}\` at ${String(finding.viewportWidth,)}px in the `
        + `${finding.colourScheme} scheme: ${finding.detail}`;
    },);
    sections.push(`${lines.join('\n',)}\n`,);
    if (ofKind.length > printed.length) {
      sections.push(
        `- and ${String(ofKind.length - printed.length,)} more of this kind, each in \`summary.json\`\n`,
      );
    }
  }
  return sections.join('\n',);
}

/**
 Writes the report a reader quotes.

 @param summary - The sweep's summary.

 @returns The markdown text of the report.

 @example
 ```ts
 await writeFile('sweep-report/report.md', renderReport({ summary }));
 ```
 */
export function renderReport({ summary }: { readonly summary: SweepSummary; },): string {
  /**
   Every finding that blocks a publish.
   */
  const fatals = summary.findings
    .filter(function isFatal(finding,) {
      return finding.fatal;
    },);
  /**
   One line per arm, naming what it measured.
   */
  const arms = summary.arms
    .map(function asLine(arm,) {
      return `- ${String(arm.viewportWidth,)}px in the ${arm.colourScheme} scheme: `
        + `${String(arm.measuredPages,)} pages measured, `
        + `${String(arm.notMeasuredPages
          .length,)} left unmeasured, records in \`${arm.jsonl}\``;
    },);
  /**
   What the report says before it lists anything.
   */
  const verdict = fatals.length === 0
    ? `Nothing fatal: ${String(summary.loads,)} loads found no overflow, no contrast below what the`
      + ' text needs, no page error, no console error and no failed request to the swept build.'
    : `${String(fatals.length,)} findings block a publish.`;
  return [
    `# Sweep of \`${summary.distDir}\`\n`,
    'Unapproved and non-final. Written by `pants --no-pantsd run //:node -- package/ssg/aquati.cat/sweep/run-the-sweep-over-a-build.ts --dist <dir>`.',
    'Re-read it against the fixed defect list before a publish; a null result counts only from a probe',
    'shown able to fail, which is what `pants --no-pantsd export-codegen //package/ssg/aquati.cat:test.sweep.control` shows.\n',
    '## What was measured\n',
    `- ${String(summary.pageCount,)} pages, at ${String(summary.arms
      .length,)} arms of one width and one `
      + `colour scheme, ${String(summary.loads,)} loads.`,
    `- The tree was served at \`${summary.baseUrl}\` with \`try_files\` and `
      + '`file_server { precompressed }`, the request shape the checked-in site block gives.',
    `- Records, summary and this report were written to \`${summary.outDir}\`.`,
    '- The page list is every `*.html` in the tree except `404.html`: the not-found page is not a page a',
    '  visitor navigates to, and `publish:verify` is what asks for a missing path.',
    '- A text run needs 3.0:1 when it is 24px or larger, or 18.66px or larger in bold, and 4.5:1 otherwise',
    '  (WCAG 1.4.3, read as the survey read it). Each contrast finding prints the ratio it measured and',
    '  the ratio it needs, so a different threshold can be read off the same records.\n',
    '## The arms\n',
    `${arms.join('\n',)}\n`,
    `## ${verdict}\n`,
    findingsSections({ findings: summary.findings, },),
    '## What this report does not claim\n',
    '- Only what a browser load shows: a control a visitor has to click (the search box growing at 320px,',
    '  a quiz marking an answer) is outside it.',
    '- `agent-browser console` shows what a page calls `console`, not what the browser itself reports, so',
    '  a font parse error or a content-security warning is not in the console counts.',
    '- The duplicate-name list approximates the accessibility tree\'s names from `aria-label`,',
    '  `aria-labelledby`, `alt` and text; it does not run the accessibility name computation.',
    '',
  ].join('\n',);
}

/**
 Writes the summary and the report, and names the files it wrote.

 @param summary - The sweep's summary.

 @returns The two paths written, report last.

 @example
 ```ts
 const written = await writeSummary({ summary });
 console.log(written.reportPath);
 ```
 */
export async function writeSummary({ summary }: {
  readonly summary: SweepSummary;
}): Promise<{
  readonly summaryPath: string;
  readonly reportPath: string
}> {
  /**
   The machine-readable result.
   */
  const summaryPath = join(
    summary.outDir,
    'summary.json',
  );
  /**
   The report a reader quotes.
   */
  const reportPath = join(
    summary.outDir,
    'report.md',
  );
  await writeFile(
    summaryPath,
    `${JSON.stringify(
      summary,
      null,
      2,
    )}\n`,
  );
  await writeFile(
    reportPath,
    renderReport({ summary, },),
  );
  return {
    summaryPath,
    reportPath,
  };
}

/**
 Counts findings of each fatal kind, for the line the task prints.

 @param findings - Every finding.

 @returns The kinds that have a fatal finding, each with how many.

 @example
 ```ts
 const counts = fatalKindCounts({ findings });
 ```
 */
export function fatalKindCounts({ findings }: {
  readonly findings: readonly Finding[];
}): ReadonlyMap<FindingKind, number> {
  /**
   One entry per fatal kind that was found.
   */
  const counts = new Map<FindingKind, number>();
  for (const kind of FATAL_KINDS) {
    /**
     How many findings of this kind the sweep holds.
     */
    const count = countOfKind({
      findings,
      kind,
    },);
    if (count > 0) counts.set(
      kind,
      count,
    );
  }
  return counts;
}
