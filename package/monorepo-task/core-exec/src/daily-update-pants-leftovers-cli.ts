#!/usr/bin/env node

/**
 Runs the daily update's old Pants leftover cleanup alone, with `--dry-run` to only name what is old enough to go.

 @module
 */

import {
  parseArgs,
} from 'node:util';

import {
  pantsLeftoversSummary,
  removeOldPantsLeftovers,
} from './daily-update-pants-leftovers.ts';

/**
 Runs the command line.

 @param argv - command-line arguments after the program name

 @returns the process exit code: 0 when every selected path was removed or the run was a dry run, 1 on a failure

 @example
 ```ts
 process.exitCode = await main(process.argv.slice(2,),);
 ```
 */
async function main(argv: readonly string[],): Promise<number> {
  /**
   Parsed command-line values.
   */
  const { values, } = parseArgs({
    args: [...argv,],
    options: {
      repository: { type: 'string', },
      'dry-run': {
        type: 'boolean',
        default: false,
      },
    },
    strict: true,
  },);
  /**
   What the cleanup did.
   */
  const report = await removeOldPantsLeftovers({
    repository: values.repository ?? process.cwd(),
    dryRun: values['dry-run'],
  },);
  /**
   The summary line the command prints.
   */
  const summary = `${pantsLeftoversSummary(report)}\n`;
  process.stdout
    .write(summary,);
  for (const failure of report.failures) {
    /**
     One failure line the command prints.
     */
    const line = `Pants leftovers: ${failure}\n`;
    process.stderr
      .write(line,);
  }
  return (report.failures
    .length
    === 0) ? 0 : 1;
}

if (import.meta.main) {
  /**
   Parsed command-line arguments.
   */
  const args = process.argv
    .slice(2,);
  process.exitCode = await main(args,);
}
