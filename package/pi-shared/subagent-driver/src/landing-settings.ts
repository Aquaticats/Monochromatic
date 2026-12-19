/**
 The settings file one landing reads: `find`, `subject`, `body`, `checks`, `note`, `close`, `leave` and the optional `after`
 commands of a line of landings. The shape is the one the session's scratch scripts read, so the session moves to this command
 by changing only the command it runs.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { isRecord, } from './read-pi-fields.ts';

/**
 How many leading lines of a conflict list the branch line carries.
 */
const CONFLICT_LINES_SHOWN = 6;

/**
 A settings file this command cannot read.
 */
export class LandingSettingsError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'LandingSettingsError';
}

/**
 What one landing was asked to do.
 */
export type LandingSettings = {
  /**
   The text a branch's name must hold, which selects the one branch to land.
   */
  readonly find: string;

  /**
   The merge commit's subject line.
   */
  readonly subject: string;

  /**
   The merge commit's body.
   */
  readonly body: string;

  /**
   The tasks to run after the merge, before the root `check:files` task.
   */
  readonly checks: readonly string[];

  /**
   Issues to comment on, by number, once every check is green.
   */
  readonly note: Readonly<Record<string, string>>;

  /**
   Issues to close as completed, by number, once every check is green.
   */
  readonly close: Readonly<Record<string, string>>;

  /**
   Issues a report named that stay as they are, kept in the settings' shape even though this command settles no report.
   */
  readonly leave: readonly (string | number)[];

  /**
   Commands a line of landings runs in the main checkout after a landing, each as its own argument words.
   */
  readonly after: readonly (readonly string[])[];
};

/**
 Reads a record of text values, such as the `note` map.

 @param value - what the settings file held and the field's name, for the error
 
 @param name - one of the fields the request names.

 @returns the record, empty when the file held nothing

 @throws LandingSettingsError when the field is not an object of text values

 @example
 ```ts
 const note = textRecordOf({ value: { '1': 'a note', }, name: 'note', },);
 ```
 */
function textRecordOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): Readonly<Record<string, string>> {
  if (value === undefined) {
    return {};
  }
  if (!isRecord(value,)) {
    throw new LandingSettingsError(`the settings file's ${name} must be an object of issue numbers and their texts.`,);
  }
  /**
   The record being built, checked field by field.
   */
  const record: Record<string, string> = {};
  for (const [key, text,] of Object.entries(value,)) {
    if ((typeof text) !== 'string') {
      throw new LandingSettingsError(`the settings file's ${name} holds a value for ${key} that is not text.`,);
    }
    record[key] = text;
  }
  return record;
}

/**
 Reads a list of text values, such as `checks`.

 @param value - what the settings file held and the field's name, for the error
 
 @param name - one of the fields the request names.

 @returns the list, empty when the file held nothing

 @throws LandingSettingsError when the field is not a list of text values

 @example
 ```ts
 const checks = textListOf({ value: ['pkg:test:unit',], name: 'checks', },);
 ```
 */
function textListOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): readonly string[] {
  if (value === undefined) {
    return [];
  }
  if (!Array.isArray(value,)) {
    throw new LandingSettingsError(`the settings file's ${name} must be a list of texts.`,);
  }
  /**
   The texts read from the list.
   */
  const texts: string[] = [];
  for (const item of value) {
    if ((typeof item) !== 'string') {
      throw new LandingSettingsError(`the settings file's ${name} holds an entry that is not text.`,);
    }
    texts.push(item,);
  }
  return texts;
}

/**
 Reads a list of issue numbers or their texts, such as `leave`.

 @param value - what the settings file held and the field's name, for the error
 
 @param name - one of the fields the request names.

 @returns the list, empty when the file held nothing

 @throws LandingSettingsError when the field is not a list of numbers or texts

 @example
 ```ts
 const leave = idListOf({ value: [6318, '6743',], name: 'leave', },);
 ```
 */
function idListOf({
  value,
  name,
}: {
  readonly value: unknown;
  readonly name: string;
},): readonly (string | number)[] {
  if (value === undefined) {
    return [];
  }
  if (!Array.isArray(value,)) {
    throw new LandingSettingsError(`the settings file's ${name} must be a list of issue numbers or texts.`,);
  }
  /**
   The issue numbers and texts read from the list.
   */
  const ids: (string | number)[] = [];
  for (const item of value) {
    if ((((typeof item) !== 'string') && ((typeof item) !== 'number'))) {
      throw new LandingSettingsError(`the settings file's ${name} holds an entry that is neither a number nor text.`,);
    }
    ids.push(item,);
  }
  return ids;
}

