#!/usr/bin/env node
/**
 Ask whether a named commit can be released and make the branch its release publishes from. The release workflow runs
 this from the checkout of the ref it was dispatched on, before it checks out the commit, so a commit cannot skip a check
 by being old. `DRY_RUN` says whether the run is a rehearsal, which gets branches of its own. Run with `--help` for the
 options.
 */
import { existsSync } from 'node:fs';
import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import { resolve } from 'node:path';

import { runCli } from '../src/cli-main.ts';
import {
  dryRunVariable,
  releaseBranchOutput,
  releaseGenerationFile,
} from '../src/constants.ts';
import {
  findCrate,
  loadCrateRegistry,
} from '../src/crate-registry.ts';
import { reportLastChecksForCrate } from '../src/last-checks-runtime.ts';
import { parsePrepareArguments } from '../src/prepare-options.ts';
import {
  assertTagCanBeMade,
  prepareReleaseBranches,
} from '../src/release-branches-prepare.ts';
import {
  assertReleasable,
  readGeneration,
} from '../src/release-guard.ts';
import { findRepositoryRoot } from '../src/repository-root.ts';
import {
  type ProgramCall,
  type ProgramResult,
  spawnProgram,
} from '../src/run-program.ts';
import { prepareUsage } from '../src/usage.ts';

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
 Read a file as text.

 @param path - absolute path

 @returns the file's text
 */
async function readUtf8(path: string): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Run one program call and capture its output.

 @param call - program, arguments and working directory

 @returns the exit status and the captured text
 */
async function run(call: ProgramCall): Promise<ProgramResult> {
  return await spawnProgram({
    ...call,
    capture: true,
  });
}

/**
 Run the command on its arguments.

 @param argv - arguments after the script path

 @returns the exit status
 */
async function execute(argv: readonly string[]): Promise<number> {
  /**
   The registry, read before the arguments so the parse can stay synchronous.
   */
  const registry = await loadCrateRegistry({
    packageDirectory: resolve(
      import.meta.dirname,
      '..',
    ),
    readText: readUtf8,
  });
  /**
   The validated options.
   */
  const options = parsePrepareArguments({
    argv,
    root: findRoot,
    registry: function knownRegistry() {
      return registry;
    },
  });
  /**
   The crate's release checks, whose last finished GitHub runs print before anything is refused or changed.
   */
  const entry = findCrate({
    registry,
    name: options.subject
      .crate,
  });
  await reportLastChecksForCrate({
    root: options.subject
      .root,
    repo: options.subject
      .repo,
    targetCommit: options.commit,
    crateDirectory: entry.crateDirectory,
    checks: entry.releaseChecks ?? [],
    print: console.log,
  });
  /**
   The file that says which generation of the release steps the dispatched ref holds.
   */
  const generationFile = resolve(
    options.subject
      .root,
    releaseGenerationFile,
  );
  await assertReleasable({
    subject: options.subject,
    commit: options.commit,
    branch: options.branch,
    generation: readGeneration(await readUtf8(generationFile)),
    run,
  });
  await assertTagCanBeMade({
    subject: options.subject,
    commit: options.commit,
    run,
    print: console.log,
  });
  /**
   The branch the release publishes from.
   */
  const releaseBranch = await prepareReleaseBranches({
    subject: options.subject,
    commit: options.commit,
    headCommit: options.branch
      .head,
    rehearsal: process.env[dryRunVariable] === 'true',
    run,
    print: console.log,
  });
  await appendFile(
    options.outputFile,
    `${releaseBranchOutput}=${releaseBranch}\n`,
  );
  return 0;
}

process.exitCode = await runCli({
  argv: process.argv
    .slice(2),
  usage: prepareUsage,
  execute,
  print: console.log,
  printError: console.error,
});
