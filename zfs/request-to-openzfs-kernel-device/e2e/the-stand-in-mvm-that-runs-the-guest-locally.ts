#!/usr/bin/env node
// A stand-in `mvm` whose `exec` runs the guest shell line in a local shell instead of a guest.
//
// What:  answers the verbs the detached-step tests use from a folder under `MVM_STAND_IN_ROOT`: `exec` runs the
//        command line the way `mvm exec` builds it, and controls in that folder make it drop its first connections, name
//        a missing Google Cloud machine, or answer late.
// Why a stand-in: these tests hold how the recipe's detached step behaves when the connection to a guest drops, when
//        the guest is gone and when an answer comes late, which no real rented machine can show reliably in a check.
//        No claim about real `mvm` rests on it; it is a hand-written stand-in.
// The missing-machine line is copied from `package/mvm/cli/src/backend/gcloud/find-machine.ts:113`.

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  appendFile,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

//region Reading the call and its controls

/**
 The shell's usage-refusal status, which this stand-in uses for a malformed call.
 */
const USAGE_REFUSAL_STATUS = 64;

/**
 The pause before a dropped connection goes when the scenario names none.
 */
const DEFAULT_DROP_AFTER_MS = 250;

/**
 Byte value of a carriage return, as a stream carries it.
 */
const CARRIAGE_RETURN_BYTE = 13;

/**
 The folder every control and call log of this run lives in.
 */
const root = process.env
  .MVM_STAND_IN_ROOT
  ?? '';
if (root === '') {
  console.error('stand-in mvm: MVM_STAND_IN_ROOT names no folder',);
  process.exit(USAGE_REFUSAL_STATUS,);
}

/**
 The words this stand-in was started with, after the program's own name.
 */
const args = process.argv
  .slice(2,);

await mkdir(
  root,
  { recursive: true, },
);
await appendFile(
  join(
    root,
    'calls.txt',
  ),
  `${args.join(' ',)
    .replaceAll(
      '\n',
      String.raw`\n`,
    )}\n`,
);

/**
 Reads one control file, or answers empty text when the scenario set none.

 @param name - control file name under {@link root}

 @returns its trimmed text
 */
async function control(name: string,): Promise<string> {
  try {
    return (await readFile(
      join(
        root,
        name,
      ),
      'utf8',
    )).trim();
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return '';
    throw error;
  }
}

//endregion Reading the call and its controls

//region Building the guest shell line

/**
 Quotes one word as a POSIX shell word, as `mvm`'s `shellLineFromWords` does
 (`package/mvm/cli/src/exec-shell.ts`).

 @param word - one word

 @returns it single-quoted with its own quotes escaped
 */
function posixQuotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 The guest shell line one `exec` call carries.

 @param words - the command words after `--`

 @returns one word unchanged, or each word quoted and joined by spaces
 */
function shellLineOf(words: readonly string[],): string {
  /**
   The first word and the remaining words of the call.
   */
  const [only, ...rest] = words;
  if (only === undefined)
    throw new Error('stand-in mvm: exec was given no command word',);
  if (rest.length === 0)
    return only;
  return words
    .map(posixQuotedWord,)
    .join(' ',);
}

//endregion Building the guest shell line

/**
 Where the verb stands among the words this call was given.
 */
const verbIndex = args.indexOf('exec',);

if (verbIndex === (-1)) {
  // The detached-step tests reach only exec; every other verb succeeds without acting.
  process.exit(0,);
}

/**
 The guest name the call names, just after `exec`.
 */
const name = args[verbIndex + 1] ?? '';

/**
 The separator before the command words, after the guest name.
 */
const separatorIndex = args.indexOf(
  '--',
  verbIndex + 2,
);

if (separatorIndex === (-1)) {
  console.error('stand-in mvm: exec names no command after --',);
  process.exit(USAGE_REFUSAL_STATUS,);
}

/**
 The command words the guest shell would read.
 */
const words = args.slice(separatorIndex + 1,);

//region Counting calls

/**
 Path of the file holding how many exec calls this world has answered, this one included.
 */
const callsFile = join(
  root,
  'exec-calls',
);

/**
 How many exec calls this world has answered so far, this one included.
 */
const callNumber = (Number(await control('exec-calls',),) || 0) + 1;
await writeFile(
  callsFile,
  String(callNumber,),
);

