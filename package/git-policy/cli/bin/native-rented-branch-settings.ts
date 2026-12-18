/**
 The settings file one wrapper branch check is given, kept in the shape the scratch script used.

 The file names the branch to check, the two letters of each machine's prefix, the test filters, the tests known to fail
 there, the lints to run, whether both kinds of work share one machine, whether main is merged into the branch first, and
 the landing settings files the branch is handed to when every step is green.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  readFile,
} from 'node:fs/promises';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import { RentedMachineError, } from './native-rented-machine-error.ts';

/**
 The lints a settings file names when it names none.
 */
const DEFAULT_LINTS: readonly string[] = [
  'check',
  'clippy',
];

/**
 The settings one wrapper branch check reads.
 */
export type BranchSettings = {
  /**
   The branch the worktree checks out and pushes before the machines run.
   */
  readonly branch: string;
  /**
   The two lowercase letters of the first machine's prefix, which checks and Clippy run under.
   */
  readonly letters: string;
  /**
   The two lowercase letters of the second machine's prefix, which the tests run under unless one machine is asked for.
   */
  readonly lettersForTests: string;
  /**
   The test-name filters the library target runs, one call per entry; an empty word runs the whole target.
   */
  readonly library: readonly string[];
  /**
   The test-name filters the executable target runs, one call per entry; an empty word runs the whole target.
   */
  readonly program: readonly string[];
  /**
   The patterns of tests known to fail on a rented machine, which do not make a step red.
   */
  readonly known: readonly RegExp[];
  /**
   The landing settings files, relative to the settings file's own folder.
   */
  readonly land: readonly string[];
  /**
   The lint actions run on the lint machine.
   */
  readonly lints: readonly string[];
  /**
   Whether main is merged into the branch before the machines run.
   */
  readonly mergeMain: boolean;
  /**
   Whether the lints and the tests share one machine instead of running on two at once.
   */
  readonly oneMachine: boolean;
};

/**
 Whether a value is a plain object this reader can read fields from.

 @param value - the parsed JSON value

 @returns whether it is a non-array object
 */
