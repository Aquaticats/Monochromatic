#!/usr/bin/env node
/**
 The stand-in Pi the check after a merge to this package's source starts the driver against: it answers the three questions a start
 asks, takes the prompt as Pi does, and reports the masking of this machine's secret values as armed. In its `a-turn-and-a-gh-login`
 behaviour it also asks `gh issue view` for one issue inside a private user and mount namespace of the kind a run's unit has, and
 writes what the command answered beside its session file (`./gh-login-of-a-run.ts`).

 The check writes a shell program beside it, named `pi` on the run's `PATH`, which answers `--help` as Pi does and starts this file with
 `--mode rpc` and the rest of Pi's words. That shell program names this start's behaviour, which is
 `what-the-stand-in-pi-of-a-check-answers.ts`'s own words: `a-turn` takes the prompt and ends the run, `a-turn-and-a-gh-login` takes it
 and also asks `gh issue view` for one issue, and `nothing` reads every message and answers none, as a Pi whose session never finishes
 loading does.

 Nothing here is a claim about Pi: the record shapes it writes are the ones this package's own unit tests hand the driver
 (`stand-in-pi-records-fixture.ts`), so the check reports what the driver does with an answer of that shape. It writes no value from its
 environment, opens no socket, starts no program and asks no service manager.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  env,
  exit,
  stdin,
  stdout,
} from 'node:process';
import { createInterface, } from 'node:readline';
import { setTimeout as wait, } from 'node:timers/promises';
import { errorCodeOf, } from './error-code-of.ts';
import {
  isRecord,
  textOf,
} from './read-pi-fields.ts';
import {
  A_TURN_BEHAVIOUR,
  commandListOf,
  GH_LOGIN_BEHAVIOUR,
  GH_LOGIN_FILE_NAME,
  NOTHING_BEHAVIOUR,
  STAND_IN_PI_BEHAVIOUR_VARIABLE,
  STAND_IN_REPLY,
  standInSessionFileIn,
  THE_ISSUE_THE_CHECK_ASKS_FOR,
  THE_REPOSITORY_THE_ISSUE_IS_IN,
} from './what-the-stand-in-pi-of-a-check-answers.ts';
import { runCommandWithChildProcess, } from './run-command.ts';

//region Constants

/**
 The code the operating system gives a name that is already taken, which a session file of an earlier start leaves.
 */
const ALREADY_THERE_CODE = 'EEXIST';

/**
 Seconds after which a stand-in nothing reads any more leaves, which only keeps one a killed check started from living on: a driver
 that ends its start closes this process's input, and that is what ends it in every ordinary round.
 */
const STAND_IN_LIFETIME_SECONDS = 600;

/**
 Milliseconds in one second, which its own bound is counted in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Milliseconds this stand-in waits after its input closed before it leaves, so the driver reads the last records it wrote before this
 process's exit is what tells it the run ended.
 */
const LEAVING_GRACE_MILLISECONDS = 200;

/**
 How long the `gh issue view` question the check asks may take, in milliseconds: the command reaches GitHub, and a slow answer is
 still an answer while it is inside this bound.
 */
const GH_QUESTION_MILLISECONDS = 60_000;

/**
 The namespace-boundary program the check's `gh` question runs through, which gives that one command the private mount namespace a
 unit with a path property has.
 */
const UNSHARE_PROGRAM_NAME = 'unshare';

//endregion Constants

//region The records Pi writes

/**
 The behaviour this start was given, which the shell program the check writes names in this process's environment.
 */
const behaviour: string = env[STAND_IN_PI_BEHAVIOUR_VARIABLE] ?? A_TURN_BEHAVIOUR;

/**
 The session file this stand-in keeps, named under the temporary folder the driver handed it.
 */
const sessionFile: string = standInSessionFileIn((env.TMPDIR === undefined ? {} : { temporaryFolder: env.TMPDIR }),);

/**
 Writes one record as one line, which is the protocol Pi speaks.

 @param record - the record to write

 @example
 ```ts
 emit({ type: 'agent_end' },);
 ```
 */
function emit(record: unknown,): void {
  stdout.write(`${JSON.stringify(record,)}\n`,);
}

/**
 Answers one command, in the shape Pi answers it.

 @param id - the command's identifier, which Pi's answer repeats

 @param data - what the command answers with

@example
 ```ts
 answer({ id: 'c1', },);
 ```
 */
function answer({
  id,
  data = {},
}: {
  readonly id: unknown;
  readonly data?: unknown;
},): void {
  emit({
    type: 'response',
    id,
    success: true,
    data,
  },);
}

//endregion The records Pi writes

//region What this stand-in answers

/**
 Asks for one issue with `gh`, inside a private mount namespace of the kind the run's unit has, and writes what it answered beside
 the stand-in's session file for the check to read.

 @example
 ```ts
 await askGhForOneIssue();
 ```
 */
async function askGhForOneIssue(): Promise<void> {
  /**
   What the command answered, on both streams.
   */
  const answered = await runCommandWithChildProcess({
    command: UNSHARE_PROGRAM_NAME,
    words: [
      '--user',
      '--map-current-user',
      '--mount',
      '--propagation',
      'private',
      '--',
      'gh',
      'issue',
      'view',
      THE_ISSUE_THE_CHECK_ASKS_FOR,
      '--repo',
      THE_REPOSITORY_THE_ISSUE_IS_IN,
      '--json',
      'number',
    ],
    folder: env.TMPDIR ?? process.cwd(),
    timeoutMilliseconds: GH_QUESTION_MILLISECONDS,
  },);
  await writeFile(
    join(
      env.TMPDIR ?? '.',
      GH_LOGIN_FILE_NAME,
    ),
    `${JSON.stringify(
      {
        status: answered.status,
        stdout: answered.stdout,
        stderr: answered.stderr,
        ...((answered.problem === undefined) ? {} : { problem: answered.problem }),
      },
      undefined,
      2
    )}\n`,
  );
}

