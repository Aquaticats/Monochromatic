#!/usr/bin/env node
/**
 `wait-for-ended-silent-or-spinning-agents`: waits, bounded, until an agent the session started has ended, has gone silent for
 twenty minutes, or has a program spinning in a run's worktree, and prints one line for each to act on. An agent whose newest
 attempt ended on its turn cap is sent back once by itself while the wait goes on, and a second cap in a row is reported.

 The keys, handled and twin-name rules are `wait-leaving-out-the-ended.py`'s own, and the send-back of a turn-capped agent is
 `send-back.py`'s own, now held in this package so no scratch folder's expiry stops them. A handled entry names the run folder
 it handled, so a later run of a reused name is reported when it ends. See `README.md` for the options.

 @module
 */

import {
  argv,
  env,
  execPath,
} from 'node:process';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  environmentForTheChild,
  refuseWhenStartedByItself,
} from './a-round-tool-that-starts-another.ts';
import {
  agentWatchLook,
  processFolderOf,
} from './agent-watch-look.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import {
  AGENT_WATCH_USAGE,
  parseAgentWatchOptions,
} from './parse-agent-watch-options.ts';
import {
  type CommandOutput,
  runCommandWithChildProcess,
} from './run-command.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';
import { usageWasAsked, } from './usage-of-a-command.ts';
import { waitForAgentFindings, } from './wait-for-agent-findings.ts';

/**
 The command's own name, which the recursion guard reads and the help names.
 */
const COMMAND = 'wait-for-ended-silent-or-spinning-agents';

/**
 How long one look's questions of the machine may take, in milliseconds.
 */
const LOOK_COMMAND_TIMEOUT_MILLISECONDS = 30_000;

// The word that asks for help goes to the command as an argument, and the command answers it before it reads an option
// or touches anything: a task runner may append a word its usage spec does not claim to the task's text, so this is the
// only place it can land.
if (usageWasAsked({
  words: argv.slice(2,),
  usage: AGENT_WATCH_USAGE,
},)) {
  process.exitCode = 0;
  process.exit(0,);
}

refuseWhenStartedByItself({
  command: COMMAND,
  environment: env,
},);

/**
 What this run of the command was asked for.
 */
const options = parseAgentWatchOptions(argv.slice(2,),);

/**
 The checkout the agents' branches belong to.
 */
const checkoutFolder = options.checkoutFolder ?? await checkoutFolderOf({ from: process.cwd(), },);

/**
 The folder holding the machine's process records.
 */
const processFolder = processFolderOf({ environment: env, },);

/**
 The send-back command entry the watch asks for a turn-capped agent.
 */
const sendBackEntry = await siblingCommandEntry({
  folder: import.meta.dirname,
  command: 'send-back-an-ended-agent',
},);

/**
 The environment every command the watch starts gets, with this command named as its starter.
 */
const childEnvironment = environmentForTheChild({
  command: COMMAND,
  environment: env,
},);

/**
 Asks one send-back command for a turn-capped agent.

 @param request - the agent's full name and the new attempt's number

 @returns what the send-back command printed and how it ended

 @example
 ```ts
 const answer = await runSendBack({ name: 'a', newRunNumber: 2 },);
 ```
 */
function runSendBack(request: {
  readonly name: string;
  readonly newRunNumber: number;
},): Promise<CommandOutput> {
  return runCommandWithChildProcess({
    command: execPath,
    words: [
      sendBackEntry,
      `--name=${request.name}`,
      `--run=${String(request.newRunNumber,)}`,
      '--turn-cap-continue',
      `--runs-folder=${options.runsFolder}`,
      `--checkout-folder=${checkoutFolder}`,
      `--state-folder=${options.stateFolder}`,
    ],
    folder: checkoutFolder,
    environment: childEnvironment,
    timeoutMilliseconds: LOOK_COMMAND_TIMEOUT_MILLISECONDS,
  },);
}

/**
 Takes one look at the session's agents.

 @returns the lines to act on and the notices to print now

 @example
 ```ts
 const found = await look();
 ```
 */
function look(): Promise<{
  readonly lines: readonly string[];
  readonly notices: readonly string[]
}> {
  return agentWatchLook({
    stateFolder: options.stateFolder,
    runsFolder: options.runsFolder,
    processFolder,
    checkoutFolder,
    sendBack: runSendBack,
  },);
}

/**
 What the wait ended with.
 */
const ending = await waitForAgentFindings({
  look,
  now: Date.now,
  wait: async function passTime(milliseconds,) {
    // A wait that lets the event loop go empty would end the process between two looks, so this one holds it up.
    await wait(milliseconds,);
  },
  report: function report(line,) {
    process.stdout
      .write(`${line}\n`,);
  },
  deadline: Date.now() + (options.deadlineSeconds * MILLISECONDS_PER_SECOND),
  intervalMilliseconds: options.periodSeconds * MILLISECONDS_PER_SECOND,
},);

/**
 The watch's last lines as one block of text.
 */
/**
 What the watch ended with: its lines and whether an agent's end ended the wait.
 */
const {
  lines,
  endedByAgent,
} = ending;
/**
 The watch's last lines as one block of text.
 */
const endingText = lines.join('\n',);
process.stdout
  .write(`${endingText}\n`,);
// A watch that ended for a reason other than an agent's end (its deadline, or state files it still could not read) says so in its
// last line and its exit status.
process.exitCode = endedByAgent ? 0 : 1;
