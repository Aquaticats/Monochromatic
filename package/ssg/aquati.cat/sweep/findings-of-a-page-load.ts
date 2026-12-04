/**
 Decides what one sweep found, from the page records the arm driver kept.

 Nothing here starts a process: it reads the records of one arm and says which of them are
 findings, and which of those findings block a publish.

 The rules this file applies:

 - horizontal overflow at the asked width is a finding;
 - a text run whose contrast falls below what its font size needs is a finding, where a run of 24
   px or more, or 18.66 px or more in bold, needs 3.0:1 and every other run needs 4.5:1, which is
   the survey's own reading of WCAG 1.4.3 and what its `lowContrast` records carry in `needed`;
 - an image the browser could not decode is a finding, because a file whose bytes no decoder reads
   (a Git LFS pointer, as the publish of 2026-12-04 served for every image) answers 200 and logs
   nothing, so no other rule here sees it;
 - an uncaught page error, a console message logged at `error`, and a request to the swept build
   that answered neither 2xx nor 3xx are findings;
 - a page whose viewport width or colour scheme is not the arm's is a finding, because the load
   then measured something other than what the arm asked for;
 - a name more than one element carries is reported and is not fatal: the design's failure list
   for the sweep job names console errors, overflow, contrast and failed internal requests, and a
   navigation link a page repeats in its header and its footer is ordinary.

 @module
 */

import type {
  LowContrastReading,
  PageMetrics,
} from './page-metrics.ts';
import type {
  PageRecord,
  SweepArmResult,
} from './sweep.ts';

/**
 What a finding is about.
 */
export type FindingKind =
  | 'page-left-unmeasured'
    | 'navigation'
    | 'probe'
    | 'viewport-mismatch'
    | 'scheme-mismatch'
    | 'overflow'
    | 'contrast'
    | 'broken-image'
    | 'page-error'
    | 'console-error'
    | 'internal-request'
    | 'duplicate-name';

/**
 One thing the sweep found, with the arm it was found in.
 */
export type Finding = {
  /**
   What kind of thing it is.
   */
  readonly kind: FindingKind;
  /**
   Whether it blocks a publish.
   */
  readonly fatal: boolean;
  /**
   Page path it was found on, empty for a page the arm never reached.
   */
  readonly page: string;
  /**
   Viewport width of the arm, 0 for a page no arm reached.
   */
  readonly viewportWidth: number;
  /**
   Colour scheme of the arm, empty for a page no arm reached.
   */
  readonly colourScheme: string;
  /**
   One line naming the measurement and what it means, which is what the report prints.
   */
  readonly detail: string;
};

/**
 Every kind a finding can carry, most serious first, which is also the report's order.
 */
export const KIND_ORDER: readonly FindingKind[] = [
  'page-left-unmeasured',
  'navigation',
  'probe',
  'viewport-mismatch',
  'scheme-mismatch',
  'overflow',
  'contrast',
  'broken-image',
  'page-error',
  'console-error',
  'internal-request',
  'duplicate-name',
];

/**
 The kinds that block a publish, under the design's own failure list for the sweep job.
 */
export const FATAL_KINDS: ReadonlySet<FindingKind> = new Set<FindingKind>([
  'page-left-unmeasured',
  'navigation',
  'probe',
  'viewport-mismatch',
  'scheme-mismatch',
  'overflow',
  'contrast',
  'broken-image',
  'page-error',
  'console-error',
  'internal-request',
],);

/**
 Marks a request that never answered, which no status number can stand for.
 */
const ABSENT_STATUS: unique symbol = Symbol('sweep request that never answered',);

/**
 The lowest status a served request answers with, which opens the 2xx class of RFC 9110 section 15.
 */
const FIRST_SUCCESS_STATUS = 200;

/**
 The lowest status that opens a class no served request answers with: 4xx and 5xx are failures.
 */
const FIRST_FAILED_STATUS = 400;

/**
 How many offenders one overflow finding names.
 */
const OFFENDERS_PER_FINDING = 4;

/**
 Whether a status is the answer of a request that was served.

 @param status - Response status, or the marker of a request that never answered.

 @returns Whether the request answered 2xx or 3xx.
 */
function servedStatus({ status, }: { readonly status: number | typeof ABSENT_STATUS; },): boolean {
  if (status === ABSENT_STATUS) return false;
  return (status >= FIRST_SUCCESS_STATUS) && (status < FIRST_FAILED_STATUS);
}

/**
 Names one low-contrast run for the report.

 @param reading - The run's measurement.

 @returns One line with the ratio, what it needs, the colours and the text.
 */
function contrastDetail({ reading, }: { readonly reading: LowContrastReading; },): string {
  return `contrast ${String(reading.ratio,)}:1 where ${String(reading.needed,)}:1 is needed, `
    + `${reading.colour} on ${reading.background}, ${String(reading.fontSizePx,)}px`
    + `${reading.bold ? ' bold' : ''}, text \`${reading.text}\``;
}

/**
 Names the elements that run past the viewport, which is what a reader has to fix.

 @param metrics - The page's measurement.

 @returns One line naming the overflow and up to four offenders.
 */
function overflowDetail({ metrics, }: { readonly metrics: PageMetrics; },): string {
  /**
   One line per listed offender.
   */
  const offenders = metrics.overflowOffenders
    .map(function asOffender(offender,) {
      return `${offender.tag}${offender.className === '' ? '' : `.${offender.className}`} `
        + `[${String(offender.left,)}..${String(offender.right,)}] \`${offender.text}\``;
    },);
  /**
   The first offenders, which the report prints.
   */
  const shown = offenders.slice(
    0,
    OFFENDERS_PER_FINDING,
  )
    .join('; ',);
  if (offenders.length === 0) {
    return `${String(metrics.overflowPx,)}px past a ${String(metrics.viewportWidth,)}px viewport, `
      + 'and no single element\'s box runs past it: the page\'s own scroll width does';
  }
  return `${String(metrics.overflowPx,)}px past a ${String(metrics.viewportWidth,)}px viewport: ${shown}`;
}

