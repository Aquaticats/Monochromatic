/**
 One rented action of a wrapper branch check: the words its task runs, the branch worktree's own rented-machine script,
 the account-full test, and the masked log file name a step writes.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import type { GuestBackend, } from './mvm-guest-backend.ts';
import { isMissingPathError, } from './native-gate-paths.ts';
import {
  type GateCommandOutcome,
  runGateCommand,
} from './native-gate-run.ts';
import type { BranchEnvironment, } from './native-rented-branch-worktree.ts';

/**
 How long one rented task call may run before its bound stops it, in milliseconds.
 */
export const RENTED_TASK_DEADLINE_MS: number = 10_800_000;

/**
 How many trailing lines of the create log the account-full test adds.
 */
const CREATE_LOG_TAIL_LINES = 3;

/**
 How many characters a filter slug keeps.
 */
const FILTER_SLUG_WIDTH = 60;

/**
 One call of one rented action, with the machine slot's name it runs on.
 */
export type RentedTaskRequest = {
  /**
   The branch's worktree, where its own `native-rented-machine.ts` runs.
   */
  readonly worktree: string;
  /**
   The backend the branch check resolved from its environment, which every `mvm` command and the branch worktree's
   rented-machine script are given.
   */
  readonly backend: GuestBackend;
  /**
   The action word, as the settings and printed line spell it.
   */
  readonly action: string;
  /**
   The machine slot: `r1` for lints, `r2` for tests.
   */
  readonly slot: 'r1' | 'r2';
  /**
   The machine's own name, prefix and slot together.
   */
  readonly machine: string;
  /**
   The filter words the action takes.
   */
  readonly filterWords: readonly string[];
  /**
   The environment the call runs with.
   */
  readonly environment: BranchEnvironment;
};

/**
 The runner that runs one rented action, which a test replaces with its own answers.
 */
export type RentedTaskRunner = (request: RentedTaskRequest,) => Promise<GateCommandOutcome>;

/**
 The script action word one printed action names.

 `test:binary` is the task's own name, while its script takes `test-binary`.

 @param action - the action word the settings and printed line use

 @returns the word the rented machine's script takes

 @example
 ```ts
 scriptActionOf({ action: 'test:binary', }); // 'test-binary'
 ```
 */
export function scriptActionOf({ action, }: { readonly action: string; },): string {
  return action === 'test:binary' ? 'test-binary' : action;
}

/**
 Run one rented action through the branch worktree's own `native-rented-machine.ts`.

 The words are the task's own `run` line: `node bin/native-rented-machine.ts <action> --backend <kind> <machine>` and
 the filter words after the machine's name, in the branch worktree, where `<kind>` is the backend the branch check
 resolved from its environment.

 @param request - the action, backend, machine, filters and environment

 @returns the action's status and both captured streams

 @example
 ```ts
 const answer = await runRentedTaskInWorktree({ worktree: '/work', backend: GUEST_BACKENDS.ovh, action: 'check', slot: 'r1', machine: 'ab-r1', filterWords: [], environment: process.env, });
 ```
 */
export async function runRentedTaskInWorktree(request: RentedTaskRequest,): Promise<GateCommandOutcome> {
  /**
   The branch worktree's rented-machine script.
   */
  const script = join(
    request.worktree,
    'package',
    'git-policy',
    'cli',
    'bin',
    'native-rented-machine.ts',
  );
  /**
   The backend the branch check resolved, whose words and variable every call names.
   */
  const { backend, } = request;
  return await runGateCommand({
    program: process.execPath,
    args: [
      script,
      scriptActionOf({ action: request.action, },),
      ...backend.mvmArgumentWords,
      request.machine,
      ...request.filterWords,
    ],
    deadlineMilliseconds: RENTED_TASK_DEADLINE_MS,
    environment: {
      ...request.environment,
      MVM_BACKEND: backend.kind,
    },
    workingDirectory: request.worktree,
  },);
}

/**
 Read one file as text.

 @param path - the file to read

 @returns its whole text
 */
