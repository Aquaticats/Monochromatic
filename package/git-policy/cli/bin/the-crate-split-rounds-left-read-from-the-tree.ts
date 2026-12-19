/**
 The command that says how many of the crate split's thirteen rounds the tree reads as done.

 The order and its measure are
 `doc/planning/cli-git-source-layout-target-tree.md`, section "Next": thirteen rounds, and progress told against those and
 nothing else. Each line of this command's output is one round, read from the tree by
 `the-crate-split-rounds-left-predicates.ts`, with what the predicate read and why it reads as it does.

 The command is red on anything short of thirteen rounds read done, and it is red on a predicate that read nothing,
 because a line with no reading behind it says nothing about the tree it was taken from. That is what a hold placed for
 this split waits on (`doc/planning/a-hold-placed-for-a-goal-lifts-only-when-a-command-reads-the-goal-as-reached.md`,
 "One command says whether the split is finished"): nothing here reads a merge, a branch name or a document's sentence.

 ```
 # package/git-policy/cli, from the repository's top level
 pants --no-pantsd export-codegen //package/git-policy/cli:split.left
 ```
 */
import { resolve, } from 'node:path';

import {
  gateOptions,
  textOption,
} from './native-gate-arguments.ts';
import { NativeGateError, } from './native-gate-error.ts';
import {
  gateRefusalExitCode,
  printLine,
  runGateMain,
} from './native-gate-main.ts';
import {
  readEveryRound,
  ROUNDS_IN_THE_ORDER,
  type RoundReading,
} from './the-crate-split-rounds-left-predicates.ts';

/**
 The option that points the reading at another copy of the tree, which the planted controls use.
 */
const repositoryOption = '--repository';

/**
 How the command is called, which a refusal prints.
 */
const usage = `usage: split:left [${repositoryOption} <path>]`;

/**
 The line one round's reading prints.

 A reading that counted nothing is printed as not done whatever the predicate said of it, because a predicate that
 reached no file has proved nothing about the tree; a predicate whose tool failed says so in the same line, so a reader
 can tell a tool that could not answer from a tree that answered "not done".

 @param reading - the round's reading

 @returns the one line this round contributes to the command's output

 @example
 ```ts
 printLine(lineOf({ reading }));
 ```
 */
export function lineOf({ reading, }: {
  readonly reading: RoundReading;
},): string {
  /**
   Whether this line may read done: the predicate's own answer, with a reading behind it.
   */
  const done = reading.done && (reading.read
    .count
    > 0);
  /**
   What the predicate read, which every line names.
   */
  const read = `read ${String(reading.read
    .count,)} ${reading.read
      .noun}`;
  /**
   Why the line reads as it does, with a predicate that read nothing saying that first.
   */
  const reason = reading.read
    .count
    === 0
    ? `nothing was read, so nothing is proved; ${reading.reason}`
    : reading.reason;
  /**
   What the predicate's own tool refused, which is a refusal to read rather than a finding.
   */
  const failed = reading.toolFailure === undefined ? '' : `; its tool failed: ${reading.toolFailure}`;
  return `round ${String(reading.number,)} ${reading.round}: ${done ? 'done' : 'not done'} (${
    [
      read,
      reason,
    ].join('; ',)
  }${failed})`;
}

/**
 Read the tree and print one line for each of the order's thirteen rounds, then one line counting them.

 @returns zero only when every round reads done from a reading that read at least one file

 @throws NativeGateError when the command line names an option this command does not take

 @example
 ```ts
 process.exitCode = await runGateMain({ main });
 ```
 */
async function main(): Promise<number> {
  /**
   The command line, which only points this reading at another copy of the tree.
   */
  const options = gateOptions({
    argv: process.argv
      .slice(2,),
    knownOptions: [repositoryOption,],
  },);
  if (options.positionals
    .length
    > 0)
    throw new NativeGateError(`split:left takes no positional words. ${usage}`,);
  /**
   The repository whose tree is read, which is this checkout unless the caller names another.
   */
  const root = resolve(textOption({
    options,
    name: repositoryOption,
    fallback: resolve(
      import.meta.dirname,
      '..',
      '..',
      '..',
      '..',
    ),
  },),);
  /**
   Each round's reading, in the plan's own order.
   */
  const readings = await readEveryRound({ root, },);
  if (readings.length !== ROUNDS_IN_THE_ORDER) {
    throw new NativeGateError(
      `split:left read ${String(readings.length,)} rounds where the order holds ${
        String(ROUNDS_IN_THE_ORDER,)
      }, so no count of them is a count of the order.`,
    );
  }
  /**
   How many rounds read done from a reading that read something, printed as each line is written.
   */
  const done = readings
    .map(function printed(reading) {
      printLine(lineOf({ reading, },),);
      return reading;
    },)
    .filter(function readDone(reading) {
      return reading.done && (reading.read
        .count
        > 0);
    },)
    .length;
  printLine(
    `thirteen rounds: ${String(done,)} read done, ${String(ROUNDS_IN_THE_ORDER - done,)} not done`,
  );
  return done === ROUNDS_IN_THE_ORDER ? 0 : gateRefusalExitCode;
}

if (import.meta.main)
  process.exitCode = await runGateMain({ main, },);
