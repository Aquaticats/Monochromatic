/**
 The library surface of the commands that read what is going on: the processes whose command line holds a text, the running
 units whose worktree a removal or a merge took away, and the final report of each agent's newest finished run. Kept in a file of
 its own so this list stays within the line budget a file is allowed. `SUMMARY_FILE_NAME` stays out of this list because
 `index-of-runs-a-start-reads-after.ts` exports it, and two star exports of one name would be ambiguous.

 @module
 */

/**
 The commands that read what is going on: the processes whose command line holds a text, the running units whose worktree a
 removal or a merge took away, and the final report of each agent's newest finished run.
 */
export {
  COMMAND_LINE_CHARACTERS,
  type CommandLineMatch,
  commandHolds,
  matchLineOf,
  processesWhoseCommandLineHolds,
} from './processes-whose-command-line-holds-text.ts';
export {
  type UnitWithoutItsWorktree,
  countLineOf,
  goneLineOf,
  serviceUnitsIn,
  unitsWhoseWorktreeIsGone,
} from './units-whose-worktree-is-gone.ts';
export {
  NO_FINISHED_RUN_OF_THAT_NAME,
  type AttemptOfARun,
  attemptsOfARun,
  entriesOrNothingIn,
  isThere,
  newestFinishedRunOf,
} from './newest-finished-run-of-a-name.ts';
export {
  REPORT_LINES,
  REPORT_MORE_LINES_SUFFIX,
  REPORT_WIDTH,
  type SummaryOfARun,
  noFinishedRunLineOf,
  reportLinesIn,
  reportLinesOf,
  summaryIn,
} from './report-of-a-run.ts';
