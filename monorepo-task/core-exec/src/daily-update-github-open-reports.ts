/**
 Closes the daily update's open report issues whose package and check the newest GitHub record passes.

 Only an issue that carries the update's own report marker is closed, and only for the check that marker names. A marker
 that names no check the update reads, or no newer record, leaves the issue open for a person.

 @module
 */

import type {
  CheckEffects,
  GithubCheckId,
} from './daily-update-package-check-types.ts';
import type { PushCheckRun, } from './daily-update-github-checks.ts';
import {
  type NewestRecord,
  newestRecordOf,
  passesPackage,
  type RecordsOfRun,
} from './daily-update-github-newest-record.ts';
import {
  askGh,
  failureReason,
  type OpenReport,
  type OpenReportsRead,
} from './daily-update-issue-publish.ts';
import {
  type ReportMarker,
  reportMarkerOf,
} from './daily-update-report-marker.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';

/**
 An open report issue the update found a passing record for.
 */
export type PassingReport = {
  /**
   The issue number.
   */
  readonly number: number;
  /**
   What its marker names.
   */
  readonly marker: ReportMarker;
  /**
   The run whose record passed it.
   */
  readonly run: PushCheckRun;
};

/**
 The comment added before an issue is closed, naming the run whose record passes the check.

 @param check - the check the marker names

 @param package - the package the marker names

 @param run - the run whose record passes it

 @returns the comment text

 @example
 ```ts
 const comment = passingComment({ check: 'rust-lint', package: 'package/a/b', run, },);
 ```
 */
export function passingComment({
  check,
  package: packageDirectory,
  run,
}: {
  readonly check: GithubCheckId;
  readonly package: string;
  readonly run: PushCheckRun;
},): string {
  return [
    `The newest finished run with a record of \`${check}\` passes \`${packageDirectory}\`: run ${String(run.id,)} at \`${run.headSha}\`.`,
    '',
    'This report is closed as no longer red.',
  ].join('\n',);
}

/**
 Finds the open reports whose package and check the newest record passes.

 @param open - the open reports

 @param runs - the push runs, newest first

 @param recordsOf - reads one run's records

 @param problems - where read failures are told to the owner

 @returns the passing reports, in the order the open reports came

 @example
 ```ts
 const passing = await passingReports({ open: { reports: [], problem: '' }, runs: [], recordsOf, problems: [], },);
 ```
 */
async function passingReports({
  open,
  runs,
  recordsOf,
  problems,
}: {
  readonly open: OpenReportsRead;
  readonly runs: readonly PushCheckRun[];
  readonly recordsOf: RecordsOfRun;
  readonly problems: string[];
},): Promise<readonly PassingReport[]> {
  /**
   The newest record of each check named by an open report, asked once per check.
   */
  const newest = new Map<GithubCheckId, NewestRecord>();
  /**
   The issues whose record passes them.
   */
  const passing: PassingReport[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one check at a time, and the reads are cached per check. */
  for (const report of open.reports) {
    /**
     What the issue's own marker names.
     */
    const markerRead = reportMarkerOf(report.body,);
    if (!markerRead.present)
      continue;
    /**
     The package and check the issue's own marker names.
     */
    const marker = markerRead.value;
    if (!newest.has(marker.check,)) {
      /**
       The newest record of the marker's check.
       */
      const found = await newestRecordOf({
        check: marker.check,
        runs,
        recordsOf,
        problems,
      },);
      newest.set(
        marker.check,
        found,
      );
    }
    /**
     The newest record of the marker's check.
     */
    const record = newest.get(marker.check,);
    if (record === undefined)
      continue;
    if (
      (record.kind === 'record')
        && passesPackage({
          newest: record,
          package: marker.package,
        },)
    ) {
      passing.push({
        number: report.number,
        marker,
        run: record.run,
      },);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return passing;
}

/**
 Comments on each passing report and closes it, and logs what became of each.

 @param effects - the outside world of the update, for the journal

 @param checkEffects - the outside world of the checks, for `gh`

 @param open - the open reports

 @param runs - the push runs, newest first

 @param recordsOf - reads one run's records

 @param problems - where read failures are told to the owner

 @returns the issue numbers that were closed

 @example
 ```ts
 const closed = await closePassingReports({ effects, checkEffects, open, runs, recordsOf, problems: [], },);
 ```
 */
export async function closePassingReports({
  effects,
  checkEffects,
  open,
  runs,
  recordsOf,
  problems,
}: {
  readonly effects: DailyUpdateEffects;
  readonly checkEffects: CheckEffects;
  readonly open: OpenReportsRead;
  readonly runs: readonly PushCheckRun[];
  readonly recordsOf: RecordsOfRun;
  readonly problems: string[];
},): Promise<readonly number[]> {
  if (open.problem !== '')
    return [];
  /**
   The passing reports.
   */
  const passing = await passingReports({
    open,
    runs,
    recordsOf,
    problems,
  },);
  /**
   The issues closed.
   */
  const closed: number[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one issue at a time. */
  for (const one of passing) {
    /**
     The issue number, marker and passing run this report carries.
     */
    const {
      marker,
      number,
      run,
    } = one;
    /**
     The comment call.
     */
    const comment = {
      args: [
        'issue',
        'comment',
        String(number,),
        '--body-file',
        '-',
      ],
      stdin: passingComment({
        check: marker.check,
        package: marker.package,
        run,
      },),
    };
    /**
     What `gh` answered to the comment.
     */
    const commented = await askGh({
      gh: checkEffects.gh,
      request: comment,
    },);
    if (commented.exitCode !== 0) {
      problems.push(`The passing report #${String(number,)} could not be commented on: ${failureReason({
        request: comment,
        answer: commented,
      },)}`,);
      continue;
    }
    /**
     The close call.
     */
    const close = {
      args: [
        'issue',
        'close',
        String(number,),
      ],
      stdin: '',
    };
    /**
     What `gh` answered to the close.
     */
    const didClose = await askGh({
      gh: checkEffects.gh,
      request: close,
    },);
    if (didClose.exitCode !== 0) {
      problems.push(`The passing report #${String(number,)} could not be closed: ${failureReason({
        request: close,
        answer: didClose,
      },)}`,);
      continue;
    }
    closed.push(number,);
    effects.log(`closed report #${String(number,)} for ${marker.package} (${marker.check}): run ${String(run.id,)} passes it`,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return closed;
}

/**
 The open reports the closing step did not close, for the publishing step that runs after it.

 @param reports - the open reports as listed

 @param closed - the issue numbers closed

 @returns the reports still open

 @example
 ```ts
 const remaining = openAfterClosing({ reports, closed: [7], });
 ```
 */
export function openAfterClosing({
  reports,
  closed,
}: {
  readonly reports: readonly OpenReport[];
  readonly closed: readonly number[];
},): readonly OpenReport[] {
  return reports.filter(function staysOpen(report: OpenReport,): boolean {
    return !closed.includes(report.number,);
  },);
}
