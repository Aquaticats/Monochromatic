/**
 The crate's own release gate, which tests the checkout the dispatch runs in, and the commit reads it needs: a gate's
 evidence is about the released commit only when the checkout holds that commit and nothing else.

 @module
 */

import {
  gitProgram,
  releaseWorkflow,
} from './constants.ts';
import type { DispatchOptions } from './dispatch-options.ts';
import { formatCommandLine } from './command-line.ts';
import { isAlphaVersion } from './crates-io-version-label.ts';
import { CrateReleaseError } from './error.ts';
import type { DispatchRunner } from './dispatch-run.ts';

/**
 Print every non-empty line of a program's output.

 @param text - captured output

 @param print - prints one line

 @example
 ```ts
 printLines({ text: 'a\n\nb\n', print: console.log });
 ```
 */
export function printLines({
  text,
  print,
}: {
  readonly text: string;
  readonly print: (line: string) => void;
}): void {
  for (const line of text.split('\n'))
    if (line.trim() !== '')
      print(line);
}

/**
 Read one commit's full object name from the checkout.

 @param root - absolute repository root

 @param revision - revision to resolve

 @param run - runs a program call

 @returns full object name, empty when the checkout holds no such commit

 @example
 ```ts
 await resolveCommit({ root: '/repo', revision: 'HEAD', run });
 ```
 */
export async function resolveCommit({
  root,
  revision,
  run,
}: {
  readonly root: string;
  readonly revision: string;
  readonly run: DispatchRunner;
}): Promise<string> {
  /**
   How `git` ended.
   */
  const result = await run({
    program: gitProgram,
    args: [
      'rev-parse',
      '--verify',
      `${revision}^{commit}`,
    ],
    cwd: root,
  });
  return result.status === 0 ? result.stdout
    .trim() : '';
}

/**
 Why the gate of a crate would not test the commit being released from this checkout: the checkout is elsewhere, or
 holds changes to tracked files. The gate reads the checkout, so only a checkout that holds the commit and nothing else
 tests it.

 @param root - absolute repository root

 @param commit - commit being released

 @param run - runs a program call

 @returns the lines of the refusal, empty when the checkout holds exactly the commit

 @throws CrateReleaseError when `git` cannot say
 */
async function checkoutDiffers({
  root,
  commit,
  run,
}: {
  readonly root: string;
  readonly commit: string;
  readonly run: DispatchRunner;
}): Promise<readonly string[]> {
  /**
   Where the checkout is.
   */
  const head = await resolveCommit({
    root,
    revision: 'HEAD',
    run,
  });
  if (head !== commit)
    return [
      `The gate tests this checkout, which is at ${head}, and the release publishes ${commit}.`,
      `Run the release from a checkout of that commit, for example a worktree after git switch --detach ${commit}, or name this checkout's commit with --commit.`,
    ];
  /**
   How the listing of changed tracked files ended.
   */
  const status = await run({
    program: gitProgram,
    args: [
      'status',
      '--porcelain',
      '--untracked-files=no',
    ],
    cwd: root,
  });
  if (status.status !== 0)
    throw new CrateReleaseError(`git status failed in ${root}: ${status.stderr
      .trim()}`);
  if (status.stdout
    .trim()
    === '')
    return [];
  return [
    `The gate tests this checkout, which holds changes to tracked files that are not in ${commit}:`,
    ...status.stdout
      .split('\n')
      .filter(function isListed(line) {
        return line !== '';
      }),
    'Run the release from a clean checkout of the commit, such as a new worktree.',
  ];
}

/**
 Run the crate's own release gate on this checkout, with the checkout at the released commit before and after it.

 A `--dry-run` skips it, because a dry run runs nothing that the gate's evidence would cover. An alpha release skips it
 too, for a real run as well as a dry run, because of the owner's standing rule of 2026-11-11, "make the release
 pipeline avoid running any extra work for alphas", after "Alphas don't even have to resolve all flakes". The rule names
 alphas: a beta, which likewise never reaches crates.io, still waits for the gate.

 @param options - validated dispatch options

 @param commit - commit being released

 @param run - runs a program call

 @param runGate - runs the gate with the caller's own streams

 @param print - prints one line

 @returns true when the dispatch may go on

 @example
 ```ts
 await passesGate({ options, commit, run, runGate: run, print: console.log });
 ```
 */
export async function passesGate({
  options,
  commit,
  run,
  runGate,
  print,
}: {
  readonly options: DispatchOptions;
  readonly commit: string;
  readonly run: DispatchRunner;
  readonly runGate: DispatchRunner;
  readonly print: (line: string) => void;
}): Promise<boolean> {
  /**
   The crate's gate, when its entry names one.
   */
  const { dispatchGate } = options;
  if (dispatchGate === undefined)
    return true;
  if (isAlphaVersion(options.to)) {
    // An alpha release never runs the gate, so a dry run of one loses nothing by not running it either: the same line
    // describes both runs, and neither claims that evidence is missing.
    print(`no dispatch gate: an alpha release does not wait for ${formatCommandLine(dispatchGate)}, which every other release does`);
    return true;
  }
  // A dry run starts the workflow's own dry run, so the gate's evidence would cover nothing it does.
  if (options.dryRun) {
    print(`RELEASE DRY RUN: not running ${formatCommandLine(dispatchGate)}, the gate this crate names for a real release, so this dry run proves nothing about it.`);
    return true;
  }
  /**
   Why the gate would test another source, before it runs.
   */
  const before = await checkoutDiffers({
    root: options.root,
    commit,
    run,
  });
  if (before.length > 0) {
    for (const line of before)
      print(line);
    print(`REFUSED ${releaseWorkflow} was not started`);
    return false;
  }
  print(`Waiting for ${formatCommandLine(dispatchGate)}`);
  /**
   How the crate's gate ended.
   */
  const gate = await runGate(dispatchGate);
  printLines({
    text: gate.stdout,
    print
  });
  printLines({
    text: gate.stderr,
    print
  });
  if (gate.status !== 0) {
    print(`REFUSED ${releaseWorkflow} was not started (${formatCommandLine(dispatchGate)} exited ${String(gate.status)})`);
    return false;
  }
  /**
   Why the gate tested another source, when the checkout moved while it ran.
   */
  const after = await checkoutDiffers({
    root: options.root,
    commit,
    run,
  });
  if (after.length > 0) {
    for (const line of after)
      print(line);
    print(`REFUSED ${releaseWorkflow} was not started (the checkout changed while the gate ran)`);
    return false;
  }
  return true;
}
