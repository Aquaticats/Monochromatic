/**
 What a file of briefs holds: every brief of it, checked, and one line for each brief that does not carry the shape this package
 reads.

 A session that writes briefs writes them as one file, and this package reads that file rather than trusting it. A brief is one
 object whose keys are exactly the ones `values-a-brief-carries.ts` names, whose `kind`, `branch_type` and `sized_as` are texts this
 package reads, whose `body` begins `## What this is` and holds `## Your task` and `One thing:`, and whose `files` and `waits_for`
 are lists of names. The session's further policies about a brief's wording stay the session's own: they are a judgement about
 prose, and a command of this package is not their owner.

 A file with any problem writes nothing at all, so every brief of a file is checked before the command that reads this writes its
 first prompt.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  bodyProblemsOf,
  briefNamedInALine,
  keysLineOf,
  valueLineOf,
} from './lines-a-refused-brief-gets.ts';
import { isRecord, } from './read-pi-fields.ts';
import {
  BRIEF_BRANCH_TYPES,
  BRIEF_KEYS,
  BRIEF_KINDS,
  BRIEF_SIZED_AS_TEXTS,
  type Brief,
  branchTypeIn,
  kindIn,
  listOfNamesIn,
  sizedAsIn,
  textIn,
} from './values-a-brief-carries.ts';

/**
 The keys as words, which is how a key a brief holds is searched for.
 */
const BRIEF_KEY_WORDS: readonly string[] = BRIEF_KEYS;

/**
 What one brief of a file answered: the brief itself when every check passed, and the lines of the checks that failed.

 A brief that fails no check is read into `brief`. A brief that fails one is left out, because nothing is written for it.
 */
export type BriefRead = {
  /**
   The brief, when it carries every key and every value this package reads.
   */
  readonly brief?: Brief;

  /**
   One line per check the brief failed.
   */
  readonly problems: readonly string[];
};

/**
 What a file of briefs answered: the briefs it holds, and one line per brief it refuses.

 A file with any problem is a file nothing is written for, so a caller reads `problems` before it writes anything.
 */
export type BriefsFileRead = {
  /**
   The briefs the file holds, in its order, each of which passed every check.
   */
  readonly briefs: readonly Brief[];

  /**
   One line per check a brief of the file failed.
   */
  readonly problems: readonly string[];
};

/**
 What a file of briefs holds once its text is read as JSON: the value it holds, or the line saying it holds none.
 */
type JsonRead = {
  /**
   What the file holds, of any shape.
   */
  readonly listed: unknown;
}
  | {
    /**
     The line a file that holds no JSON gets.
     */
    readonly problem: string;
  };

/**
 Reads the JSON a file of briefs holds.

 @param shown - the file as it was written

 @param file - the file's path, which the line names

 @returns what the file holds, or the line saying it holds no JSON

 @example
 ```ts
 const read = jsonIn({ shown: '[]', file: 'b.json', });
 ```
 */
function jsonIn({
  shown,
  file,
}: {
  readonly shown: string;
  readonly file: string;
}): JsonRead {
  try {
    return { listed: JSON.parse(shown,), };
  }
  catch (error) {
    return { problem: `${file} holds no JSON, so no brief of it could be read (${caughtValueText(error,)})`, };
  }
}

/**
 Reads the lines a brief's keys fail by, and nothing when it carries exactly the keys every brief carries.

 @param held - the brief as a JSON object

 @param file - the file of briefs

 @param named - the words that name the brief

 @returns one line for the keys it holds and must not, and one for the keys it lacks

 @example
 ```ts
 const lines = keysProblemsOf({ held: { kind: 'driver-host', }, file: 'b.json', named: 'brief 1', });
 ```
 */
function keysProblemsOf({
  held,
  file,
  named,
}: {
  readonly held: Readonly<Record<string, unknown>>;
  readonly file: string;
  readonly named: string;
}): readonly string[] {
  /**
   The keys it holds that this package does not read.
   */
  const unread = Object.keys(held,)
    .filter(function isUnread(key,) {
      return !BRIEF_KEY_WORDS.includes(key,);
    },);
  /**
   The keys it lacks that every brief carries.
   */
  const missing = BRIEF_KEYS.filter(function isMissing(key,) {
    return !(key in held);
  },);
  return [
    ...((unread.length === 0) ? [] : [keysLineOf({
      file,
      named,
      keys: unread,
      held: true,
    },),]),
    ...((missing.length === 0) ? [] : [keysLineOf({
      file,
      named,
      keys: missing,
      held: false,
    },),]),
  ];
}

/**
 Reads one brief of a file, checking every key and every value of it.

 @param value - the brief as the file holds it, of any shape

 @param index - the brief's place in the file, counted from zero

 @param file - the file of briefs, which every line names

 @returns the brief, when it passed, and one line per check it failed

 @example
 ```ts
 const read = briefIn({ value: { kind: 'driver-host', }, index: 0, file: 'b.json', });
 ```
 */
