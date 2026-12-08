/**
 The plan's decision about which libraries it lifts, read as an answer rather than as a thrown error.

 The file is `layout-placement/the-libraries-the-split-lifts.json`: the libraries that become packages of their own, in
 the order of the lifts, and the crate names of the placement data that fold into the program. Rounds 10, 11 and 13 read
 it, and a list that cannot be read keeps each of them not done with a reason of its own rather than ending the command on
 an uncaught error.
 */
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isAnObject,
  memberOf,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { oneLine, } from './the-crate-split-rounds-left-lines.ts';
import type { ReadingContext, } from './the-crate-split-rounds-left-reading.ts';
import {
  exists,
  readText,
} from './the-crate-split-rounds-left-sources.ts';

/**
 The folder the session's decision about the lifted libraries sits in, relative to the package.
 */
export const LIFTED_LIBRARIES = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The member the lifted libraries are listed under, in the order of the lifts.
 */
const LIFTED = 'lifted, in the order of the lifts';

/**
 The member the crate names that fold into the program are listed under.
 */
const FOLDED = 'folded into the program';


/**
 What the decision answers: the two lists, and why no list could be read when none could.
 */
export type LiftedLibrariesReading = {
  /**
   The libraries that become packages of their own, in the order the plan lifts them.
   */
  readonly lifted: readonly string[];
  /**
   The crate names whose files fold into the program.
   */
  readonly folded: readonly string[];
  /**
   Why no list of lifted libraries could be read, absent when one was read.
   */
  readonly problem?: string;
};

/**
 The texts one named member of an object holds, when the member is an array of strings.

 @param holder - the object to read

 @param name - the member's name

 @returns the texts the member holds, and an empty list when the object holds no such member or it is no array

 @example
 ```ts
 const lifted = textsIn({ holder: written, name: 'lifted, in the order of the lifts' });
 ```
 */
function textsIn({
  holder,
  name,
}: {
  readonly holder: object;
  readonly name: string;
},): readonly string[] {
  /**
   The member's value, when the object holds one.
   */
  const { member, } = memberOf({
    holder,
    name,
  },);
  if (member === undefined)
    return [];
  /**
   The texts the member holds, read from the member's own values.
   */
  const texts: string[] = [];
  for (const value of Object.values(member,)) {
    if ((typeof value) === 'string')
      texts.push(value,);
  }
  return texts;
}

/**
 Read which libraries the plan lifts, in the order it lifts them, and which crate names fold into the program.

 @param context - repository root the decision is read from

 @returns the lifted libraries in their order, the folded crate names, and the refusal when no list could be read

 @example
 ```ts
 const lists = await liftedLibrariesReadingOf({ root: '/repo' });
 ```
 */
export async function liftedLibrariesReadingOf(context: ReadingContext,): Promise<LiftedLibrariesReading> {
  /**
   The decision's own path, which every refusal names.
   */
  const document = join(
    context.root,
    LIFTED_LIBRARIES,
  );
  if (!await exists({ path: document, },)) {
    return {
      lifted: [],
      folded: [],
      problem: `no list of lifted libraries stands at ${LIFTED_LIBRARIES}`,
    };
  }
  try {
    /**
     What the decision's file parsed to.
     */
    const parsed: unknown = JSON.parse(await readText({ path: document, },),);
    if (!isAnObject(parsed,)) {
      return {
        lifted: [],
        folded: [],
        problem: `${LIFTED_LIBRARIES} is not a JSON object`,
      };
    }
    /**
     The two lists the decision holds.
     */
    const lists = {
      lifted: textsIn({
        holder: parsed,
        name: LIFTED,
      },),
      folded: textsIn({
        holder: parsed,
        name: FOLDED,
      },),
    };
    return lists.lifted
      .length
      === 0
      ? {
        ...lists,
        problem: `${LIFTED_LIBRARIES} names no lifted library`,
      }
      : lists;
  }
  catch (caught) {
    return {
      lifted: [],
      folded: [],
      problem: `${LIFTED_LIBRARIES} is not valid JSON: ${
        oneLine({ text: caughtValueText(caught,), },)
      }`,
    };
  }
}

/**
 The lists of lifted libraries as a placement reading carries them, which a round that needs the lift order refuses on.

 A round that reads only a file's place, as round 7 does, reads these lists and needs neither: the whole command is red
 while the list cannot be read, and that round's own line says why it is not done when its own reading is taken.

 @param context - repository root the decision is read from

 @returns the two lists, and the refusal when no list could be read

 @example
 ```ts
 const lists = await liftedLibrariesIn({ root: '/repo' });
 ```
 */
export async function liftedLibrariesIn(context: ReadingContext,): Promise<{
  readonly lifted: readonly string[];
  readonly folded: readonly string[];
  readonly liftedLibrariesProblem?: string;
}> {
  /**
   What the decision answered.
   */
  const reading = await liftedLibrariesReadingOf(context,);
  return reading.problem === undefined
    ? {
      lifted: reading.lifted,
      folded: reading.folded,
    }
    : {
      lifted: reading.lifted,
      folded: reading.folded,
      liftedLibrariesProblem: reading.problem,
    };
}

/**
 Read which libraries the plan lifts, and refuse when the decision holds no list to read.

 @param context - repository root the decision is read from

 @returns the lifted libraries in their order, and the folded crate names

 @throws Error when the decision cannot be read or names no lifted library

 @example
 ```ts
 const lists = await liftedLibrariesOf({ root: '/repo' });
 ```
 */
export async function liftedLibrariesOf(context: ReadingContext,): Promise<{
  readonly lifted: readonly string[];
  readonly folded: readonly string[];
}> {
  /**
   What the decision answered, whose refusal ends this reading.
   */
  const reading = await liftedLibrariesReadingOf(context,);
  if (reading.problem !== undefined)
    throw new Error(reading.problem,);
  return {
    lifted: reading.lifted,
    folded: reading.folded,
  };
}
