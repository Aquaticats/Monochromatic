/**
 Settles a landed branch's issues once every check is green: closes each issue of `close` as completed with its note, and
 comments on each issue of `note`. A red landing settles nothing.

 @module
 */

import { GH_CALL_TIMEOUT_MILLISECONDS, } from './landing-constants.ts';
import {
  type Report,
  timedLineOf,
} from './landing-report.ts';
import type { RunCommand, } from './run-command.ts';

/**
 Closes and comments on the issues a landing names, answering every `gh` call that failed.

 @param close - issues to close as completed, by number, with their comment text

 @param note - issues to comment on, by number, with their comment text

 @param repository - the GitHub repository, as `owner/name`

 @param checkoutFolder - the folder the `gh` calls run in

 @param run - how a command is run

 @param report - where the lines go

 @returns the `gh` calls that failed, empty when every one exited zero

 @example
 ```ts
 const failed = await settleIssuesOfALanding({ close: {}, note: {}, repository: 'owner/name', checkoutFolder: '/repo', run, report, });
 ```
 */
export async function settleIssuesOfALanding({
  close,
  note,
  repository,
  checkoutFolder,
  run,
  report,
}: {
  readonly close: Readonly<Record<string, string>>;
  readonly note: Readonly<Record<string, string>>;
  readonly repository: string;
  readonly checkoutFolder: string;
  readonly run: RunCommand;
  readonly report: Report;
},): Promise<readonly string[]> {
  /**
   The `gh` calls that did not exit zero, each naming the action and issue.
   */
  const failures: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- issues are settled one at a time so each line names its own result and the
     session's next comment cannot overtake the last. See doc/lint/sequential-awaits.md. */
  for (const [number, text,] of Object.entries(close,)) {
    /**
     What `gh issue close` answered.
     */
    const closed = await run({
      command: 'gh',
      words: [
        'issue',
        'close',
        number,
        '--repo',
        repository,
        '--reason',
        'completed',
        '--comment',
        text,
      ],
      folder: checkoutFolder,
      timeoutMilliseconds: GH_CALL_TIMEOUT_MILLISECONDS,
    },);
    report(`${timedLineOf({ line: `close ${number} exit ${String(closed.status,)}`, },)}\n`,);
    if (closed.status !== 0) {
      failures.push(`close ${number} exit ${String(closed.status,)}`,);
    }
  }
  for (const [number, text,] of Object.entries(note,)) {
    /**
     What `gh issue comment` answered.
     */
    const commented = await run({
      command: 'gh',
      words: [
        'issue',
        'comment',
        number,
        '--repo',
        repository,
        '--body',
        text,
      ],
      folder: checkoutFolder,
      timeoutMilliseconds: GH_CALL_TIMEOUT_MILLISECONDS,
    },);
    report(`${timedLineOf({ line: `note ${number} exit ${String(commented.status,)}`, },)}\n`,);
    if (commented.status !== 0) {
      failures.push(`note ${number} exit ${String(commented.status,)}`,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return failures;
}
