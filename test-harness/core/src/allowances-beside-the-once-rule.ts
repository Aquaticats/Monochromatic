/**
 What a test in another language allows beside reading each file once:
 more of a named kind of work for one path, or for a folder and everything below it, each stated as one JSON object.

 A program that stands in front of another does a little more than reading its inputs once,
 and each such thing has to be named with how often the job needs it, or the run fails.

 @module
 */

import type {
  KindOfWork,
  WorkAllowed,
} from '@monochromatic-dev/test-harness-core-expect/ts/disk-work.ts';
import {
  resolve,
  sep,
} from 'node:path';

/**
 Every kind of work an allowance may name.
 */
const KINDS: readonly KindOfWork[] = [
  'opens',
  'failedOpens',
  'stats',
  'reads',
  'bytesRead',
  'listings',
  'maps',
  'writes',
  'syncs',
  'changes',
];

/**
 The word for a kind the test does not bound.
 */
const UNBOUNDED = 'any';

/**
 One stated allowance: the path or folder it is about, and the most of each kind it names.
 */
export type Allowance = {
  readonly at: string;
  readonly andBelow: boolean;
  readonly most: WorkAllowed;
};

/**
 Where an allowance points: a path, and whether what is below it is meant too.
 */
type Place = {
  readonly at: string;
  readonly andBelow: boolean;
};

/**
 Thrown for an allowance that cannot be read, since a misread one could let anything through.
 */
export class UnreadableAllowanceError extends Error {
  /**
   Builds the error quoting what was given.

   @param given - text of the allowance

   @param reason - what is wrong with it
   */
  constructor(
    {
      given,
      reason,
    }: {
      readonly given: string;
      readonly reason: string;
    },
  ) {
    super(`an allowance is one JSON object with "path" or "under" and a count or "any" for each kind of work it names; ${reason}: ${given}`,);
    this.name = 'UnreadableAllowanceError';
  }
}

/**
 Whether a word names a kind of work.

 @param word - a key of an allowance

 @returns whether it does

 @example
 ```ts
 isKindOfWork('opens',); // true
 ```
 */
function isKindOfWork(word: string,): word is KindOfWork {
  return (KINDS as readonly string[])
    .includes(word,);
}

/**
 The allowance one JSON object states.

 @param given - text of the object

 @returns the allowance, its path resolved

 @throws {@link UnreadableAllowanceError} when it is not such an object

 @example
 ```ts
 allowanceOfText('{"path":"/a/file","opens":2}',);
 ```
 */
export function allowanceOfText(given: string,): Allowance {
  /**
   What the text says, still unchecked.
   */
  const value: unknown = JSON.parse(given,);
  if (((typeof value) !== 'object')
    || (value === null)
    || Array.isArray(value,)) {
    throw new UnreadableAllowanceError({
      given,
      reason: 'it is not an object',
    },);
  }
  /**
   Where it points, and whether below as well.
   */
  const where: Place[] = [];
  /**
   Most of each kind it names.
   */
  const most: Record<string, number> = {};
  /**
   Each key with what it is given, still unchecked.
   */
  const entries: readonly (readonly [
    string,
    unknown,
  ])[] = Object.entries(value,);
  for (const [key, named,] of entries) {
    if (((key === 'path') || (key === 'under')) && ((typeof named) === 'string')) {
      where.push({
        at: resolve(named,),
        andBelow: key === 'under',
      },);
      continue;
    }
    /**
     Count the key names, an unbounded one as no limit.
     */
    const count = (named === UNBOUNDED) ? Number.POSITIVE_INFINITY : named;
    if ((!isKindOfWork(key,)) || ((typeof count) !== 'number')) {
      throw new UnreadableAllowanceError({
        given,
        reason: `"${key}" is no kind of work with a count`,
      },);
    }
    most[key] = count;
  }
  /**
   The one place it may point.
   */
  const [first,] = where;
  if ((first === undefined) || (where.length !== 1)) {
    throw new UnreadableAllowanceError({
      given,
      reason: 'it has to name one "path" or one "under"',
    },);
  }
  return {
    ...first,
    most,
  };
}

/**
 The most one path may see: what the once rule gives it, with every kind an allowance for it names replaced.
 An allowance of the path itself outweighs one of a folder above it.

 @param path - path the run touched

 @param once - what reading it once allows

 @param allowances - what the test states beside that

 @returns the most allowed

 @example
 ```ts
 allowedWith({ path: '/a/file', once: { opens: 1, }, allowances, });
 ```
 */
export function allowedWith(
  {
    path,
    once,
    allowances,
  }: {
    readonly path: string;
    readonly once: WorkAllowed;
    readonly allowances: readonly Allowance[];
  },
): WorkAllowed {
  /**
   Allowances of the folders that hold the path, then of the path itself.
   */
  const applying = [
    ...allowances.filter(function isAbove(allowance: Allowance,): boolean {
      return allowance.andBelow && ((path === allowance.at) || path.startsWith(`${allowance.at}${sep}`,));
    },),
    ...allowances.filter(function isExactly(allowance: Allowance,): boolean {
      return (!allowance.andBelow) && (path === allowance.at);
    },),
  ];
  // A later entry of a kind replaces an earlier one.
  return Object.fromEntries([
    once,
    ...applying.map(function mostOf(allowance: Allowance,): WorkAllowed {
      return allowance.most;
    },),
  ]
    .flatMap(function entriesOf(part: WorkAllowed,) {
      return Object.entries(part,);
    },),);
}