function isRecordOf(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Whether a text is exactly two lowercase Latin letters.

 @param text - the candidate letters

 @returns whether the text is two lowercase Latin letters

 @example
 ```ts
 areTwoLowerCaseLetters({ text: 'ab', }); // true
 ```
 */
export function areTwoLowerCaseLetters({ text, }: { readonly text: string; },): boolean {
  if (text.length !== 2)
    return false;
  for (const character of text) {
    if ((character < 'a') || (character > 'z'))
      return false;
  }
  return true;
}

/**
 One field of a settings object as text.

 @param raw - the parsed settings object

 @param key - the field's own name, spaces included

 @returns the text the field holds

 @throws RentedMachineError when the field is absent or holds no text
 */
function textOf({
  raw,
  key,
}: {
  readonly raw: Readonly<Record<string, unknown>>;
  readonly key: string;
},): string {
  /**
   What the field holds.
   */
  const value = raw[key];
  if ((typeof value) !== 'string')
    throw new RentedMachineError(`the settings file needs a text field '${key}' and holds ${JSON.stringify(value,)}`,);
  return value;
}

/**
 One field of a settings object as a list of texts, with a default when the field is absent.

 @param raw - the parsed settings object

 @param key - the field's own name

 @param fallback - the list an absent field means

 @returns the texts the field holds

 @throws RentedMachineError when a present field is not a list of texts
 */
function textListOf({
  raw,
  key,
  fallback = [],
}: {
  readonly raw: Readonly<Record<string, unknown>>;
  readonly key: string;
  readonly fallback?: readonly string[];
},): readonly string[] {
  /**
   What the field holds, absent for a field the file leaves out.
   */
  const value = raw[key];
  if (value === undefined)
    return fallback;
  if ((!Array.isArray(value,)) || (!value.every(function isText(entry: unknown,): boolean {
    return (typeof entry) === 'string';
  },)))
    throw new RentedMachineError(`the settings file needs '${key}' to be a list of texts`,);
  return value as readonly string[];
}

/**
 Whether a field of a settings object holds a yes or a no, with a default when the field is absent.

 @param raw - the parsed settings object

 @param key - the field's own name

 @param fallback - the answer an absent field means

 @returns the answer the field holds

 @throws RentedMachineError when a present field holds anything but a boolean
 */
function booleanOf({
  raw,
  key,
  fallback,
}: {
  readonly raw: Readonly<Record<string, unknown>>;
  readonly key: string;
  readonly fallback: boolean;
},): boolean {
  /**
   What the field holds, absent for a field the file leaves out.
   */
  const value = raw[key];
  if (value === undefined)
    return fallback;
  if ((typeof value) !== 'boolean')
    throw new RentedMachineError(`the settings file needs '${key}' to be true or false`,);
  return value;
}

/**
 One land field, which the file may write as one name or as a list of names.

 @param raw - the parsed settings object

 @returns the landing settings files, in the order the file names them

 @throws RentedMachineError when the field is absent or holds neither text nor a list of texts
 */
function landEntriesOf({ raw, }: { readonly raw: Readonly<Record<string, unknown>>; },): readonly string[] {
  /**
   What the land field holds.
   */
  const value = raw.land;
  if ((typeof value) === 'string')
    return [value,];
  if (Array.isArray(value,) && value.every(function isText(entry: unknown,): boolean {
    return (typeof entry) === 'string';
  },))
    return value as readonly string[];
  throw new RentedMachineError('the settings file needs \'land\' to name one landing settings file or a list of them',);
}

/**
 Read one settings file as text.

 @param settingsPath - the file to read

 @returns its whole text

 @throws RentedMachineError when the file cannot be read
 */
async function settingsTextOf({ settingsPath, }: { readonly settingsPath: string; },): Promise<string> {
  try {
    return await readFile(
      settingsPath,
      'utf8',
    );
  }
  catch (error) {
    throw new RentedMachineError(`the settings file '${settingsPath}' could not be read: ${caughtValueText(error,)}`,);
  }
}

/**
 Parse one settings file's text as JSON.

 @param settingsPath - the file's path, for the refusal

 @param text - the file's whole text

 @returns the parsed JSON value

 @throws RentedMachineError when the text is not JSON
 */
function parsedSettingsOf({
  settingsPath,
  text,
}: {
  readonly settingsPath: string;
  readonly text: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new RentedMachineError(`the settings file '${settingsPath}' is not JSON: ${caughtValueText(error,)}`,);
  }
}

/**
 Read and check one branch check's settings file.

 The shape is the scratch script's own: `branch`, `letters`, `letters for the tests`, `library`, `program`, `known`,
 `land`, `lints`, `merge main` and `one machine`, the optional fields taking the defaults the script gave them.

 @param settingsPath - the settings file to read

 @returns the checked settings

 @throws RentedMachineError when the file cannot be read or parsed, or does not hold the shape the check needs

 @example
 ```ts
 const settings = await branchSettingsOf({ settingsPath: '/tmp/beam.json', });
 ```
 */
export async function branchSettingsOf({
  settingsPath,
}: {
  readonly settingsPath: string;
},): Promise<BranchSettings> {
  /**
   The file's whole text.
   */
  const text = await settingsTextOf({ settingsPath, },);
  /**
   The parsed JSON value, which is checked below before any field is read.
   */
  const parsed = parsedSettingsOf({
    settingsPath,
    text,
  },);
  if (!isRecordOf(parsed,))
    throw new RentedMachineError(`the settings file '${settingsPath}' needs one JSON object`,);
  /**
   The branch this file checks.
   */
  const branch = textOf({
    raw: parsed,
    key: 'branch',
  },);
  if (branch.length === 0)
    throw new RentedMachineError('the settings file names no branch',);
  /**
   The letters of the lint machine's prefix.
   */
  const letters = textOf({
    raw: parsed,
    key: 'letters',
  },);
  /**
   The letters of the test machine's prefix.
   */
  const lettersForTests = textOf({
    raw: parsed,
    key: 'letters for the tests',
  },);
  if ((!areTwoLowerCaseLetters({ text: letters, },)) || (!areTwoLowerCaseLetters({ text: lettersForTests, },)))
    throw new RentedMachineError('the settings file needs \'letters\' and \'letters for the tests\' to each be two lowercase Latin letters',);
  if (letters === lettersForTests)
    throw new RentedMachineError('the settings file needs \'letters\' and \'letters for the tests\' to differ: one prefix holds one machine at a time',);
  /**
   The patterns of tests known to fail there.
   */
  const known = textListOf({
    raw: parsed,
    key: 'known',
  },)
    .map(function patternOf(source: string,): RegExp {
      try {
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the known-failure patterns are read from the settings file at run time, so the pattern is built from its text; input: one pattern and one failed test name; backtracking: the pattern comes from the settings file the user wrote and each name is one short test name
        return new RegExp(
          source,
          'u',
        );
      }
      catch (error) {
        throw new RentedMachineError(`the settings file's known pattern ${JSON.stringify(source,)} is not a regular expression: ${caughtValueText(error,)}`,);
      }
    },);
  return {
    branch,
    letters,
    lettersForTests,
    library: textListOf({
      raw: parsed,
      key: 'library',
    },),
    program: textListOf({
      raw: parsed,
      key: 'program',
    },),
    known,
    land: landEntriesOf({ raw: parsed, },),
    lints: textListOf({
      raw: parsed,
      key: 'lints',
      fallback: DEFAULT_LINTS,
    },),
    mergeMain: booleanOf({
      raw: parsed,
      key: 'merge main',
      fallback: true,
    },),
    oneMachine: booleanOf({
      raw: parsed,
      key: 'one machine',
      fallback: false,
    },),
  };
}