/**
 Reads the `after` commands of a specification.

 @param value - what the settings file held

 @returns one list of argument words per command

 @throws LandingSettingsError when an entry is not a nonempty list of text values

 @example
 ```ts
 const after = afterCommandsOf([['pants', '--no-pantsd', 'export-codegen', '//package/x:test',],],);
 ```
 */
function afterCommandsOf(value: unknown,): readonly (readonly string[])[] {
  if (value === undefined) {
    return [];
  }
  if (!Array.isArray(value,)) {
    throw new LandingSettingsError('the settings file\'s after must be a list of commands.',);
  }
  /**
   The commands read from the list.
   */
  const commands: string[][] = [];
  for (const command of value) {
    if ((!Array.isArray(command)) || (command.length === 0)) {
      throw new LandingSettingsError('each entry of the settings file\'s after must be a nonempty list of argument words.',);
    }
    /**
     The argument words of this command.
     */
    const words: string[] = [];
    for (const word of command) {
      if ((typeof word) !== 'string') {
        throw new LandingSettingsError('an entry of the settings file\'s after holds an argument that is not text.',);
      }
      words.push(word,);
    }
    commands.push(words,);
  }
  return commands;
}

/**
 Reads one required text field of the settings.

 @param object - the settings object and the field's name
 
 @param name - one of the fields the request names.

 @returns the field's text

 @throws LandingSettingsError when the field is missing, empty or not text

 @example
 ```ts
 const find = requiredTextFieldOf({ object: { find: 'feat/x', }, name: 'find', },);
 ```
 */
function requiredTextFieldOf({
  object,
  name,
}: {
  readonly object: Readonly<Record<string, unknown>>;
  readonly name: string;
},): string {
  /**
   What the settings object holds under the field's name.
   */
  const value = object[name];
  if (((typeof value) !== 'string') || (value === '')) {
    throw new LandingSettingsError(`the settings file's ${name} is required and must be nonempty text.`,);
  }
  return value;
}

/**
 Parses the settings JSON, turning a parse failure into this command's error.

 @param text - the settings file's text

 @returns what the JSON parsed as

 @throws LandingSettingsError when the text is not JSON

 @example
 ```ts
 const value = parsedJsonOf('{"find":"feat/x",}',);
 ```
 */
function parsedJsonOf(text: string,): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new LandingSettingsError(`the settings file is not JSON: ${caughtValueText(error,)}`,);
  }
}

/**
 Reads the settings file a landing was given.

 @param text - the file's text, as JSON

 @returns what the landing was asked to do

 @throws LandingSettingsError when the text is not JSON or does not hold the settings this command reads

 @example
 ```ts
 const settings = parseLandingSettings({ text: '{"find":"feat/x","subject":"s","body":"b"}', },);
 ```
 */
export function parseLandingSettings({ text, }: { readonly text: string },): LandingSettings {
  /**
   What the settings file's JSON parsed as.
   */
  const value = parsedJsonOf(text,);
  if (!isRecord(value,)) {
    throw new LandingSettingsError('the settings file must hold one JSON object.',);
  }
  return {
    find: requiredTextFieldOf({
      object: value,
      name: 'find',
    },),
    subject: requiredTextFieldOf({
      object: value,
      name: 'subject',
    },),
    body: requiredTextFieldOf({
      object: value,
      name: 'body',
    },),
    checks: textListOf({
      value: value.checks,
      name: 'checks',
    },),
    note: textRecordOf({
      value: value.note,
      name: 'note',
    },),
    close: textRecordOf({
      value: value.close,
      name: 'close',
    },),
    leave: idListOf({
      value: value.leave,
      name: 'leave',
    },),
    after: afterCommandsOf(value.after,),
  };
}

/**
 Keeps the conflict lines the branch line carries, no more than the scratch scripts showed.

 @param conflictLines - every conflict line a merge check printed

 @returns at most the first {@link CONFLICT_LINES_SHOWN} lines

 @example
 ```ts
 const shown = conflictLinesShownOf(['a.ts', 'b.ts',],);
 ```
 */
export function conflictLinesShownOf(conflictLines: readonly string[],): readonly string[] {
  return conflictLines.slice(
    0,
    CONFLICT_LINES_SHOWN,
  );
}
