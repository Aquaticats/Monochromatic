/**
 Keeping the process that holds a kept connection out of the control group of the
 call that opens it.

 The `ssh` that `ControlPersist` leaves behind stays in the control group of
 whatever started it. When that is a systemd service, systemd ends every process
 of the group as the service ends (`man systemd.kill`, `KillMode=control-group`),
 and with them a connection other programs' commands are travelling. So the
 opener starts in a transient scope of its own (`man systemd-run`, `--scope`)
 wherever the account's user manager answers, and as it would without one
 elsewhere.

 @module
 */

import {
  createHash,
  randomUUID,
} from 'node:crypto';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  isAbsolute,
  join,
} from 'node:path';

import nanoSpawn from 'nano-spawn';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { writeCacheFileIntoPlace, } from '../write-cache-file-into-place.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Longest the question whether a scope can be made may take, as long as the one
 about a kept connection: a user manager that does not answer must not hold the
 call.
 */
const SCOPE_QUESTION_TIMEOUT_MS = 5_000;

/**
 What `systemd-run` is told of every scope. `--expand-environment=no` keeps a `$`
 in a word of `ssh` as it is.
 */
const SCOPE_OPTIONS: readonly string[] = [
  '--user',
  '--scope',
  '--collect',
  '--quiet',
  '--expand-environment=no',
];

/**
 Folder under the account's runtime folder holding the remembered answers,
 beside the sockets the kept connections stand in.
 */
const SCOPE_ANSWER_FOLDER_NAME = 'mvm-host-ssh';

/**
 First characters of the SHA-256 of the environment settings a remembered answer
 belongs to.
 */
const SCOPE_ANSWER_HASH_CHARACTERS = 12;

/**
 First characters of a remembered answer file's name.
 */
const SCOPE_ANSWER_FILE_PREFIX = 'scope-';

/**
 Last characters of a remembered answer file's name.
 */
const SCOPE_ANSWER_FILE_SUFFIX = '.answer';

/**
 Text a remembered answer holds when a scope can be made.
 */
const SCOPE_ANSWER_YES = 'yes';

/**
 Text a remembered answer holds when no scope can be made.
 */
const SCOPE_ANSWER_NO = 'no';

/**
 Sentinel saying the environment names no absolute runtime folder where the
 answer could be remembered.
 */
const NO_SCOPE_ANSWER_PATH: unique symbol = Symbol('scope answer path absent: environment names no absolute runtime folder',);

/**
 Sentinel saying no readable scope answer was remembered.
 */
const NO_REMEMBERED_SCOPE_ANSWER: unique symbol = Symbol('stored scope capability absent: no readable file stands in the runtime folder',);

/**
 Answers of the scope question, by the environment settings it reads, so one
 process asks the user manager once.
 */
const SCOPE_QUESTION_ANSWERS = new Map<string, Promise<boolean>>();

/**
 Path under the runtime folder that remembers one scope question's answer, or
 {@link NO_SCOPE_ANSWER_PATH} when the environment names no absolute runtime
 folder.

 @param environment - environment whose runtime folder holds the answer

 @param key - settings that decide the answer

 @returns path of the answer file, or the no-path sentinel
 */
function scopeAnswerPathOf({
  environment,
  key,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly key: string;
},): string | typeof NO_SCOPE_ANSWER_PATH {
  /**
   Runtime folder the account named, empty text when absent.
   */
  const runtime = environment.XDG_RUNTIME_DIR ?? '';
  if ((runtime === '') || (!isAbsolute(runtime,)))
    return NO_SCOPE_ANSWER_PATH;
  /**
   Whole digest of the settings this answer belongs to.
   */
  const digestText = createHash('sha256',)
    .update(key,)
    .digest('hex',);
  /**
   First characters of that digest, naming the file.
   */
  const digest = digestText.slice(
    0,
    SCOPE_ANSWER_HASH_CHARACTERS,
  );
  return join(
    runtime,
    SCOPE_ANSWER_FOLDER_NAME,
    `${SCOPE_ANSWER_FILE_PREFIX}${digest}${SCOPE_ANSWER_FILE_SUFFIX}`,
  );
}

/**
 Reads the answer another process remembered, or {@link NO_REMEMBERED_SCOPE_ANSWER}
 when none stands or the file holds no whole answer.

 @param path - path of the remembered answer file

 @returns remembered answer, or the no-answer sentinel when unreadable or malformed
 */
