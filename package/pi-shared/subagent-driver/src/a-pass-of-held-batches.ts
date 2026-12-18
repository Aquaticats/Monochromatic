/**
 One pass of the starter of held batches: how many held batches this pass may take, and the lines it prints for each of them.

 A pass starts up to four held batches while fewer than 25 rounds run, and one otherwise. The 25 comes from a measurement of
 2026-12-01 the session's own script records: with one provider answering, about 33 rounds ran without a run being ended for want of
 room, and the difference was left for rounds the resume loop starts again. The four comes from the same day: with seven rounds
 running and seven batches held, one a pass kept ready work waiting half an hour for no reason.

 What this module adds to the script it replaces is the line a failed start prints. The script's own filter kept only three kinds of
 line from the launcher, so on 2026-12-02 a launcher the day-old cleaner had removed was reported as eleven batches started and
 started nothing (`gh issue view 6893`). A start that fails now ends its batch with one line naming it as not started and why, and
 the held file stays where it is.

 @module
 */

import type { CommandOutput, } from './run-command.ts';
import { START_DEADLINE_SECONDS, } from './a-batch-started-in-turn.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';

/**
 How many seconds a pass gives a launcher beside the launcher's own wait for its rounds to start, which is
 `START_DEADLINE_SECONDS`: its wait for room and its looks at the machine take a share beside the waiting, and ten minutes is
 more than a start that has room to make a worktree needs.
 */
const LAUNCHER_SECONDS_BESIDE_ITS_WAIT = 600;

/**
 How long a pass lets the launcher it started run, in seconds, before it ends it.

 The pass hands the launcher no bound of its own, so the launcher's wait for its rounds is the one it ships: forty minutes. A pass
 that ended its launcher sooner than that reads a start that is still going as a start that failed, which is what it did on
 2026-12-04, when the thirty seconds the runner of a question allows ended a launcher that had already started its batch. Its bound
 is therefore the launcher's own wait and the share beside it, and a launcher still running after it is named in one line and its
 file kept.
 */
export const LAUNCHER_SECONDS: number = START_DEADLINE_SECONDS + LAUNCHER_SECONDS_BESIDE_ITS_WAIT;


/**
 The passes' owner: how many rounds running make a pass take one batch rather than four, and how many a pass may take.
 */
export type PassPace = {
  /**
   The number of rounds running below which a pass takes more than one batch.
   */
  readonly fewestRoundsForOneAPass: number;

  /**
   The most batches one pass may take.
   */
  readonly mostBatchesAPass: number;
};

/**
 How many held batches this pass may take.

 @param roundsGoing - how many rounds are running now

 @param pace - the two counts a pass is paced by

 @returns how many held batches this pass takes

 @example
 ```ts
 const most = mostBatchesThisPass({ roundsGoing: 12, pace: { fewestRoundsForOneAPass: 25, mostBatchesAPass: 4 }, },);
 ```
 */
export function mostBatchesThisPass({
  roundsGoing,
  pace,
}: {
  readonly roundsGoing: number;
  readonly pace: PassPace;
},): number {
  return (roundsGoing < pace.fewestRoundsForOneAPass) ? pace.mostBatchesAPass : 1;
}

/**
 Reads how long a run waits before its next pass, and whether it makes one at all.

 A run the caller gave a count ends when the last pass it asked for has ended:
 it waits for nothing after that, which is what a caller's own bound on the command would otherwise spend
 (the shipped interval is five minutes, and a caller asking for one pass would wait five of them for nothing).
 A run whose count is `0` is the unit's run, which makes a pass every interval until its deadline:
 that run is unchanged, and it still waits the whole interval before its next pass and ends at its deadline.

 @param passesMade - how many passes the run has made, the one just ended included

 @param mostPasses - how many passes the caller asked for, or `Number.POSITIVE_INFINITY` for as many as the deadline allows

 @param now - the clock the deadline is read from

 @param deadline - when the run gives up

 @param passMilliseconds - the interval between two passes

 @returns the milliseconds to wait before the next pass, or nothing when the run has ended

 @example
 ```ts
 const waitMilliseconds = millisecondsBeforeTheNextPass({ passesMade: 1, mostPasses: 1, now: 0, deadline: 60_000, passMilliseconds: 300_000 },);
 ```
 */
