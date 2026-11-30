/**
 Reads one gate's answers back from the folder its own log path names, refusing a record that cannot be read.

 `native:gate:verdict` prints what this reads beside the gate's own verdict, and it never looks for the newest folder:
 the folder's name is the gate's own unit name, which carries the commit the gate was moved to, so a run that belongs to
 another gate, or to another commit, is never read as this gate's answer
 (`bin/native-check-answers.ts`, "Where one gate's answers lie").

 A record is written as a file of its own and moved into place, so a reader sees it as it stood before or as it stands
 after one write, and never a half-written one. A record that is there and cannot be read is a refusal that names the
 file, because an answer nobody can read is not an answer nobody gave.
 */
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { NativeGateError, } from './native-gate-error.ts';
import { isMissingPathError, } from './native-gate-paths.ts';
import {
  type AnswersEnd,
  type CheckAnswer,
  type GateCheckAnswers,
  type NamedCheck,
  answerFileNameOf,
  answersDirectoryOf,
  endedAnswerFileName,
  startedAnswerFileName,
} from './native-check-answers.ts';

//region What one record's file says

/**
 What reading one record's file found: its text, or that nothing has written it.

 The absence is a case of its own rather than a nullish value, so a caller says in its own words what a record that is
 not there means.
 */
type RecordText =
  | {
    /**
     Marks a record nothing has written yet.
     */
    readonly kind: 'missing';
  }
    | {
    /**
     Marks a record that is there.
     */
      readonly kind: 'read';
    /**
     What the record holds.
     */
      readonly text: string;
    };

/**
 Reads one record's file, or answers that it is not there.

 @param path - the file to read

 @returns the file's text, or that it is not there

 @throws NativeGateError when the file is there and cannot be read

 @example
 ```ts
 await readRecordText({ path: '/l/gpc-gate-a-ts-checks/started.json' });
 ```
 */
async function readRecordText({ path }: { readonly path: string; }): Promise<RecordText> {
  try {
    return {
      kind: 'read',
      text: await readFile(
        path,
        'utf8',
      ),
    };
  }
  catch (error) {
    if (isMissingPathError({ error, }))
      return { kind: 'missing', };
    throw new NativeGateError(
      `the record ${path} is there and could not be read: ${String(error)}`,
      { cause: error, }
    );
  }
}

/**
 Tells whether a parsed JSON value is an object whose named fields can be read.

 @param value - a value `JSON.parse` produced

 @returns true when the value is a JSON object

 @example
 ```ts
 isObjectRecord(JSON.parse('{}')); // true
 ```
 */
function isObjectRecord(value: unknown): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value));
}

/**
 Parses one record's text as an object.

 @param text - the file's text

 @param path - the file it came from, for the refusal

 @returns the record, with its fields read by the callers that know them

 @throws NativeGateError when the text is not a JSON object

 @example
 ```ts
 parseRecord({ text: '{}\n', path: '/l/started.json' });
 ```
 */
function parseRecord({
  text,
  path,
}: {
  readonly text: string;
  readonly path: string;
}): Readonly<Record<string, unknown>> {
  /**
   What the text parses to.
   */
  const parsed = parsedValueOf({
    text,
    path,
  });
  if (!isObjectRecord(parsed))
    throw new NativeGateError(`the record ${path} is not a JSON object, so what it says cannot be read.`);
  return parsed;
}

/**
 Parses one record's text, refusing in this module's own words when the text is not JSON.

 @param text - the file's text

 @param path - the file it came from, for the refusal

 @returns the value the text parses to

 @throws NativeGateError when the text is not JSON

 @example
 ```ts
 parsedValueOf({ text: '{}', path: '/l/started.json' });
 ```
 */
function parsedValueOf({
  text,
  path,
}: {
  readonly text: string;
  readonly path: string;
}): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new NativeGateError(
      `the record ${path} is not JSON, so what it says cannot be read: ${String(error)}`,
      { cause: error, }
    );
  }
}

/**
 Reads one text field of a record.

 @param record - the record

 @param name - the field's name

 @param path - the file it came from, for the refusal

 @returns the field's text

 @throws NativeGateError when the field is missing or holds anything but text

 @example
 ```ts
 textFieldOf({ record, name: 'gate', path });
 ```
 */
function textFieldOf({
  record,
  name,
  path,
}: {
  readonly record: Readonly<Record<string, unknown>>;
  readonly name: string;
  readonly path: string;
}): string {
  /**
   What the field holds.
   */
  const value = record[name];
  if ((typeof value) !== 'string')
    throw new NativeGateError(`the record ${path} holds no text in its "${name}" field, so what it says cannot be read.`);
  return value;
}

/**
 Reads the checks a start record names.

 @param record - the start record

 @param path - the file it came from, for the refusal

 @returns the checks, in the order the record lists them

 @throws NativeGateError when the list is missing or holds an entry this cannot read

 @example
 ```ts
 checksFieldOf({ record, path });
 ```
 */
function checksFieldOf({
  record,
  path,
}: {
  readonly record: Readonly<Record<string, unknown>>;
  readonly path: string;
}): readonly NamedCheck[] {
  /**
   What the field holds.
   */
  const value = record.checks;
  if (!Array.isArray(value))
    throw new NativeGateError(`the record ${path} names no list of checks, so which checks it started cannot be read.`);
  return value.map(function checkOf(entry: unknown): NamedCheck {
    if (!isObjectRecord(entry))
      throw new NativeGateError(`the record ${path} names a check that is not an object, so what it started cannot be read.`);
    /**
     The entry's own fields, which the guard above proved an object.
     */
    const fields = entry;
    return {
      task: textFieldOf({
        record: fields,
        name: 'task',
        path,
      }),
      label: textFieldOf({
        record: fields,
        name: 'label',
        path,
      }),
    };
  });
}