//endregion Counting calls

//region Answering as the configured transport

if ((await control('gone',)) === 'yes') {
  // Copied from `package/mvm/cli/src/backend/gcloud/find-machine.ts:113`.
  console.error(`mvm: no Google Cloud machine is named mvm-${name} in the selected zones (us-central1-a): list the machines with \`mvm --backend gcloud list\``,);
  process.exit(1,);
}

/**
 Milliseconds this answer waits before it runs the command, on the first calls only.
 */
const answerLateMs = Number(await control('answer-late-ms',),) || 0;
if ((answerLateMs > 0) && (callNumber === 1))
  await delay(answerLateMs,);

/**
 The guest shell line this call runs.
 */
const shellLine = shellLineOf(words,);

/**
 How many initial exec calls drop their connection.
 */
const dropFirstCalls = Number(await control('drop-first-calls',),) || 0;

if (callNumber <= dropFirstCalls) {
  /**
   How long the attempt runs before its connection drops.
   */
  const dropAfterMs = Number(await control('drop-after-ms',),) || DEFAULT_DROP_AFTER_MS;
  /**
   The local shell whose process group stands for the connection.
   */
  const connection = spawn(
    'sh',
    [
      '-c',
      shellLine,
    ],
    {
      detached: true,
      stdio: [
        'ignore',
        'inherit',
        'inherit',
      ],
    },
  );
  /**
   What its close event carried, resolved once.
   */
  const closed = once(
    connection,
    'close',
  );
  await delay(dropAfterMs,);
  if (connection.pid !== undefined) {
    try {
      process.kill(
        -connection.pid,
        'SIGKILL',
      );
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'ESRCH')))
        throw error;
      // The attempt already ended; the drop still reports a lost connection.
    }
  }
  await closed;
  process.exit(255,);
}

/**
 Whether this answer strips one trailing newline from both streams, as real `mvm exec` did through nano-spawn.
 */
const stripLastNewline = (await control('strip-last-newline',)) === 'yes';
/**
 Reads one stream to its end as bytes.

 @param stream - stream to read

 @returns every byte it wrote
 */
async function readBytes(stream: NodeJS.ReadableStream,): Promise<Buffer> {
  /**
   Bytes read so far, in order.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of stream) {
    if (Buffer.isBuffer(chunk,))
      chunks.push(chunk,);
    else if ((typeof chunk) === 'string')
      chunks.push(Buffer.from(
        chunk,
        'utf8',
      ),);
    else
      throw new Error('stand-in mvm: a stream gave a chunk that is neither text nor bytes',);
  }
  return Buffer.concat(chunks,);
}
/**
 Drops one final newline from a stream answer, as nano-spawn's getOutput does.

 @param bytes - bytes the command wrote

 @returns the bytes without one trailing newline
 */
function withoutLastNewline(bytes: Buffer,): Buffer {
  if (bytes.at(-1,) !== 10)
    return bytes;
  return bytes.subarray(
    0,
    bytes.at(-2,) === CARRIAGE_RETURN_BYTE ? -2 : -1,
  );
}
/**
 The local shell that runs the guest command line.
 */
const ran = spawn(
  'sh',
  [
    '-c',
    shellLine,
  ],
  {
    stdio: [
      'ignore',
      stripLastNewline ? 'pipe' : 'inherit',
      stripLastNewline ? 'pipe' : 'inherit',
    ],
  },
);
/**
 What its close event carried: status first, nothing when a signal ended it.
 */
const closed = once(
  ran,
  'close',
);
if (stripLastNewline) {
  if ((ran.stdout === null) || (ran.stderr === null))
    throw new Error('stand-in mvm: the stripped call has no output streams',);
  /**
   Both streams read before the answer strips its last newline.
   */
  const [stdout, stderr] = await Promise.all([
    readBytes(ran.stdout,),
    readBytes(ran.stderr,),
  ],);
  process.stdout
    .write(withoutLastNewline(stdout,),);
  process.stderr
    .write(withoutLastNewline(stderr,),);
}
/**
 Exit status first, nothing when a signal ended it.
 */
const [code,] = await closed as readonly unknown[];
process.exit(((typeof code) === 'number') ? code : 1,);

//endregion Answering as the configured transport