async function rememberedScopeAnswer(path: string,): Promise<boolean | typeof NO_REMEMBERED_SCOPE_ANSWER> {
  try {
    /**
     Answer text without surrounding whitespace.
     */
    const text = (await readFile(
      path,
      'utf8',
    )).trim();
    if (text === SCOPE_ANSWER_YES)
      return true;
    if (text === SCOPE_ANSWER_NO)
      return false;
    return NO_REMEMBERED_SCOPE_ANSWER;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    tagged({
      tag: rememberedScopeAnswer.name,
      l,
    },)
      .debug(`no remembered scope answer was read: ${caughtValueText(error,)}`,);
    return NO_REMEMBERED_SCOPE_ANSWER;
  }
}

/**
 Remembers an answer under the runtime folder for every process that follows.

 @param answer - whether a scope can be made

 @param path - path of the remembered answer file
 */
async function rememberScopeAnswer({
  answer,
  path,
}: {
  readonly answer: boolean;
  readonly path: string;
},): Promise<void> {
  try {
    await mkdir(
      dirname(path,),
      {
        mode: 0o700,
        recursive: true,
      },
    );
    await writeCacheFileIntoPlace({
      destPath: path,
      replace: false,
      write: async function writeAnswer(temporaryPath: string,): Promise<void> {
        await writeFile(
          temporaryPath,
          `${answer ? SCOPE_ANSWER_YES : SCOPE_ANSWER_NO}\n`,
        );
      },
    },);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    tagged({
      tag: rememberScopeAnswer.name,
      l,
    },)
      .debug(`no scope answer was remembered: ${caughtValueText(error,)}`,);
  }
}

/**
 Tells whether a scope can be made in one environment, asking at most once per
 process for the same settings.

 @param environment - environment the command will run in

 @returns whether a scope can be made
 */
async function scopeCanBeMade(environment: Readonly<NodeJS.ProcessEnv>,): Promise<boolean> {
  /**
   Environment settings the question depends on.
   */
  const key = JSON.stringify([
    environment.PATH ?? '',
    environment.XDG_RUNTIME_DIR ?? '',
    environment.DBUS_SESSION_BUS_ADDRESS ?? '',
  ],);
  /**
   Answer already asked in this process, when any.
   */
  const inProcess = SCOPE_QUESTION_ANSWERS.get(key,);
  if (inProcess !== undefined)
    return await inProcess;
  /**
   One question to the user manager, or the answer a process before this one
   remembered under the runtime folder.
   */
  const answer = (async function ask(): Promise<boolean> {
    /**
     Path that carries the answer to processes that follow, when one may.
     */
    const path = scopeAnswerPathOf({
      environment,
      key,
    },);
    if (path !== NO_SCOPE_ANSWER_PATH) {
      /**
       Answer read from another process, when one stands.
       */
      const onDisk = await rememberedScopeAnswer(path,);
      if (onDisk !== NO_REMEMBERED_SCOPE_ANSWER)
        return onDisk;
    }
    /**
     Whether the user manager made a scope for the question.
     */
    let canMakeScope = false;
    try {
      await nanoSpawn(
        'systemd-run',
        [
          ...SCOPE_OPTIONS,
          '--',
          'true',
        ],
        {
          env: environment,
          killSignal: 'SIGKILL',
          stdin: 'ignore',
          timeout: SCOPE_QUESTION_TIMEOUT_MS,
        },
      );
      canMakeScope = true;
    }
    catch (error: unknown) {
      tagged({
        tag: ownScopeWords.name,
        l,
      },)
        .debug(`the connection stands in this call's control group, no scope can be made: ${caughtValueText(error,)}`,);
    }
    if (path !== NO_SCOPE_ANSWER_PATH)
      await rememberScopeAnswer({
        answer: canMakeScope,
        path,
      },);
    return canMakeScope;
  })();
  SCOPE_QUESTION_ANSWERS.set(
    key,
    answer,
  );
  return await answer;
}

/**
 The words to put before a command so that it runs in a scope of its own, or none
 where no scope can be made: no `systemd-run`, no user manager, or one that
 refuses. A `true` is run in a scope first, so that nothing is lost by the
 refusal.

 @param environment - environment the command will run in

 @param unitPrefix - name of what the scope holds, first part of its unit name

 @returns `systemd-run` and its words, or an empty list

 @example
 ```ts
 const [executable, ...args] = [...await ownScopeWords({ environment: process.env, unitPrefix: 'mvm-host-ssh' }), 'ssh', '-V'];
 ```
 */
export async function ownScopeWords({
  environment,
  unitPrefix,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly unitPrefix: string;
},): Promise<readonly string[]> {
  if (!await scopeCanBeMade(environment,))
    return [];
  return [
    'systemd-run',
    ...SCOPE_OPTIONS,
    // A name that says what it holds in `systemctl --user`.
    `--unit=${unitPrefix}-${randomUUID()}`,
    '--',
  ];
}