export function millisecondsBeforeTheNextPass({
  passesMade,
  mostPasses,
  now,
  deadline,
  passMilliseconds,
}: {
  readonly passesMade: number;
  readonly mostPasses: number;
  readonly now: number;
  readonly deadline: number;
  readonly passMilliseconds: number;
},): { readonly milliseconds?: number } {
  if (passesMade >= mostPasses) {
    return {};
  }
  if (now >= deadline) {
    return {};
  }
  return { milliseconds: passMilliseconds, };
}

/**
 Reads the line a pass prints when it starts one held batch.

 @param batch - the batch list's name

 @param why - the line the gate answered with

 @returns the line

 @example
 ```ts
 const line = startingHeldBatchLineOf({ batch: 'a', why: 'the pool cut 0 run(s)' },);
 ```
 */
export function startingHeldBatchLineOf({
  batch,
  why,
}: {
  readonly batch: string;
  readonly why: string;
},): string {
  return `starting the held batch ${batch} (${why})`;
}

/**
 Reads the line a pass prints when it holds the queue instead of starting a batch.

 @param held - how many batches are held

 @param first - the file of the first held batch

 @param why - the line the gate answered with

 @returns the line

 @example
 ```ts
 const line = holdingLineOf({ held: 3, first: '98-a', why: 'the pool cut 2 run(s)' },);
 ```
 */
export function holdingLineOf({
  held,
  first,
  why,
}: {
  readonly held: number;
  readonly first: string;
  readonly why: string;
},): string {
  return `holding ${String(held,)} batch(es), first ${first} (${why})`;
}

/**
 Reads the line a pass prints when a held batch did not start, which names the batch and why, and says the file stays held with the
 count of its failed starts.

 The batch's list file name is not the held file's: the held file's content is the batch's name, and the file stays in the waiting
 folder so the next pass takes it again. No count sets an entry aside, so the count says how long the entry has been failing and nothing
 more.

 @param batch - the batch list's name

 @param heldFile - the file in the waiting folder that names it

 @param reason - why it did not start, as the launcher printed it

 @param failedStarts - how many of this entry's starts have failed, this one included

 @returns the line

 @example
 ```ts
 const line = notStartedLineOf({ batch: 'a', heldFile: '98-a', reason: 'No such file or directory', failedStarts: 2 },);
 ```
 */
export function notStartedLineOf({
  batch,
  heldFile,
  reason,
  failedStarts,
}: {
  readonly batch: string;
  readonly heldFile: string;
  readonly reason: string;
  readonly failedStarts: number;
},): string {
  return `NOT STARTED: ${batch} (${reason}); its file ${heldFile} stays in the waiting folder (${String(failedStarts,)} failed ${(failedStarts === 1) ? 'start' : 'starts'})`;
}

/**
 Reads the line a pass prints for one held batch that started: which batch, and which file moved.

 @param batch - the batch list's name

 @param heldFile - the file in the waiting folder that named it

 @returns the line

 @example
 ```ts
 const line = startedHeldBatchLineOf({ batch: 'a', heldFile: '98-a' },);
 ```
 */
export function startedHeldBatchLineOf({
  batch,
  heldFile,
}: {
  readonly batch: string;
  readonly heldFile: string;
},): string {
  return `started the held batch ${batch}; its file ${heldFile} moved to the folder of started batches`;
}

/**
 Reads the line a pass prints when it took a held file out of the queue itself, because the file names no batch: a file an earlier
 shape of the starter emptied and another one left.

 @param heldFile - the file in the waiting folder

 @returns the line

 @example
 ```ts
 const line = withdrewEmptyHeldFileLineOf({ heldFile: '98-a' },);
 ```
 */
