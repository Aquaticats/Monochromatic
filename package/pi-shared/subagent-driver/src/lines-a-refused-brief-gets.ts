/**
 The lines a brief of a file gets when one of its checks fails: one line naming the brief and the key or rule it failed, so a session
 can fix the brief rather than guess at a traceback.

 Every line begins with the file of briefs it came from, then the brief's place in that file and, when the brief carries one, its
 name: a file of briefs is written by hand and read beside the session's own notes, so the line has to say which brief to open.

 @module
 */

import { BRIEF_KEYS, } from './values-a-brief-carries.ts';

/**
 The heading a brief's body begins with.
 */
const WHAT_THIS_IS_HEADING = '## What this is';

/**
 The heading a brief's body holds for the round's one task.
 */
const YOUR_TASK_HEADING = '## Your task';

/**
 The words that name the one thing a round does.
 */
const ONE_THING_SENTENCE = 'One thing:';

/**
 Reads how one brief of a file is named in the line it fails by.

 @param index - the brief's place in the file, counted from zero

 @param name - the brief's name, when it carries one

 @returns the words that name it

 @example
 ```ts
 const words = briefNamedInALine({ index: 1, name: 'a-round', });
 ```
 */
export function briefNamedInALine({
  index,
  name,
}: {
  readonly index: number;
  readonly name?: string;
}): string {
  /**
   The brief's place in the file, counted as a reader of the file counts it.
   */
  const place = `brief ${String(index + 1,)}`;
  return (name === undefined) ? place : `${place} (${name})`;
}

/**
 Reads the line a brief gets for a key it holds and must not, or for a key it does not hold and must.

 @param file - the file of briefs

 @param named - the words that name the brief

 @param keys - the keys the brief is wrong about

 @param held - whether it holds them and must not, rather than lacks them and must

 @returns the line

 @example
 ```ts
 const line = keysLineOf({ file: 'b.json', named: 'brief 1', keys: ['sized_at'], held: true, });
 ```
 */
export function keysLineOf({
  file,
  named,
  keys,
  held,
}: {
  readonly file: string;
  readonly named: string;
  readonly keys: readonly string[];
  readonly held: boolean;
}): string {
  return held
    ? `${file}: ${named} names a key this command does not read: ${keys.join(', ',)}. It reads ${BRIEF_KEYS.join(', ',)}, so a key it would drop is refused.`
    : `${file}: ${named} holds none of ${keys.join(', ',)}. Every brief carries ${BRIEF_KEYS.join(', ',)}.`;
}

/**
 Reads the line a brief gets for a value outside the texts its key reads.

 @param file - the file of briefs

 @param named - the words that name the brief

 @param key - the key the value is wrong for

 @param value - the value as the brief wrote it

 @param read - the texts the key reads

 @returns the line

 @example
 ```ts
 const line = valueLineOf({ file: 'b.json', named: 'brief 1', key: 'kind', value: 'wide', read: BRIEF_KINDS, });
 ```
 */
export function valueLineOf({
  file,
  named,
  key,
  value,
  read,
}: {
  readonly file: string;
  readonly named: string;
  readonly key: string;
  readonly value: unknown;
  readonly read: readonly string[];
}): string {
  return `${file}: ${named} has ${key} ${JSON.stringify(value,)}, and ${key} is ${read.join(', ',)}.`;
}

/**
 Reads the lines a brief's body fails by.

 @param file - the file of briefs

 @param named - the words that name the brief

 @param body - the body as the brief wrote it

 @returns one line per heading the body does not begin with or sentence it lacks

 @example
 ```ts
 const lines = bodyProblemsOf({ file: 'b.json', named: 'brief 1', body: '## What this is\n', });
 ```
 */
export function bodyProblemsOf({
  file,
  named,
  body,
}: {
  readonly file: string;
  readonly named: string;
  readonly body: string;
}): readonly string[] {
  return [
    ...(body.trimStart()
      .startsWith(WHAT_THIS_IS_HEADING,)
      ? []
      : [`${file}: ${named} has a body that does not begin "${WHAT_THIS_IS_HEADING}", which every brief's body begins.`,]),
    ...(body.includes(YOUR_TASK_HEADING,)
      ? []
      : [`${file}: ${named} has a body that holds no "${YOUR_TASK_HEADING}".`,]),
    ...(body.includes(ONE_THING_SENTENCE,)
      ? []
      : [`${file}: ${named} has a body that holds no "${ONE_THING_SENTENCE}".`,]),
  ];
}
