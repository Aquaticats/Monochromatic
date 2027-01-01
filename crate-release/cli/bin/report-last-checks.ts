#!/usr/bin/env node
/**
 Print what the last finished GitHub run of a crate's release checks found red. Read-only: it asks GitHub and git about the repository and changes nothing. The release preparation runs the same report and never stops on it.
 */
import { existsSync, } from 'node:fs';
import { readFile, } from 'node:fs/promises';
import { resolve, } from 'node:path';
import {
  parseArgs,
} from 'node:util';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { runCli, } from '../src/cli-main.ts';
import {
  type CrateRegistry,
  loadCrateRegistry,
} from '../src/crate-registry.ts';
import { CrateReleaseError, } from '../src/error.ts';
import { reportLastChecksForCrate, } from '../src/last-checks-runtime.ts';
import { findRepositoryRoot, } from '../src/repository-root.ts';

/**

 Usage text of the read-only report command.

 */
const reportUsage: string = `Usage: crate-release-report-last-checks --crate <name> [options]

Prints, for each release check the crate's registry entry names, the newest run that counts for the release: its
commit and time, how many commits of the package came after it, and either "nothing red" or the names of its red tests
and stages with the run's link. Cancelled runs, skipped verdict jobs and gone logs are stepped over and counted; a run of
another branch does not count. GitHub not answering is said in one plain line, and the command never fails because of it.
Read-only.

Options:
  --crate <name>        crate name, as releasable-crates.json lists it
  --commit <sha>        target commit whose history counts commits after the check (default: HEAD)
  --repo <owner/name>   repository for gh (default: read from the working directory)
  --root <dir>          repository root (default: the checkout that holds this package)
  --help                print this text
`;

/**
 Read a file as text.

 @param path - absolute path

 @returns the file's text
 */
async function readText(path: string): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Find the repository root from the location of this package.

 @returns the nearest ancestor directory that holds the repository marker
 */
function findRoot(): string {
  return findRepositoryRoot({
    startDirectory: resolve(
      import.meta.dirname,
      '..',
    ),
    exists: existsSync,
  });
}

/**

 The options the report command accepts, as parsed.

 */
type ReportArguments = {
  readonly values: {
    readonly help?: boolean;
    readonly crate?: string;
    readonly repo?: string;
    readonly commit?: string;
    readonly root?: string;
  };
};

/**
 Parse the command line, turning node's parse error into a refusal.

 @param argv - arguments after the script path

 @returns the parsed options
 */
function parseReportArguments(argv: readonly string[]): ReportArguments {
  try {
    return parseArgs({
      args: [...argv],
      options: {
        'crate': { type: 'string' },
        'commit': { type: 'string' },
        'repo': { type: 'string' },
        'root': { type: 'string' },
        'help': { type: 'boolean' },
      },
      allowPositionals: false,
    }) as ReportArguments;
  }
  catch (error) {
    throw new CrateReleaseError(caughtValueText(error));
  }
}

/**
 Run the report command.

 @param argv - arguments after the script path

 @returns zero when the report printed, the usage status when arguments were refused
 */
async function execute(argv: readonly string[]): Promise<number> {
/**
 Parsed options.
 */
  const parsed = parseReportArguments(argv);
/**
 The parsed option values.
 */
  const {
    help,
    crate,
    repo,
    commit,
    root,
  } = parsed.values;
  if (help === true) {
    console.log(reportUsage);
    return 0;
  }
  if ((crate === undefined) || (crate.trim() === ''))
    throw new CrateReleaseError('--crate <name> is required.');
/**
 The registry this package ships.
 */
  const registry: CrateRegistry = await loadCrateRegistry({
    packageDirectory: resolve(
      import.meta.dirname,
      '..',
    ),
    readText,
  });
/**
 The crate's registry entry.
 */
  const entry = registry.get(crate);
  if (entry === undefined)
    throw new CrateReleaseError(`No releasable crate is named ${JSON.stringify(crate)}.`);
  await reportLastChecksForCrate({
    root: resolve(root ?? findRoot()),
    ...(repo === undefined ? {} : { repo }),
    ...(commit === undefined ? {} : { targetCommit: commit }),
    crateDirectory: entry.crateDirectory,
    checks: entry.releaseChecks ?? [],
    print: console.log,
  });
  return 0;
}

process.exitCode = await runCli({
  argv: process.argv
    .slice(2),
  usage: reportUsage,
  execute,
  print: console.log,
  printError: console.error,
});
