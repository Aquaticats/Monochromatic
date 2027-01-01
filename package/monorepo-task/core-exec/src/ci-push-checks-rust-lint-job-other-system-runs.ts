/**
 Running the Clippy runs the Rust lint job makes for one crate's code that Linux does not compile, and judging them: the
 line each system is told by, cargo run in the crate's folder, and what a failed run leaves to report.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { join, } from 'node:path';

import {
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import {
  findingsOfOutput,
  problemOfRun,
} from './ci-push-checks-rust-lint-job-findings.ts';
import type { OtherSystemLint, } from './ci-push-checks-rust-lint-job-other-systems.ts';
import { CARGO_PROGRAM, } from './cargo-fetch-locked-package.ts';

/**
 What Cargo prints when a dependency's build script did not end well, which is how a dependency that compiles C fails for
 a system the machine has no C compiler for.
 */
const BUILD_SCRIPT_FAILED = 'failed to run custom build command';

/**
 Runs cargo in one crate's folder.
 */
export type CrateCargoRunner = (request: {
  readonly folder: string;
  readonly cwd: string;
  readonly args: readonly string[];
  readonly limitMilliseconds?: number;
  readonly write?: (text: string,) => void;
},) => Promise<PackageTestRun>;

/**
 What the runs for one crate left.
 */
export type OtherSystemRuns = {
  /**
   Why the crate is red, one line a run that did not pass.
   */
  readonly problems: readonly string[];
  /**
   The command lines of those runs, which a person runs again to see them.
   */
  readonly failedCommands: readonly string[];
  /**
   The findings they printed.
   */
  readonly findings: readonly string[];
};

/**
 Runs cargo in one crate's folder under the package tests check's bound on time and on the length of a printed line.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param args - cargo's arguments

 @param limitMilliseconds - how long it may take

 @param write - where its output goes, defaulting to standard output

 @returns cargo's status and output

 @example
 ```ts
 await runCrateCargo({ folder: 'package/a/b', cwd: process.cwd(), args: ['clippy'] });
 ```
 */
export async function runCrateCargo({
  folder,
  cwd,
  args,
  limitMilliseconds,
  write,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly args: readonly string[];
  readonly limitMilliseconds?: number;
  readonly write?: (text: string,) => void;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: CARGO_PROGRAM,
    args,
    cwd: join(
      cwd,
      folder,
    ),
    ...(limitMilliseconds === undefined ? {} : { limitMilliseconds, }),
    ...(write === undefined ? {} : { write, }),
  },);
}

/**
 Makes the runs planned for one crate, one after another because they share its build folder, and prints what is done
 about each system, a system left to the crate's own target or to an entry of the list included.

 @param folder - the crate folder

 @param cwd - the checkout root

 @param lints - what the job does about each system the crate has its own code for

 @param runCargo - runs cargo in a crate

 @param print - where the step's lines go

 @param limitMilliseconds - how long one run may take, or left out for no limit of its own

 @returns what did not pass

 @example
 ```ts
 await runOtherSystemLints({ folder: 'package/a/b', cwd: process.cwd(), lints: [], runCargo, print: say });
 ```
 */
export async function runOtherSystemLints({
  folder,
  cwd,
  lints,
  runCargo,
  print,
  limitMilliseconds,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly lints: readonly OtherSystemLint[];
  readonly runCargo: CrateCargoRunner;
  readonly print: (line: string,) => void;
  readonly limitMilliseconds?: number;
},): Promise<OtherSystemRuns> {
  /**
   Why the crate is red.
   */
  const problems: string[] = [];
  /**
   The command lines of the runs that did not pass.
   */
  const failedCommands: string[] = [];
  /**
   The findings the runs printed.
   */
  const findings: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the runs of a crate share its build folder, so they run in order. */
  for (const lint of lints) {
    /**
     The system the line is about.
     */
    const {
      system,
      place,
      reach,
    } = lint;
    /**
     The code that shows the crate has some for the system, when its sources hold one.
     */
    const code = place === undefined
      ? ''
      : `code that ${system.triple} compiles and Linux does not (${place.path}:${String(place.line,)} ${place.predicate})`;
    /**
     The crate folders of the way, when a released program reaches the crate.
     */
    const wayParts = reach === undefined ? [] : reach.way;
    /**
     The way from the released program to the crate, written with arrows.
     */
    const way = wayParts.join(' -> ',);
    /**
     What shows the crate needs the run: the program that reaches it, its code, or both.
     */
    const shown = reach === undefined
      ? code
      : `the released program ${reach.program} reaching it through ${way}${code === '' ? '' : `, and ${code}`}`;
    if (lint.kind === 'refused') {
      print(`${folder}: ${lint.problem}`,);
      problems.push(lint.problem,);
      continue;
    }
    if (lint.kind === 'declared') {
      print(`${folder} has ${shown}, which its own Clippy target lints`,);
      continue;
    }
    if (lint.kind === 'excused') {
      print(`${folder} has ${shown}, which is not linted: ${lint.why} (${system.excuseKind} in unit_test_exempt_packages.json)`,);
      continue;
    }
    for (const args of lint.commands) {
      /**
       The arguments as one line.
       */
      const written = args.join(' ',);
      /**
       The command as a person runs it again.
       */
      const command = `cd -- ${folder} && cargo ${written}`;
      print(`Running ${command}, for ${shown}`,);
      /**
       What the run left.
       */
      const run = await runCargo({
        folder,
        cwd,
        args,
        ...(limitMilliseconds === undefined ? {} : { limitMilliseconds, }),
      },);
      /**
       Why the run is red, or nothing.
       */
      const problem = problemOfRun({ run, },);
      if (problem === '') continue;
      /**
       Whether a dependency's build script stopped the run.
       */
      const stoppedByBuildScript = run.output
        .includes(BUILD_SCRIPT_FAILED,);
      /**
       What to add then.
       */
      const hint = stoppedByBuildScript
        ? `; a dependency's build script could not run for ${system.triple}, as one that compiles C cannot without that system's compiler`
        : '';
      problems.push(`cargo ${written} ${problem}${hint}`,);
      failedCommands.push(command,);
      findings.push(...findingsOfOutput({ output: run.output, },),);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    problems,
    failedCommands,
    findings,
  };
}