export function withdrewEmptyHeldFileLineOf({ heldFile, }: { readonly heldFile: string },): string {
  return `the held file ${heldFile} names no batch; it is moved out of the queue and nothing is started for it`;
}

/**
 Reads the line a pass prints when its own bound ended a launcher that was still running.

 The passing of the bound is no failed start: the launcher may have started its batch and be waiting for its rounds, or it may be
 waiting for room, and neither says the batch did not start. So the file stays where it is and no count of failed starts is written
 beside it, and the line says what happened rather than what a reader should conclude.

 @param batch - the batch list's name

 @param heldFile - the file in the waiting folder that names it

 @param seconds - the bound the pass gave the launcher

 @returns the line

 @example
 ```ts
 const line = launcherEndedByItsOwnBoundLineOf({ batch: 'a', heldFile: '98-a', seconds: 3_000 },);
 ```
 */
export function launcherEndedByItsOwnBoundLineOf({
  batch,
  heldFile,
  seconds,
}: {
  readonly batch: string;
  readonly heldFile: string;
  readonly seconds: number;
},): string {
  return `the launcher for ${batch} was still running after ${String(seconds,)} ${(seconds === 1) ? 'second' : 'seconds'}, so this pass ended it; the batch may be starting, and its file ${heldFile} stays in the waiting folder, with no count of a failed start beside it`;
}

/**
 Says whether one line of what a failed launcher printed could be the reason it failed.

 A line is no reason when it is empty, when it is indented (which every stack frame, every quoted code line and every field of Node's
 own error object are), when it is Node's version, when it is a place in a file, or when it holds punctuation and nothing else: Node
 ends the frame it prints of a missing module with a lone closing brace, and reading that as the reason is what leaves a reader no
 better off than the filter the session's own starter kept.

 @param line - one line of what the launcher printed

 @returns whether the line stands on its own as a reason

 @example
 ```ts
 const reason = standsOnItsOwnAsAReason('Error: Cannot find module /x');
 ```
 */
function standsOnItsOwnAsAReason(line: string,): boolean {
  /**
   The line without the whitespace it ends with.
   */
  const trimmed = line.trimEnd();
  if ((trimmed === '') || (trimmed !== trimmed.trimStart())) {
    return false;
  }
  if (trimmed.startsWith('Node.js v',)) {
    return false;
  }
  if (isPunctuationOnly({ text: trimmed, },)) {
    return false;
  }
  /**
   Where the line's last colon is, above the number a place in a file ends with.
   */
  const colon = trimmed.lastIndexOf(':',);
  if (
    (!trimmed.includes(' ',))
      && (colon > 0)
      && (colon < (trimmed.length - 1))
      && isDigitsOnly(trimmed.slice(colon + 1,),)
  ) {
    return false;
  }
  return true;
}

/**
 The characters a line of punctuation is made of, which no reason is made of alone: Node's frame of a missing module ends with a
 lone closing brace.
 */
const PUNCTUATION = " \t{}()[],;:^~`'\"|+-";

/**
 Says whether a line is punctuation and whitespace only.

 @param text - the line

 @returns whether it holds no word at all

 @example
 ```ts
 const onlyPunctuation = isPunctuationOnly({ text: '  }' },);
 ```
 */
function isPunctuationOnly({ text, }: { readonly text: string },): boolean {
  for (const character of text) {
    if (!PUNCTUATION.includes(character,)) {
      return false;
    }
  }
  return true;
}

/**
 Reads where either of two characters first stands in one text.

 @param text - the text to read

 @param one - one of the two characters

 @param other - the other

 @returns the first place either stands at, or minus one when neither is there

 @example
 ```ts
 const end = firstOfEither({ text: 'Error: no', one: ' ', other: ':' },);
 ```
 */