//endregion What one record's file says

//region Reading one gate's answers

/**
 Reads how the run of a gate's checks ended, once it has an end record.

 @param path - the end record's path

 @returns how the run ended, which is that it has not ended while nothing wrote the record

 @throws NativeGateError when the record is there and holds no whole-number status

 @example
 ```ts
 await endedOf({ path: join(directory, endedAnswerFileName) });
 ```
 */
async function endedOf({ path }: { readonly path: string; }): Promise<AnswersEnd> {
  /**
   The record's text, absent while the run has not ended.
   */
  const recordText = await readRecordText({ path, });
  if (recordText.kind === 'missing')
    return { kind: 'running', };
  /**
   What the record holds.
   */
  const record = parseRecord({
    text: recordText.text,
    path,
  });
  /**
   What its status field holds.
   */
  const { status, } = record;
  if (((typeof status) !== 'number') || (!Number.isInteger(status)))
    throw new NativeGateError(`the record ${path} holds no whole-number status, so how the run ended cannot be read.`);
  return {
    kind: 'ended',
    status,
  };
}

/**
 What reading one check's answer found: the answer, or that the check has not answered.
 */
type AnswerAt =
  | {
    /**
     Marks a check that has not answered.
     */
    readonly kind: 'missing';
  }
    | {
    /**
     Marks a check whose answer is there.
     */
      readonly kind: 'answered';
    /**
     What the check's answer says.
     */
      readonly answer: CheckAnswer;
    };

/**
 Reads one check's answer.

 @param path - the answer file's path

 @returns the answer, or that the check has not answered

 @throws NativeGateError when the file is there and cannot be read as an answer

 @example
 ```ts
 await answerAt({ path: join(directory, 'package-git-policy-cli-test-unit.json') });
 ```
 */
async function answerAt({ path }: { readonly path: string; }): Promise<AnswerAt> {
  /**
   The file's text, absent while the check has not answered.
   */
  const recordText = await readRecordText({ path, });
  if (recordText.kind === 'missing')
    return { kind: 'missing', };
  /**
   What the answer holds.
   */
  const record = parseRecord({
    text: recordText.text,
    path,
  });
  /**
   What its passed field holds.
   */
  const {passed} = record;
  if ((typeof passed) !== 'boolean')
    throw new NativeGateError(`the answer ${path} holds no true or false in its "passed" field, so whether the check passed cannot be read.`);
  /**
   What its lines field holds.
   */
  const {lines} = record;
  if ((!Array.isArray(lines)) || (!lines.every(function isText(line: unknown) {
    return (typeof line) === 'string';
  })))
    throw new NativeGateError(`the answer ${path} holds no list of lines, so what the check printed cannot be read.`);
  return {
    kind: 'answered',
    answer: {
      task: textFieldOf({
        record,
        name: 'task',
        path,
      }),
      scope: textFieldOf({
        record,
        name: 'scope',
        path,
      }),
      passed,
      lines,
    },
  };
}

/**
 Reads what one gate's checks left behind, from the answers' folder the gate's own log path names.

 The folder is read from the gate's log and never looked up by recency, so answers another gate or another commit wrote
 are never read as this gate's.

 @param logPath - the gate's log path

 @returns the run that started with the answers written so far, or that nothing was started

 @throws NativeGateError when a record is there and cannot be read

 @example
 ```ts
 await readGateCheckAnswers({ logPath: '/l/gpc-gate-a-20261130T101500-0500.log' });
 ```
 */
export async function readGateCheckAnswers({ logPath }: { readonly logPath: string; }): Promise<GateCheckAnswers> {
  /**
   The folder this gate's answers lie in.
   */
  const directory = answersDirectoryOf({ logPath, });
  /**
   The record that says the checks were started, absent when nothing started them.
   */
  const startedPath = join(
    directory,
    startedAnswerFileName,
  );
  /**
   The start record's text, absent when nothing started the checks.
   */
  const startedRecord = await readRecordText({ path: startedPath, });
  if (startedRecord.kind === 'missing')
    return { kind: 'not-started', };
  /**
   What the start record holds.
   */
  const started = parseRecord({
    text: startedRecord.text,
    path: startedPath,
  });
  /**
   The checks it names.
   */
  const checks = checksFieldOf({
    record: started,
    path: startedPath,
  });
  /**
   Every answer written so far, by the task it belongs to.
   */
  const answers = new Map<string, CheckAnswer>();
  await Promise.all(checks.map(async function readAnswer(check) {
    /**
     What the check answered, when it answered.
     */
    const read = await answerAt({ path: join(
      directory,
      answerFileNameOf({ label: check.label, }),
    ), });
    if (read.kind === 'answered')
      answers.set(
        check.task,
        read.answer,
      );
  },));
  return {
    kind: 'started',
    gate: textFieldOf({
      record: started,
      name: 'gate',
      path: startedPath,
    }),
    unit: textFieldOf({
      record: started,
      name: 'unit',
      path: startedPath,
    }),
    commit: textFieldOf({
      record: started,
      name: 'commit',
      path: startedPath,
    }),
    worktree: textFieldOf({
      record: started,
      name: 'worktree',
      path: startedPath,
    }),
    checks,
    end: await endedOf({ path: join(
      directory,
      endedAnswerFileName,
    ), }),
    answers,
  };
}
