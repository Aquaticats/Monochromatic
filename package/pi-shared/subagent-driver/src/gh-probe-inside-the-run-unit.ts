/**
 The program a run's unit runs in a test that asks whether `gh` keeps its login and whether the checkout stays read-only inside the
 unit the launcher builds.

 Why a probe instead of the driver: the driver starts Pi, which spends a provider slot and takes minutes; what this test asks is
 whether `gh` on the unit's `PATH` reaches GitHub as the logged-in account, and whether the checkout is still refused to a write.

 @module
 */

import { execFile, } from 'node:child_process';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 What one attempt answered.
 */
type Attempt = {
  /**
   The status it ended with, which is one only for an attempt that failed without a status of its own.
   */
  readonly status: number;

  /**
   What it printed, or what the write that was refused answered.
   */
  readonly output: string;
};

/**
 The value of one option the unit's words carry, which must be there.

 @param words - the unit's words

 @param option - the option, with its leading dashes

 @returns its value

 @throws Error when the words do not carry it, naming what the probe needs

 @example
 ```ts
 const runFolder = valueOf({ words: process.argv.slice(2,), option: '--run-folder', });
 ```
 */
function valueOf({
  words,
  option,
}: {
  readonly words: readonly string[];
  readonly option: string;
},): string {
  /**
   The word that carries the option, when one does.
   */
  const carrying = words.find(function namesIt(word,) {
    return word.startsWith(`${option}=`,);
  },);
  if (carrying === undefined) {
    throw new Error(`the probe needs ${option}: ${words.join(' ',)}`,);
  }
  return carrying.slice(`${option}=`.length,);
}

/**
 One field a failed command reported, as it was.

 @param failure - what the command threw

 @param name - the field's name

 @returns that field, or nothing when the failure had none

 @example
 ```ts
 const printed = readField({ failure: error, name: 'stderr', });
 ```
 */
function readField({
  failure,
  name,
}: {
  readonly failure: unknown;
  readonly name: string;
},): unknown {
  return (((typeof failure) === 'object') && (failure !== null)) ? Reflect.get(
    failure,
    name,
  ) : undefined;
}

/**
 One text a value holds, when it is a string.

 @param value - what to read

 @returns the text, or empty text when the value is not a string

 @example
 ```ts
 const printed = textOf('User');
 ```
 */
function textOf(value: unknown,): string {
  return ((typeof value) === 'string') ? value : '';
}

/**
 One status a failed command reported.

 @param failure - what the command threw

 @returns that status, or one when it carried none

 @example
 ```ts
 const status = statusOf(failure);
 ```
 */
function statusOf(failure: unknown,): number {
  /**
   What the failure carried where a status would be, which is only a number when the command ended with one.
   */
  const code: unknown = (((typeof failure) === 'object') && (failure !== null)) ? Reflect.get(
    failure,
    'code',
  ) : undefined;
  return ((typeof code) === 'number') ? code : (-1);
}

/**
 Runs one command inside this unit, and reports what it answered.

 @param request - the program, its words and the folder it runs in

 @returns its status and what it printed

 @example
 ```ts
 const attempt = await attemptOf({ command: 'gh', words: ['api', 'user', '--jq', '.type',], folder: '/repo', });
 ```
 */
async function attemptOf({
  command,
  words,
  folder,
}: {
  readonly command: string;
  readonly words: readonly string[];
  readonly folder: string;
},): Promise<Attempt> {
  try {
    /**
     What it answered.
     */
    const answered = await execFileAsync(
      command,
      [...words,],
      {
        cwd: folder,
        encoding: 'utf8',
        timeout: 60_000,
        killSignal: 'SIGKILL',
      },
    );
    return {
      status: 0,
      output: `${answered.stdout}${answered.stderr}`,
    };
  }
  catch (error) {
    return {
      status: statusOf(error,),
      output: `${textOf(readField({
        failure: error,
        name: 'stdout',
      },),)}${textOf(readField({
        failure: error,
        name: 'stderr',
      },),)}${textOf(readField({
        failure: error,
        name: 'message',
      },),)}`,
    };
  }
}

/**
 The words this probe was given, which are the unit's own.
 */
const words = process.argv
  .slice(2,);
/**
 Where the driver would write this run, which this probe writes its report into.
 */
const runFolder = valueOf({
  words,
  option: '--run-folder',
},);
/**
 The worktree or checkout the run works in, where the probe's `gh` runs.
 */
const workingFolder = valueOf({
  words,
  option: '--working-folder',
},);
/**
 The checkout the run must not change, which this test names after the unit's own words.
 */
const checkout = valueOf({
  words,
  option: '--checkout',
},);

/**
 What `gh` on this unit's `PATH` answered when asked who is logged in.
 */
const ghLogin = await attemptOf({
  command: 'gh',
  words: [
    'api',
    'user',
    '--jq',
    '.type',
  ],
  folder: workingFolder,
},);

/**
 Writes one file into the checkout from inside this unit, and reports what the write answered.

 @returns the status and what the operating system said

 @example
 ```ts
 const attempt = await writeIntoCheckout();
 ```
 */
async function writeIntoCheckout(): Promise<Attempt> {
  try {
    await writeFile(
      join(
        checkout,
        'written-by-the-gh-probe.txt',
      ),
      'written\n',
    );
    return {
      status: 0,
      output: 'written\n',
    };
  }
  catch (error) {
    return {
      status: 1,
      output: `${textOf(readField({
        failure: error,
        name: 'code',
      },),)} ${textOf(readField({
        failure: error,
        name: 'message',
      },),)}`.trim(),
    };
  }
}

/**
 What writing into the checkout from inside this unit answered, which must be the operating system's own refusal.
 */
const checkoutWrite = await writeIntoCheckout();

await writeFile(
  join(
    runFolder,
    'gh-probe-report.json',
  ),
  `${JSON.stringify(
    {
      ghLogin,
      checkoutWrite,
    },
    undefined,
    2
  )}\n`,
);
