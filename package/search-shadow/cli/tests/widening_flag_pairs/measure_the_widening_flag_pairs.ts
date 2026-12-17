#!/usr/bin/env node
/**
 Measures what the real ripgrep walks for every widening flag of its own help, for each flag alone and for every
 ordered pair of them, and writes the result to `table.json` beside this file.
 The crate's test `src/widening_flag_pair_tests.rs` reads that table and holds the walk reader against it.

 One row is one `rg --files` run over this generator's own fixture.
 The fixture hides exactly one file per place ripgrep reads ignore rules from, and one hidden file, so the names
 the run prints say which of those places was in force:
 nothing else can hide a marked file, and every marked file's name is the mark's own.

 Usage: `node measure_the_widening_flag_pairs.ts [path to the real ripgrep]`.
 Without an argument the first `rg` on `PATH` is measured, and a `search-shadow` link on `PATH` is refused,
 because a measurement of the shadow is not a measurement of ripgrep.
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  ALWAYS_LISTED_FILE,
  CONFIGURATION_WORDS,
  FILES_SOURCE_FLAGS,
  LISTS_FILES,
  MARKS,
  NAMES_A_RULE_FILE,
  type Row,
  type RowWords,
  WIDENING_FLAGS,
} from './widening_flag_pairs.data.ts';
import {
  buildFixture,
  printedMarksOf,
  rowsToMeasure,
  type FixturePaths,
} from './widening_flag_pairs.fixture.ts';
import {
  checkHelp,
  measureVersion,
  resolveRipgrep,
  runRipgrep,
  type VersionInfo,
} from './widening_flag_pairs.ripgrep.ts';

/**
 Folder under the script's own directory where the fixture is made.
 */
const SCRATCH_BASE = join(
  import.meta.dirname,
  'node_modules',
  '.monochromatic',
);

/**
 Prefix of the temporary fixture folder inside the scratch base.
 */
const SCRATCH_PREFIX = 'search-shadow-widening-flags-';

/**
 Environment both arms start with.
 */
const BASE_ENVIRONMENT = { PATH: '/usr/bin:/bin', };

/**
 Fixture marker replacing the fixture root in output rows.
 */
const FIXTURE_PLACEHOLDER = '<fixture>';

/**
 The ripgrep program to measure.
 */
const ripgrep: string = await resolveRipgrep();

/**
 Version lines of the measured ripgrep.
 */
const version: VersionInfo = await measureVersion({ ripgrep, },);

await checkHelp({ ripgrep, },);

await mkdir(
  SCRATCH_BASE,
  { recursive: true, },
);

/**
 Temporary folder holding this run's fixture.
 */
const root: string = await mkdtemp(join(
  SCRATCH_BASE,
  SCRATCH_PREFIX,
),);