export function briefIn({
  value,
  index,
  file,
}: {
  readonly value: unknown;
  readonly index: number;
  readonly file: string;
}): BriefRead {
  if (!isRecord(value,)) {
    return {
      problems: [`${file}: ${briefNamedInALine({ index, },)} is no JSON object, so it names no round.`,],
    };
  }
  /**
   The brief as a JSON object, of which each key is read below.
   */
  const held = value;
  /**
   The brief's own name, which every line about it uses when it carries one.
   */
  const name = textIn({ value: held.name, },)
    .text;
  /**
   The words that name it in a line.
   */
  const named = briefNamedInALine({
    index,
    ...((name === undefined) ? {} : { name, }),
  });
  /**
   The lines its keys fail by.
   */
  const keyProblems = keysProblemsOf({
    held,
    file,
    named,
  },);
  if (keyProblems.length > 0) {
    return { problems: keyProblems, };
  }
  /**
   The lines its values fail by.
   */
  const problems: string[] = [];
  /**
   The kind the brief names.
   */
  const kind = kindIn({ value: held.kind, },);
  if (kind.kind === undefined) {
    problems.push(valueLineOf({
      file,
      named,
      key: 'kind',
      value: held.kind,
      read: BRIEF_KINDS,
    },),);
  }
  /**
   The branch type the brief names.
   */
  const branchType = branchTypeIn({ value: held.branch_type, },);
  if (branchType.branchType === undefined) {
    problems.push(valueLineOf({
      file,
      named,
      key: 'branch_type',
      value: held.branch_type,
      read: BRIEF_BRANCH_TYPES,
    },),);
  }
  /**
   How the round sized its remedy.
   */
  const sizedAs = sizedAsIn({ value: held.sized_as, },);
  if (sizedAs.sizedAs === undefined) {
    problems.push(valueLineOf({
      file,
      named,
      key: 'sized_as',
      value: held.sized_as,
      read: BRIEF_SIZED_AS_TEXTS,
    },),);
  }
  if (name === undefined) {
    problems.push(`${file}: ${named} holds no name as text, so no prompt and no batch list could be named after it.`,);
  }
  /**
   The round's title.
   */
  const title = textIn({ value: held.title, },);
  if (title.text === undefined) {
    problems.push(`${file}: ${named} holds no title as text, so no prompt could begin with it.`,);
  }
  /**
   The round's own sections.
   */
  const body = textIn({ value: held.body, },);
  if (body.text === undefined) {
    problems.push(`${file}: ${named} holds no body as text, so the round would read no task.`,);
  }
  else {
    problems.push(...bodyProblemsOf({
      file,
      named,
      body: body.text,
    },));
  }
  /**
   The round's own report items.
   */
  const report = textIn({ value: held.report, },);
  if (report.text === undefined) {
    problems.push(`${file}: ${named} holds no report as text, so the run would be asked for nothing.`,);
  }
  /**
   The files the round's work touches.
   */
  const files = listOfNamesIn({ value: held.files, },);
  if (files.names === undefined) {
    problems.push(`${file}: ${named} holds files that is no list of file paths, so two rounds could not be kept off one file.`,);
  }
  /**
   The rounds this one waits for.
   */
  const waitsFor = listOfNamesIn({ value: held.waits_for, },);
  if (waitsFor.names === undefined) {
    problems.push(`${file}: ${named} holds waits_for that is no list of round names, so nothing could be held for it.`,);
  }
  if ((problems.length > 0) || (kind.kind === undefined)
    || (branchType.branchType === undefined)
    || (sizedAs.sizedAs === undefined)
    || (name === undefined)
    || (title.text === undefined)
    || (body.text === undefined)
    || (report.text === undefined)
    || (files.names === undefined)
    || (waitsFor.names === undefined)) {
    return { problems, };
  }
  return {
    brief: {
      kind: kind.kind,
      name,
      branchType: branchType.branchType,
      title: title.text,
      body: body.text,
      report: report.text,
      files: files.names,
      waitsFor: waitsFor.names,
      sizedAs: sizedAs.sizedAs,
    },
    problems,
  };
}

/**
 Reads a file of briefs, checking every brief of it.

 @param shown - the file as it was written

 @param file - the file's path, which every line names

 @returns the briefs that passed, and one line per check that failed

 @example
 ```ts
 const { briefs, problems } = briefsOfAFile({ shown: '[]', file: 'b.json', });
 ```
 */
export function briefsOfAFile({
  shown,
  file,
}: {
  readonly shown: string;
  readonly file: string;
}): BriefsFileRead {
  /**
   The JSON the file holds.
   */
  const json = jsonIn({
    shown,
    file,
  },);
  if ('problem' in json) {
    return {
      briefs: [],
      problems: [json.problem,],
    };
  }
  if (!Array.isArray(json.listed,)) {
    return {
      briefs: [],
      problems: [`${file} holds no JSON array of briefs, so nothing was read from it.`,],
    };
  }
  /**
   What every brief of the file answered, in its order.
   */
  const read = json.listed
    .map(function readOne(
      value,
      index,
    ) {
      return briefIn({
        value,
        index,
        file,
      },);
    },);
  /**
   The lines the file's briefs failed by.
   */
  const problems: string[] = read.flatMap(function linesOf(one,) {
    return [...one.problems,];
  },);
  /**
   Where a name first stood in the file.
   */
  const firstPlaceOfAName = new Map<string, number>();
  read.forEach(function checkName(
    one,
    index,
  ) {
    if (one.brief === undefined) {
      return;
    }
    /**
     Where that name stood before, when it did.
     */
    const before = firstPlaceOfAName.get(one.brief
      .name,);
    if (before === undefined) {
      firstPlaceOfAName.set(
        one.brief
          .name,
        index,
      );
      return;
    }
    problems.push(
      `${file}: ${briefNamedInALine({
        index,
        name: one.brief
          .name,
      },)} names a round ${briefNamedInALine({
        index: before,
        name: one.brief
          .name,
      },)} already names, so two briefs would write one prompt.`,
    );
  },);
  return {
    briefs: read.flatMap(function briefOf(one,) {
      return (one.brief === undefined) ? [] : [one.brief,];
    },),
    problems,
  };
}