/**
 Collects what one page record shows.

 @param record - The page's record.
 
 @param baseUrl - The origin the sweep served, which decides which requests were internal.

 @returns Every finding the record holds, fatal and reported only.
 */
function findingsOfRecord({
  record,
  baseUrl
}: {
  readonly record: PageRecord;
  readonly baseUrl: string;
}): readonly Finding[] {
  /**
   Every finding this record holds.
   */
  const findings: Finding[] = [];
  /**
   The arm and page every finding of this record quotes.
   */
  const shared = {
    page: record.page,
    viewportWidth: record.viewportWidth,
    colourScheme: record.colourScheme,
  };
  if (!record.navigationOk) {
    findings.push({
      ...shared,
      kind: 'navigation',
      fatal: true,
      detail: `the page did not load: ${record.navigationDetail}`,
    },);
  }
  if (record.measurement
    .status
    === 'unreadable') {
    findings.push({
      ...shared,
      kind: 'probe',
      fatal: true,
      detail: `the probe answered nothing: ${record.measurement
        .detail}`,
    },);
  }
  else {
    /**
     What the probe measured on this page.
     */
    const { metrics, } = record.measurement;
    if (metrics.viewportWidth !== record.viewportWidth) {
      findings.push({
        ...shared,
        kind: 'viewport-mismatch',
        fatal: true,
        detail: `the page reports ${String(metrics.viewportWidth,)}px where the arm asked for `
          + `${String(record.viewportWidth,)}px`,
      },);
    }
    if (metrics.colourScheme !== record.colourScheme) {
      findings.push({
        ...shared,
        kind: 'scheme-mismatch',
        fatal: true,
        detail: `the page reports the ${metrics.colourScheme} scheme where the arm asked for ${
           record.colourScheme}`,
      },);
    }
    if (metrics.overflowPx > 0) {
      findings.push({
        ...shared,
        kind: 'overflow',
        fatal: true,
        detail: overflowDetail({ metrics, },),
      },);
    }
    for (const reading of metrics.lowContrast) {
      findings.push({
        ...shared,
        kind: 'contrast',
        fatal: true,
        detail: contrastDetail({ reading, },),
      },);
    }
    for (const image of metrics.brokenImages) {
      findings.push({
        ...shared,
        kind: 'broken-image',
        fatal: true,
        detail: `image \`${image.source}\` did not decode (${image.reason}), so a visitor sees its `
          + `alternative text \`${image.alternative}\` in its place`,
      },);
    }
    for (const duplicate of metrics.duplicateNames) {
      findings.push({
        ...shared,
        kind: 'duplicate-name',
        fatal: false,
        detail: `\`${duplicate.name}\` is carried by ${String(duplicate.count,)} elements: ${
           duplicate.elements
             .join(', ')}`,
      },);
    }
  }
  for (const error of record.pageErrors) {
    findings.push({
      ...shared,
      kind: 'page-error',
      fatal: true,
      detail: `uncaught page error: ${error}`,
    },);
  }
  for (const message of record.consoleMessages) {
    if (message.level !== 'error') continue;
    findings.push({
      ...shared,
      kind: 'console-error',
      fatal: true,
      detail: `console.error: ${message.text}`,
    },);
  }
  for (const request of record.trackedRequests) {
    if (!request.url
      .startsWith(baseUrl,)) continue;
    /**
     The status the request ended on, or the marker of one that never answered.
     */
    const status = request.status ?? ABSENT_STATUS;
    if (servedStatus({ status, },)) continue;
    findings.push({
      ...shared,
      kind: 'internal-request',
      fatal: true,
      detail: `${request.method} ${request.url} answered `
        + `${status === ABSENT_STATUS ? 'nothing' : String(status,)} (${request.resourceType})`,
    },);
  }
  return findings;
}

/**
 Collects what every record of one arm shows, and the pages its deadline left unmeasured.

 @param arm - The arm's result.
 
 @param baseUrl - The origin the sweep served.

 @returns Every finding the arm holds.

 @example
 ```ts
 const findings = findingsOfArm({ arm, baseUrl: 'http://127.0.0.1:4477' });
 ```
 */
export function findingsOfArm({
  arm,
  baseUrl
}: {
  readonly arm: SweepArmResult;
  readonly baseUrl: string;
}): readonly Finding[] {
  /**
   Every finding this arm holds.
   */
  const findings: Finding[] = [];
  for (const record of arm.records) {
    findings.push(...findingsOfRecord({
      record,
      baseUrl,
    },),);
  }
  for (const page of arm.notMeasuredPages) {
    findings.push({
      kind: 'page-left-unmeasured',
      fatal: true,
      page,
      viewportWidth: 0,
      colourScheme: '',
      detail: 'the arm reached its deadline before this page',
    },);
  }
  return findings;
}

/**
 Counts findings of one kind.

 @param findings - Every finding.
 
 @param kind - The kind to count.

 @returns How many findings carry that kind.

 @example
 ```ts
 expect(countOfKind({ findings, kind: 'overflow' })).toBe(2);
 ```
 */
export function countOfKind({
  findings,
  kind
}: {
  readonly findings: readonly Finding[];
  readonly kind: FindingKind;
}): number {
  return findings.filter(function isKind(finding,) {
    return finding.kind === kind;
  },)
    .length;
}
