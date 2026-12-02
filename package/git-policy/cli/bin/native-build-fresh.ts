#!/usr/bin/env node
/**
 The command line of the step that builds this crate's one executable, and leaves the program of these sources at the
 path a person starts it by.

 `native:build` and `native:build:release` run this, and so does `build`, so a differential or timing run never starts a
 program another checkout compiled. The work and its reasons are in `native-build-fresh-steps.ts`, and the diagnosis of
 what a bare `cargo build` leaves at the path is in
 `doc/troubleshooting/cargo-fresh-build-leaves-another-checkouts-program.md`.
 */
import { resolve, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  buildFresh,
  defaultBinName,
  profileOfWords,
} from './native-build-fresh-steps.ts';

/**
 The package directory this script is written into, which is the crate its tasks build.
 */
const packageDirectory = resolve(
  import.meta.dirname,
  '..',
);

/**
 Builds this crate, prints what Cargo printed, and says which program now stands at the path.

 @returns zero when the program at the path is the one this build compiled, and one when the step refused

 @example
 ```ts
 process.exitCode = await main();
 ```
 */
async function main(): Promise<number> {
  try {
    /**
     The profile the command line asked for, which is this step's only word.
     */
    const profile = profileOfWords({ words: process.argv
      .slice(2,) });
    /**
     What this build came to.
     */
    const built = await buildFresh({
      packageDirectory,
      cargoProgram: 'cargo',
      binName: defaultBinName,
      profile,
    },);
    // Cargo's own lines are this command's output, so a person reads what a bare build printed.
    process.stdout
      .write(built.buildStdout,);
    process.stderr
      .write(built.buildStderr,);
    console.log(`${built.artifactPath} is the program this build compiled from the sources of ${packageDirectory}`);
    return 0;
  }
  catch (caught) {
    // The failure is a person's to read, and the status is what the task's dependents see.
    console.error(caughtValueText(caught,),);
    return 1;
  }
}

process.exitCode = await main();