function firstOfEither({
  text,
  one,
  other,
}: {
  readonly text: string;
  readonly one: string;
  readonly other: string;
},): number {
  /**
   Where each character first stands.
   */
  const at = [
    text.indexOf(one,),
    text.indexOf(other,),
  ].filter(function isThere(place,) {
    return place !== (-1);
  },);
  return (at.length === 0) ? (-1) : Math.min(...at,);
}

/**
 Says whether one line of what a failed launcher printed names an error, which is where a program that could not be run says so.

 @param line - one line of what the launcher printed

 @returns whether it begins with an error's own name

 @example
 ```ts
 const namesOne = namesAnError({ line: 'Error: Cannot find module /x' },);
 ```
 */
function namesAnError(line: string,): boolean {
  /**
   Where the error's name ends, at the first space or colon after it.
   */
  const end = firstOfEither({
    text: line,
    one: ' ',
    other: ':',
  },);
  /**
   The error's name as the line writes it.
   */
  const name = (end === (-1)) ? line : line.slice(
    0,
    end,
  );
  return (name === 'Error') || name.endsWith('Error',);
}

/**
 Reads why a launcher that failed did not start its batch, from what it printed.

 The reason is the launcher's own `FAILED TO START:` line when it printed one, then the first line that names an error, then the last
 line that stands on its own. Node ends an uncaught error with its own version and a code frame, so neither the last line of a stack
 nor a closing brace is ever the reason a reader is given.

 @param status - the status the launcher ended with

 @param stdout - what it printed on standard output

 @param stderr - what it printed on standard error

 @returns the reason, on one line

 @example
 ```ts
 const reason = reasonInAFailedLauncher({ status: 1, stdout: '', stderr: 'Error: Cannot find module /x\n    at x\nNode.js v26.13.1\n' },);
 ```
 */
export function reasonInAFailedLauncher({
  status,
  stdout,
  stderr,
}: {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
},): string {
  /**
   Every line either stream printed that stands on its own.
   */
  const candidates = [
    ...stdout.split('\n',),
    ...stderr.split('\n',),
  ].filter(standsOnItsOwnAsAReason,);
  /**
   The launcher's own line for a round that failed to start, which is the reason a reader acts on when it printed one.
   */
  const failedToStart = candidates.find(function isAFailedStart(line,) {
    return line.trim()
      .startsWith('FAILED TO START:',);
  },);
  if (failedToStart !== undefined) {
    return failedToStart.trim();
  }
  /**
   The first line that names an error, which is where a program that could not be run says so.
   */
  const complaint = candidates.find(namesAnError,);
  if (complaint !== undefined) {
    return complaint;
  }
  /**
   The last line that stands on its own, which is where a program that gave up says why.
   */
  const reported = candidates.at(-1,);
  return reported ?? `the launcher ended with status ${String(status,)} and printed nothing a reader can act on`;
}

/**
 What a pass's question to the gate came back as: whether a held batch may start, and the line that says why.
 */
export type GateAnswer = {
  /**
   Whether the gate allows a batch to start this pass.
   */
  readonly yes: boolean;

  /**
   The line that says why, which a pass prints beside the batch it starts or holds.
   */
  readonly why: string;
};

/**
 Asks the gate whether a held batch may start this pass, and reads its answer.

 A gate that could not answer is no gate: the pass holds the queue and says what the gate did, which is the one state a pass may never
 read as "yes". On 2026-12-02 a tool the day-old cleaner had removed was read as a refusal by the session's own script, and eleven
 batches stood unstarted (`gh issue view 6893`).

 @param gate - the gate command

 @param words - the words the gate is given, which name the log and the folder it reads

 @param environment - the environment the gate is given

 @param run - how a command is run, which a test replaces

 @returns the gate's answer and its reason

 @example
 ```ts
 const answer = await gateAnswerOf({ gate: '/pkg/src/say-whether-a-held-batch-may-start-this-pass.ts', words: ['--resume-log=/l'], environment: {}, run: runCommandWithChildProcess },);
 ```
 */
