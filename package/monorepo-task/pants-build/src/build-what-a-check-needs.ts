#!/usr/bin/env node
/**
 Runs the builds a check needs, each once for each run of Pants however many checks ask for it.

 Pants runs everything a check depends on before it asks whether the check has to run at all. With builds among it, a
 push that changed nothing cost 190 processor minutes on 2027-01-02. So a check depends on the files its builds read, and
 its command begins with this program (`what-a-check-is.py`), which lets Pants run the build here.

 ```sh
 # as the command of a check begins, and by hand
 node build-what-a-check-needs.ts //package/a/b:build && …
 ```

 It prints nothing when all is well, and the output of the build when one failed.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  mkdir,
  readdir,
  readFile,
  rm,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

/**
 Name of the program whose run the builds belong to.
 */
const PANTS = 'pants';

/**
 Words of a command line in which Pants can stand: itself, or after the Python that runs it and that Python's option.
 */
const WORDS_THAT_CAN_NAME_PANTS = 3;

/**
 Place of the parent in `/proc/<number>/stat`, counted from after the name of the process.
 */
const PARENT = 1;

/**
 Place of the time the process started, counted the same way.
 */
const STARTED = 19;

/**
 How often a build is tried whose holder was killed before it had an answer.
 */
const TRIES = 3;

/**
 What the holder of a build's lock does: nothing when the build has an answer, otherwise build and write the answer down.
 The kernel gives the lock back when the holder dies, and the next one finds no answer and builds.
 */
const BUILD_WITHOUT_AN_ANSWER = [
  '[ -e "$1.status" ] && exit 0',
  'pants --no-pantsd --no-watch-filesystem export-codegen "$2" > "$1.output" 2>&1',
  'echo $? > "$1.new"',
  'mv "$1.new" "$1.status"',
].join('\n',);

/**
 What tells one process from every other, also from a later one with the same number.
 */
type Identity = {
  readonly parent: string;
  readonly started: string;
};

/**
 Tells a missing file or process from every other fault.

 @param error - what was caught

 @returns whether it says that nothing is there
 */
function isGone(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && ((error.code === 'ENOENT') || (error.code === 'ESRCH'));
}

/**
 Reads who a process is.

 @param number - its number

 @returns parent and start time, both empty when it is gone
 */
async function identityOf(number: string,): Promise<Identity> {
  try {
    /**
     The line the kernel writes.
     */
    const line = await readFile(
      `/proc/${number}/stat`,
      'utf8',
    );
    /**
     Its words after the name of the process, which is in parentheses and can hold spaces.
     */
    const words = line.slice(line.lastIndexOf(') ',) + 2,)
      .split(' ',);
    return {
      parent: words[PARENT] ?? '',
      started: words[STARTED] ?? '',
    };
  }
  catch (error) {
    // The process ended, which is an answer and no fault.
    if (!isGone(error,)) throw error;
    return {
      parent: '',
      started: '',
    };
  }
}

/**
 Looks for Pants from a process upwards.

 @param number - process to begin with

 @returns number and start time of the nearest Pants, or nothing when there is none
 */
async function pantsFrom(number: string,): Promise<string> {
  /**
   The process looked at.
   */
  const identity = await identityOf(number,);
  if (identity.started === '') return '';
  /**
   First words of the command it was started with.
   */
  const words = (await readFile(
    `/proc/${number}/cmdline`,
    'utf8',
  )).split('\0',)
    .slice(
    0,
    WORDS_THAT_CAN_NAME_PANTS,
    );
  return words.some(function isPants(word,): boolean {
    return basename(word,) === PANTS;
  },)
    ? `${number}-${identity.started}`
    : await pantsFrom(identity.parent,);
}

/**
 Names the run of Pants this process belongs to. Started by hand, every call is a run of its own.

 @returns number and start time of the nearest Pants above, or of this process
 */
async function nameOfTheRun(): Promise<string> {
  /**
   This process.
   */
  const number = String(process.pid,);
  return (await pantsFrom(number,)) || `${number}-${(await identityOf(number,)).started}`;
}

/**
 Makes the folder that holds the answers of this run, and removes those of runs that are over.

 @returns its path
 */
async function folderOfTheRun(): Promise<string> {
  /**
   Where every run has its folder. The system empties it when the person signs out.
   */
  const runs = join(
    process.env
      .XDG_RUNTIME_DIR
      ?? '.cache',
    'builds-of-pants-runs',
  );
  /**
   This run's own.
   */
  const folder = join(
    runs,
    await nameOfTheRun(),
  );
  /**
   Undefined when another check of this run made it before.
   */
  const made = await mkdir(
    folder,
    { recursive: true, },
  );
  if (made === undefined) return folder;
  await Promise.all((await readdir(runs,)).map(async function removeWhenOver(name,) {
    /**
     Process of Pants whose run the folder belongs to, and when it started.
     */
    const [
      number = '',
      started,
    ] = name.split('-',);
    if ((await identityOf(number,)).started !== started) {
      await rm(
        join(
          runs,
          name,
        ),
        {
          force: true,
          recursive: true,
        },
      );
    }
  },),);
  return folder;
}

/**
 Asks whether a file is there.

 @param path - the file

 @returns whether it is
 */
async function isThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    // That it is not there is the answer asked for.
    if (!isGone(error,)) throw error;
    return false;
  }
}

/**
 Sees to it that a build has an answer in this run.

 @param address - Pants address of the build

 @param folder - where this run keeps its answers

 @param triesLeft - how often it may still be started

 @returns what to tell a person when the build failed, otherwise nothing
 */
async function complaintAbout({
  address,
  folder,
  triesLeft,
}: {
  readonly address: string;
  readonly folder: string;
  readonly triesLeft: number;
},): Promise<string> {
  /**
   Start of the names of this build's files.
   */
  const files = join(
    folder,
    encodeURIComponent(address,),
  );
  if (!(await isThere(`${files}.status`,))) {
    if (triesLeft === 0) return `The check did not run, because the build ${address} it needs was killed each time.`;
    // Nobody has built it in this run, or somebody is at it. Then the lock is waited for.
    await once(
      spawn(
        'flock',
        [
          `${files}.lock`,
          'sh',
          '-c',
          BUILD_WITHOUT_AN_ANSWER,
          'sh',
          files,
          address,
        ],
        { stdio: 'inherit', },
      ),
      'exit',
    );
    return await complaintAbout({
      address,
      folder,
      triesLeft: triesLeft - 1,
    },);
  }
  /**
   Status the build ended with.
   */
  const status = (await readFile(
    `${files}.status`,
    'utf8',
  )).trim();
  return (status === '0') ? '' : `${await readFile(
    `${files}.output`,
    'utf8',
  )}
The check did not run, because the build ${address} it needs ended with status ${status}. Its output stands before this line.
To run it alone: pants --no-pantsd export-codegen ${address}`;
}

/**
 Where this run keeps its answers.
 */
const folder = await folderOfTheRun();
for (const address of process.argv
  .slice(2,)) {
  /**
   Nothing when the build went well.
   */
  // oxlint-disable-next-line no-await-in-loop -- a later build can read what an earlier one wrote
  const complaint = await complaintAbout({
    address,
    folder,
    triesLeft: TRIES,
  },);
  if (complaint !== '') {
    console.log(complaint,);
    process.exitCode = 1;
    break;
  }
}
