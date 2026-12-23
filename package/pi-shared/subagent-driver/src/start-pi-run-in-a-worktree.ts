#!/usr/bin/env node
/**
 `start-pi-run-in-a-worktree`: reads one run's options and calls {@link startAPiRunInAWorktree}, which starts a Pi run in the
 worktree that run works in: it places the run on a pool, makes the worktree and the run's own scratch folder under
 `${HOME}/temp/agent`, lets the run read that folder's path in its first prompt, starts the driver as a capped systemd unit whose
 checkout is read-only, removes the worktree once the run has finished with it, and clears the scratch folder beside its `keep/`.
 The wrapper's `git worktree add` fills the worktree from the checkout's ignored files and relinks the copied `node_modules` it puts
 there, so this command installs nothing. See `README.md` for the options and for what the worktree holds.

 A command line that names no provider takes the first open pool in the owner's order, which this command counts the way the pool
 gate counts, so the unit it starts names the pool and the gate reads the run as holding its slot.

 Nothing is made before these pass, in this order: the pool the run takes, the `git` the session would run is this repository's
 policy wrapper, a scratch folder may be named for the run, the prompt file can be read, the base names a commit, and no unit already
 holds the run's name. One line is printed per step, and the driver's own files land in the run folder.

 @module
 */

import {
  argv,
} from 'node:process';

import { WORKTREE_LAUNCHER_USAGE, } from './parse-worktree-launcher-options.ts';
import { worktreeLauncherOptionsInTheCheckout, } from './reading-the-worktree-launchers-options.ts';
import { startAPiRunInAWorktree, } from './starting-a-pi-run-in-a-worktree.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: WORKTREE_LAUNCHER_USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

/**
 What reading the launcher's options came to: its options and words, or the sentence refusing them.
 */
const read = await worktreeLauncherOptionsInTheCheckout({
  words: argv.slice(2,),
},);
if ('refusal' in read) {
  console.error(read.refusal,);
  process.exit(1,);
}

/**
 The session file this run resumes, which the launcher's own parser read from its words, and the settings beside it.
 */
const {
  session,
  ...options
} = read.options;
/**
 The status the start sequence ended with.
 */
const {
  status,
} = await startAPiRunInAWorktree({
  options,
  ...(session === undefined ? {} : { session, }),
  launcher: {
    entry: argv[1] ?? '',
    commandLine: read.commandLine,
  },
},);
process.exitCode = status;