export async function gateAnswerOf({
  gate,
  words,
  environment,
  run,
}: {
  readonly gate: string;
  readonly words: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
  readonly run: (request: {
    readonly command: string;
    readonly words: readonly string[];
    readonly environment: Readonly<Record<string, string>>;
  }) => Promise<CommandOutput>;
},): Promise<GateAnswer> {
  /**
   What the gate printed.
   */
  const asked = await run({
    command: process.execPath,
    words: [
      gate,
      ...words,
    ],
    environment,
  },);
  /**
   The gate's lines, its answer first and its reason after it.
   */
  const lines = asked.stdout
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function saysSomething(line,) {
      return line !== '';
    },);
  if (asked.status !== 0) {
    return {
      yes: false,
      why: `the gate could not answer (${reasonInAFailedLauncher({
        status: asked.status,
        stdout: asked.stdout,
        stderr: asked.stderr,
      },)})`,
    };
  }
  return {
    yes: (lines[0] ?? '') === 'yes',
    why: lines.slice(1,)
      .join(
      ' ',
      ),
  };
}

/**
 Runs the launcher for one held batch, and hands back what it printed and the status it ended with.

 The bound is the pass's own and not the runner's: a launcher waits for its batch's rounds to start, which takes minutes, and the
 bound the runner gives a question of the machine would end it while its batch is starting. A launcher this bound ended is answered
 by `killedByItsOwnBound`, which a pass reads as no failed start.

 @param launcher - the launcher command

 @param words - the words the launcher is given, which name the batch and the runs folder

 @param folder - the checkout the launcher is started in

 @param environment - the environment the launcher is given

 @param timeoutMilliseconds - how long the launcher may run before this pass ends it

 @param run - how a command is run, which a test replaces

 @param command - the program that runs the launcher, which is this Node when the caller names none

 @param wordsBeforeLauncher - words the program takes before the launcher's path, such as `-I` for Python

 @returns what the launcher printed, and the status it ended with

 @example
 ```ts
 const started = await startOneHeldBatch({ launcher: '/pkg/src/start-batches-in-turn-and-say-which-rounds-did-not-start.ts', words: ['--batch=a'], folder: '/repo', environment: {}, timeoutMilliseconds: 3_000_000, run: runCommandWithChildProcess },);
 ```
 */
export async function startOneHeldBatch({
  launcher,
  words,
  folder,
  environment,
  timeoutMilliseconds,
  run,
  command = process.execPath,
  wordsBeforeLauncher = [],
}: {
  readonly launcher: string;
  readonly words: readonly string[];
  readonly folder: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly timeoutMilliseconds: number;
  readonly run: (request: {
    readonly command: string;
    readonly words: readonly string[];
    readonly folder: string;
    readonly environment: Readonly<Record<string, string>>;
    readonly timeoutMilliseconds: number;
  }) => Promise<CommandOutput>;
  readonly command?: string;
  readonly wordsBeforeLauncher?: readonly string[];
},): Promise<CommandOutput> {
  return await run({
    command,
    words: [
      ...wordsBeforeLauncher,
      launcher,
      ...words,
    ],
    folder,
    environment,
    timeoutMilliseconds,
  },);
}

/**
 Reads the lines a pass prints from what the launcher printed: each line of the launcher's own report, in its order, with the empty
 ones left out.

 @param printed - what the launcher printed on standard output

 @returns the lines a pass repeats

 @example
 ```ts
 const lines = launcherLinesOf({ printed: 'starting a (1 rounds; 3 running)\na: 0 of 1 rounds not yet started\n' },);
 ```
 */
export function launcherLinesOf({ printed, }: { readonly printed: string },): readonly string[] {
  return printed.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function saysSomething(line,) {
      return line !== '';
    },);
}