/**
 Takes one message as Pi does: the answer the prompt is owed, then the records of a turn that produced one reply.

 @param id - the prompt's identifier

 @param behaviour - the behaviour this start was given, which says whether it also asks for one issue with `gh`

@example
 ```ts
 await takeTheTurn({ id: 'c1', behaviour: A_TURN_BEHAVIOUR },);
 ```
 */
async function takeTheTurn({
  id,
  behaviour: thisStarts,
}: {
  readonly id: unknown;
  readonly behaviour: string;
},): Promise<void> {
  answer({ id, },);
  if (thisStarts === GH_LOGIN_BEHAVIOUR) {
    await askGhForOneIssue();
  }
  emit({ type: 'agent_start', },);
  emit({ type: 'turn_start', },);
  emit({
    type: 'message_end',
    message: {
      role: 'assistant',
      content: [{
        type: 'text',
        text: STAND_IN_REPLY,
      },],
      stopReason: 'stop',
      usage: {
        input: 1,
        output: 1,
        cost: { total: 0, },
      },
    },
  },);
  emit({ type: 'agent_end', },);
  emit({ type: 'agent_settled', },);
}

/**
 Says what this stand-in answers one command with, or that it answers nothing at all.

 @param command - the command as parsed

 @param behaviour - the behaviour this start was given

 @example
 ```ts
 actOnACommand({ command: { type: 'get_state', id: 'c1' }, behaviour: A_TURN_BEHAVIOUR },);
 ```
 */
async function actOnACommand({
  command,
  behaviour: thisStarts,
}: {
  readonly command: {
    readonly type?: unknown;
    readonly id?: unknown
  };
  readonly behaviour: string;
},): Promise<void> {
  if (thisStarts === NOTHING_BEHAVIOUR) {
    return;
  }
  if (command.type === 'get_state') {
    answer({
      id: command.id,
      data: {
        model: { id: 'a-stand-in-model', },
        thinkingLevel: 'xhigh',
        sessionFile,
      },
    },);
    return;
  }
  if (command.type === 'get_commands') {
    answer({
      id: command.id,
      data: { commands: commandListOf({ handedOver: 0, }), },
    },);
    return;
  }
  if (command.type === 'get_session_stats') {
    answer({
      id: command.id,
      data: {
        sessionFile,
        cost: 0,
      },
    },);
    return;
  }
  if ((command.type === 'prompt') || (command.type === 'steer')) {
    await takeTheTurn({
      id: command.id,
      behaviour: thisStarts,
    },);
    return;
  }
  answer({ id: command.id, },);
}

/**
 Reads one line of the driver's side of the protocol, or says that it holds no record this stand-in can read.

 @param line - one line the driver wrote

 @returns the record the line holds, or that the line holds none

 @example
 ```ts
 const parsed = parseALine('{"type":"get_state","id":"c1"}',);
 ```
 */
function parseALine(line: string,): { readonly command: unknown } | { readonly unreadable: true } {
  try {
    return { command: JSON.parse(line,), };
  }
  catch (error) {
    // A line that is not a record is no command, and Pi answers nothing for a line that is not its protocol.
    if (!(error instanceof SyntaxError)) {
      throw error;
    }
    return { unreadable: true, };
  }
}

/**
 Reads one line of the driver's side of the protocol and answers it, when the line holds a command.

 @param line - one command as Pi reads it

 @example
 ```ts
 actOnALine('{"type":"get_state","id":"c1"}',);
 ```
 */
async function actOnALine(line: string,): Promise<void> {
  /**
   The command the line holds, when it holds one this stand-in can read.
   */
  const parsed = parseALine(line,);
  if (!('command' in parsed)) {
    return;
  }
  /**
   The command the line held.
   */
  const { command, } = parsed;
  if (!isRecord(command,)) {
    return;
  }
  await actOnACommand({
    command: {
      ...((textOf(command.type,) === '') ? {} : { type: command.type }),
      ...(command.id === undefined ? {} : { id: command.id }),
    },
    behaviour,
  },);
}

//endregion What this stand-in answers

//region The program

// A run masks the session Pi named at rest once it is over, so this stand-in creates the file it names, as a real Pi creates its own.
// A file an earlier start of this run left is that start's, and this one keeps it.
try {
  await writeFile(
    sessionFile,
    '',
    { flag: 'wx', },
  );
}
catch (error) {
  if (!(Error.isError(error,) && (errorCodeOf(error,) === ALREADY_THERE_CODE))) {
    throw error;
  }
}

// A stand-in whose driver went without closing its input leaves at this bound, so a killed check leaves no program of its own behind.
// The timer is unref'd, so it holds no process open on its own: the reader of this stand-in's input is what keeps it alive, and the
// driver closing that input is what ends it in every ordinary round.
/**
 The timer that ends this stand-in at its bound, which holds no process open on its own.
 */
const lifetime = setTimeout(
  function leave() {
    exit(0,);
  },
  STAND_IN_LIFETIME_SECONDS * MILLISECONDS_PER_SECOND,
);
lifetime.unref();

for await (const line of createInterface({ input: stdin, },)) {
  await actOnALine(line,);
}

// The driver closed this start's input, so it has put the run away: this stand-in leaves after the grace that lets the driver read the
// last records it wrote.
await wait(LEAVING_GRACE_MILLISECONDS,);
exit(0,);

//endregion The program