async function readFileTextOf(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 The output extended with the create log's last lines when the output names the log.

 @param text - the step's combined output

 @param createLogPath - the machine create log's path in the branch worktree

 @param readLog - how the log is read, which a test replaces

 @returns the extended output and whether the output named the create log
 */
async function outputWithCreateLogOf({
  text,
  createLogPath,
  readLog,
}: {
  readonly text: string;
  readonly createLogPath: string;
  readonly readLog: (path: string,) => Promise<string>;
},): Promise<{
  readonly extended: string;
  readonly namedTheLog: boolean;
}> {
  /**
   Whether the output named the create log.
   */
  const namedTheLog = text.includes('mvm-create.log',);
  if (!namedTheLog)
    return {
      extended: text,
      namedTheLog,
    };
  try {
    /**
     The create log's whole text.
     */
    const log = await readLog(createLogPath,);
    /**
     The last lines of the create log.
     */
    const tail = log.trim()
      .split('\n',)
      .slice(-CREATE_LOG_TAIL_LINES,)
      .join('\n',);
    return {
      extended: `${text}${tail}`,
      namedTheLog,
    };
  }
  catch (error) {
    if (!isMissingPathError({ error, },))
      throw error;
    return {
      extended: text,
      namedTheLog,
    };
  }
}

/**
 Whether one failed step's output says the account had no room for a machine.

 The check sums the same test the scratch script read: the account's quota words, and a create log whose last lines hold
 no failure. A log read from the worktree's rented-machine logs folder supplies the last three lines when the output
 names the log file, and a missing log file adds nothing.

 @param text - the step's combined output

 @param createLogPath - the machine create log's path in the branch worktree

 @param readLog - how the log is read, which a test replaces

 @returns whether this failure is the account having no room

 @example
 ```ts
 await accountIsFullOf({ text: 'quota exceeded\n', createLogPath: '/work/create.log', }); // true
 ```
 */
export async function accountIsFullOf({
  text,
  createLogPath,
  readLog = readFileTextOf,
}: {
  readonly text: string;
  readonly createLogPath: string;
  readonly readLog?: (path: string,) => Promise<string>;
},): Promise<boolean> {
  /**
   The output, extended with the create log's last lines when it named the log.
   */
  const {
    extended,
    namedTheLog,
  } = await outputWithCreateLogOf({
    text,
    createLogPath,
    readLog,
  },);
  if (extended.includes('quota exceeded',) || extended.includes('processors are all in use',))
    return true;
  return namedTheLog
    && extended.includes('create step exited',)
    && (!extended.slice(extended.lastIndexOf('mvm-create.log',),)
      .includes('failed:',));
}

/**
 The lower-case slug a step's log file carries for its action.

 @param action - the action word

 @returns the action with every run of non-lowercase characters replaced by a hyphen

 @example
 ```ts
 stepNameSlugOf({ action: 'test:binary', }); // 'test-binary'
 ```
 */
export function stepNameSlugOf({ action }: { readonly action: string; },): string {
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the action's non-lowercase runs become one hyphen, which a character scan would restate; input: one short action word; backtracking: one negated class, so no repetition nests
  return action.replaceAll(
    /[^a-z]+/gu,
    '-',
  );
}

/**
 The slug a step's log file carries for its filter words.

 @param filterWords - the filter words, joined by spaces as the scratch script joined them

 @returns the words with every run of characters other than lowercase letters and underscores replaced by a hyphen, at most
   sixty characters

 @example
 ```ts
 filterSlugOf({ filterWords: ['A::b',], }); // '-b'
 ```
 */
export function filterSlugOf({ filterWords }: { readonly filterWords: readonly string[]; },): string {
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the filter's non-slug runs become one hyphen, which a character scan would restate; input: one short filter word; backtracking: one negated class, so no repetition nests
  return filterWords.join(' ',)
    .replaceAll(
    /[^a-z_]+/gu,
    '-',
    )
    .slice(
    0,
    FILTER_SLUG_WIDTH,
    );
}

/**
 The log file name one step writes, as the scratch script named it.

 @param backendKind - the backend the branch check resolved, whose kind prefixes every log name

 @param letters - the lint machine's two letters, which every log name begins with next

 @param slot - the machine slot

 @param action - the action word

 @param filterWords - the filter words

 @returns the log file's base name

 @example
 ```ts
 stepLogNameOf({ backendKind: 'ovh', letters: 'ab', slot: 'r2', action: 'test', filterWords: ['',], }); // 'ovh-ab-r2-test-.log'
 ```
 */
export function stepLogNameOf({
  backendKind,
  letters,
  slot,
  action,
  filterWords,
}: {
  readonly backendKind: string;
  readonly letters: string;
  readonly slot: 'r1' | 'r2';
  readonly action: string;
  readonly filterWords: readonly string[];
},): string {
  return `${backendKind}-${letters}-${slot}-${stepNameSlugOf({ action, },)}-${filterSlugOf({ filterWords, },)}.log`;
}
