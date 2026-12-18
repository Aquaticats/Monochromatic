#!/usr/bin/env node
/**
 `start-each-waiting-brief-the-moment-a-place-frees`: starts the next waiting brief whenever fewer agents run than the level,
 each start standing for itself so a slow start holds up no other. See `README.md` for the queue, started and level files, the
 options and the printed words.

 Why each start stands for itself: the batch pass (`start-held-batches-at-the-writers-pace`) made eight briefs wait behind one
 worktree that took seven minutes to copy. This command hands each brief to its launcher and looks at the machine again while that
 start goes on, so the briefs behind it do not wait for it.

 @module
 */

import {
  argv,
  env,
} from 'node:process';
import { refuseWhenStartedByItself, } from './a-round-tool-that-starts-another.ts';
import { fillWaitingBriefs, } from './filling-a-waiting-briefs-queue.ts';
import {
  WAITING_BRIEF_FILLER_COMMAND,
  WAITING_BRIEF_FILLER_USAGE,
  parseWaitingBriefFillingOptions,
} from './parse-waiting-brief-filling-options.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: mise appends a word its task's usage spec does not claim to the task's text, and `--help` is
// mise's own flag, so this is the only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: WAITING_BRIEF_FILLER_USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

refuseWhenStartedByItself({
  command: WAITING_BRIEF_FILLER_COMMAND,
  environment: env,
},);

/**
 What this run of the command was asked for.
 */
const options = parseWaitingBriefFillingOptions(argv.slice(2,),);

await fillWaitingBriefs(options,);