try {
  /**
   Fixture paths the runs use.
   */
  const fixture: FixturePaths = await buildFixture({ root, },);
  /**
   Environment of one run, with the fixture home and no configuration file.
   */
  const baseEnvironment: NodeJS.ProcessEnv = {
    ...BASE_ENVIRONMENT,
    HOME: fixture.home,
  };
  /**
   One measured row per ripgrep run.
   */
  const rows: Row[] = [];
  /**
   Counts of walked and refused rows.
   */
  const counter = {
    walked: 0,
    refused: 0,
  };
  for (const row of rowsToMeasure({ ruleFile: fixture.ignoreRules, },)) {
    /**
     Environment this row runs with.
     */
    const environment: NodeJS.ProcessEnv = (row.configurationWords === undefined)
      ? baseEnvironment
      : {
        ...baseEnvironment,
        RIPGREP_CONFIG_PATH: fixture.configurationFile,
      };
    // The configuration words are never put on the command line: ripgrep reads them from the file itself, in front of
    // the row's own words, and that order is what the configuration arm measures.
    /**
     Answer of this row's ripgrep run.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one ripgrep run at a time keeps the measured table in row order
    const run = await runRipgrep({
      ripgrep,
      words: row.arguments,
      options: {
        workingDirectory: fixture.repository,
        environment,
      },
    },);
    /**
     Raw arguments of this row.
     */
    const rawArguments: readonly string[] = row.arguments;
    /**
     Arguments printed in this row, fixture root replaced by its marker.
     */
    const printedArguments: readonly string[] = rawArguments.map(
      function fixtureWord(word: string,): string {
        return word.replaceAll(
          root,
          FIXTURE_PLACEHOLDER,
        );
      },
    );
    /**
     Refused row's first error line, absent when the row walked.
     */
    const error = (run.status === 0)
      ? undefined
      : run.stderr
        .trim()
        .split('\n',)[0]
        ?? '';
    /**
     Output row for this run.
     */
    const measured: Row = {
      arguments: printedArguments,
      ...(row.configurationWords === undefined
        ? {}
        : { configurationWords: row.configurationWords, }),
      exitCode: run.status,
      printedMarks: printedMarksOf({
        stdout: run.stdout,
        marks: MARKS,
      },),
      ...((error === undefined) ? {} : { error, }),
    };
    if (run.status === 0) {
      counter.walked += 1;
    }
    else {
      counter.refused += 1;
    }
    rows.push(measured,);
  }
  /**
   Rows as the table JSON prints them, with a refused row's error key last.
   */
  const outputRows: Record<string, unknown>[] = rows.map(function outputRow(row: Row,): Record<string, unknown> {
    return {
      arguments: row.arguments,
      configurationWords: row.configurationWords ?? null,
      exitCode: row.exitCode,
      printedMarks: row.printedMarks,
      ...(row.error === undefined ? {} : { error: row.error, }),
    };
  },);
  /**
   Timestamp before the millisecond trim.
   */
  const timestamp: string = new Date().toISOString();
  /**
   Table timestamp with seconds precision.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed ISO timestamp millisecond suffix; one anchored linear match
  const measuredAt: string = timestamp.replace(
    /\.\d{3}Z$/u,
    'Z',
  );
  /**
   Table object this generator writes.
   */
  const table = {
    what: 'What the real ripgrep walked for every widening flag of its own help, alone and in every ordered pair.',
    measuredVersion: version.version,
    measuredRevision: version.revision ?? null,
    measuredVersionLine: version.versionText,
    measuredProgram: ripgrep,
    measuredAt,
    generator: 'package/search-shadow/cli/tests/widening_flag_pairs/measure_the_widening_flag_pairs.ts',
    measuredCommand: 'node package/search-shadow/cli/tests/widening_flag_pairs/measure_the_widening_flag_pairs.ts <path to the real rg>',
    fixture: {
      what: 'One repository root, its parent folder, and a home directory, each holding one rule file that names one marked file.',
      note: '<fixture> stands for the fixture folder the runs used; the walk reader never reads the value of --ignore-file.',
      alwaysListedFile: ALWAYS_LISTED_FILE,
      listsFiles: LISTS_FILES,
      namesARuleFile: [
        NAMES_A_RULE_FILE,
        '<fixture>/ignore-rules.txt',
      ],
      filesSourceFlags: [...FILES_SOURCE_FLAGS,],
      configurationWords: CONFIGURATION_WORDS,
    },
    marks: MARKS,
    wideningFlags: [...WIDENING_FLAGS,],
    refusedRowCount: counter.refused,
    rowCount: rows.length,
    rows: outputRows,
  };
  await writeFile(
    join(
      import.meta.dirname,
      'table.json',
    ),
    `${JSON.stringify(
      table,
      null,
      2,
    )}\n`,
  );
  process.stdout
    .write(`measured ripgrep ${version.version} at ${ripgrep}: ${rows.length} rows, ${counter.walked} walked and ${counter.refused} refused before any walk\n`,);
}
catch (error) {
  await rm(
    root,
    {
      recursive: true,
      force: true,
    },
  );
  throw error;
}

await rm(
  root,
  {
    recursive: true,
    force: true,
  },
);
