/**
 Reading Git and GitHub answers for the command that takes a red run's built bundles.

 Imports only `node:` modules, because the command may run on a runner's own Node.

 @module
 */

import {
  type Absence,
  NOTHING_FOUND,
  present,
} from './ci-push-checks-types.ts';

//region Program injection

/**
 What one program run answered.
 */
export type TakePluginBundlesProgramAnswer = {
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Standard output the program wrote.
   */
  readonly stdout: string;
  /**
   Standard error the program wrote.
   */
  readonly stderr: string;
};

/**
 One program run the command asks for.
 */
export type TakePluginBundlesProgramRequest = {
  /**
   The program's name, found on `PATH`.
   */
  readonly file: string;
  /**
   The arguments, with no shell between.
   */
  readonly args: readonly string[];
  /**
   The checkout root the program runs in.
   */
  readonly cwd: string;
};

/**
 Runs one program for the command; tests inject a stand-in, the entry passes the real runner.
 */
export type TakePluginBundlesProgramRunner = (
  request: TakePluginBundlesProgramRequest,
) => Promise<TakePluginBundlesProgramAnswer>;

//endregion Program injection

//region Constants

/**
 Workflow file whose runs are looked for when no run number is given.
 */
export const PUSH_CHECKS_WORKFLOW: string = 'push-checks.yml';

/**
 The events by which only an account that may write to this repository starts a run.

 A pull request is not among them. Anybody can open one, its branch may have any name, and GitHub lists its runs under
 that name: a stranger's branch `main` stands in the same list as this repository's.
 */
export const EVENTS_ONLY_WRITERS_START: readonly string[] = [
  'push',
  'schedule',
  'workflow_dispatch',
];

//endregion Constants

//region Reading program answers

/**
 One JSON answer, read and with the reason it could not be read.
 */
export type ParsedJsonAnswer = {
  /**
   Whether the text was JSON.
   */
  readonly parsed: boolean;
  /**
   The parsed value, when `parsed` is true.
   */
  readonly value: unknown;
  /**
   What went wrong when `parsed` is false.
   */
  readonly reason: string;
};

/**
 Whether one value is a JSON object.

 @param value - value to check

 @returns whether fields may be read from it

 @example
 ```ts
 isRecord({ headSha: 'a'.repeat(40) }); // true
 ```
 */
export function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 A non-empty string field of one JSON object.

 @param record - object to read

 @param field - field name

 @returns the string, or an empty string when the field is absent or not a string

 @example
 ```ts
 textFieldOf({ record: { name: 'run' }, field: 'name' }); // 'run'
 ```
 */
export function textFieldOf({
  record,
  field,
}: {
  readonly record: Readonly<Record<string, unknown>>;
  readonly field: string;
},): string {
  /**
   Value stored at the field.
   */
  const value = record[field];
  return (typeof value) === 'string' ? value : '';
}

/**
 A run identifier field of one JSON object as decimal digits.

 @param record - object to read

 @returns the identifier as text, or an empty string when the field is absent or not a whole number

 @example
 ```ts
 runIdentifierOf({ databaseId: 123 }); // '123'
 ```
 */
export function runIdentifierOf(record: Readonly<Record<string, unknown>>,): string {
  /**
   Value stored at the run identifier field.
   */
  const value = record.databaseId;
  /**
   Whether the value is a positive whole number.
   */
  const wholeNumber = ((typeof value) === 'number')
    && Number.isSafeInteger(value,)
    && (value > 0);
  if (wholeNumber) return String(value,);
  /**
   Whether the value is a decimal string.
   */
  const decimalString = ((typeof value) === 'string') && isRunIdentifier(value,);
  if (decimalString) return value;
  return '';
}

/**
 Whether one text is a run identifier: non-empty decimal digits.

 @param text - text to check

 @returns whether the text may be a run's number

 @example
 ```ts
 isRunIdentifier('123456'); // true
 ```
 */
export function isRunIdentifier(text: string,): boolean {
  if (text === '') return false;
  for (const character of text) {
    /**
     Whether the character is outside the decimal digits.
     */
    const notDecimal = (character < '0') || (character > '9');
    if (notDecimal) return false;
  }
  return true;
}

/**
 Parses a JSON answer into a value, or records why it was not JSON.

 @param text - program standard output

 @returns the parsed value and whether it parsed

 @example
 ```ts
 parsedAnswerOf('{"headSha":"a"}');
 ```
 */
export function parsedAnswerOf(text: string,): ParsedJsonAnswer {
  try {
    return {
      parsed: true,
      value: JSON.parse(text,),
      reason: '',
    };
  }
  catch (error) {
    return {
      parsed: false,
      value: undefined,
      reason: String(error,),
    };
  }
}

//endregion Reading program answers

//region Running Git and GitHub

/**
 Runs one Git command in the checkout and returns its answer when it succeeded.

 @param cwd - checkout root

 @param run - program runner

 @param args - Git arguments

 @returns the answer when the command succeeded, and nothing when it failed

 @example
 ```ts
 await gitAnswerOf({ cwd, run, args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function gitAnswerOf({
  cwd,
  run,
  args,
}: {
  readonly cwd: string;
  readonly run: TakePluginBundlesProgramRunner;
  readonly args: readonly string[];
},): Promise<Absence<TakePluginBundlesProgramAnswer>> {
  /**
   What plain Git answered; Git is never named by an absolute path.
   */
  const answer = await run({
    file: 'git',
    args,
    cwd,
  },);
  return answer.status === 0 ? present(answer,) : NOTHING_FOUND;
}

/**
 The run number's metadata as GitHub answers it.

 @param run - program runner

 @param cwd - checkout root

 @param runIdentifier - the run's number

 @returns its run number, its head commit and the event that started it, or nothing when GitHub refused the read

 @example
 ```ts
 await runMetadataOf({ run, cwd, runIdentifier: '123' });
 ```
 */
export async function runMetadataOf({
  run,
  cwd,
  runIdentifier,
}: {
  readonly run: TakePluginBundlesProgramRunner;
  readonly cwd: string;
  readonly runIdentifier: string;
},): Promise<Absence<{
  readonly runIdentifier: string;
  readonly headSha: string;
  readonly event: string;
}>> {
  /**
   What `gh run view` answered for the run.
   */
  const answer = await run({
    file: 'gh',
    args: [
      'run',
      'view',
      runIdentifier,
      '--json',
      'databaseId,event,headSha',
    ],
    cwd,
  },);
  if (answer.status !== 0) return NOTHING_FOUND;
  /**
   The parsed JSON answer.
   */
  const parsed = parsedAnswerOf(answer.stdout,);
  if (!parsed.parsed) return NOTHING_FOUND;
  /**
   The parsed JSON answer.
   */
  const { value, } = parsed;
  if (!isRecord(value,)) return NOTHING_FOUND;
  /**
   The head commit GitHub reported.
   */
  const headSha = textFieldOf({
    record: value,
    field: 'headSha',
  },);
  /**
   The run identifier GitHub reported, falling back to the requested number.
   */
  const reported = runIdentifierOf(value,);
  if (headSha === '') return NOTHING_FOUND;
  return present({
    runIdentifier: reported === '' ? runIdentifier : reported,
    headSha,
    event: textFieldOf({
      record: value,
      field: 'event',
    },),
  },);
}

//endregion Running Git and GitHub
