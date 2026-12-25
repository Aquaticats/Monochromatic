/**
 The finder answers for every needle what `String.prototype.includes` answers.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createTreeStringFinder,
  includedInEach,
} from '../dist/final/node/index.mjs';

/**
 Characters the generated cases are made of: few, so that needles often begin
 alike, end alike and stand inside one another. The last two are the halves of
 one character outside the basic plane, which `includes` matches apart.
 */
const ALPHABET = [
  'a',
  'b',
  'c',
  '\n',
  '\uD83D',
  '\uDE00',
] as const;

/**
 Generated cases one run checks.
 */
const CASES = 4_000;

/**
 Longest generated text, in characters.
 */
const LONGEST_TEXT = 40;

/**
 Most needles one generated case looks for.
 */
const MOST_NEEDLES = 12;

/**
 Longest generated needle, in characters.
 */
const LONGEST_NEEDLE = 6;

/**
 Multiplier and increment of the generator of the cases, which gives the same
 cases on every run.
 */
const GENERATOR = {
  multiplier: 1_103_515_245,
  increment: 12_345,
} as const;

/**
 State of the generator of the cases.
 */
const generated = { seed: 1, };

/**
 Next number of the generator, below a bound.

 @param bound - First number too large

 @returns Number from zero up to the bound
 */
function below(bound: number,): number {
  generated.seed = (Math.imul(
    generated.seed,
    GENERATOR.multiplier,
  ) + GENERATOR.increment) >>> 0;
  return (generated.seed >>> 16) % bound;
}

/**
 A generated string.

 @param longest - Most characters it may have

 @returns String over `ALPHABET`
 */
function generatedString(longest: number,): string {
  return Array.from(
    { length: below(longest + 1,), },
    function character(): string {
      return ALPHABET[below(ALPHABET.length,)] ?? '';
    },
  )
    .join('',);
}

/**
 Needles a text includes, asked one at a time, which is the answer the finder
 must give.

 @param needles - Strings looked for

 @param text - Text looked in

 @returns Each included needle once, in order of their characters
 */
function includedOneAtATime({
  needles,
  text,
}: {
  readonly needles: readonly string[];
  readonly text: string;
},): readonly string[] {
  return [...new Set(needles.filter(function isIncluded(needle,): boolean {
    return text.includes(needle,);
  },),),].toSorted();
}

/**
 Needles and texts in the case that is too much work to ask one pair at a time:
 as many of each as makes the needles into a tree.
 */
const PAIRS_PAST_THE_BUDGET = 4_000;

await describe({
  name: includedInEach.name,
  children: [
    it({
      name: 'answers a few pairs as includes does, one set for each text in order',
      fn: async () => {
        expect(includedInEach({
          needles: [
            'he',
            'x',
            '',
            'he',
          ],
          texts: [
            'the',
            'fox',
            '',
          ],
        },)
          .map(function asSorted(held,): readonly string[] {
            return [...held,].toSorted();
          },),).toEqual([
            [
              '',
              'he',
            ],
            [
              '',
              'x',
            ],
            ['',],
          ],);
      },
    },),

    it({
      name: 'answers the same when there are too many pairs to ask one at a time',
      fn: async () => {
        /**
         Numbered needles, some of them inside one another, as `7;` is in `17;`.
         */
        const needles = Array.from(
          { length: PAIRS_PAST_THE_BUDGET, },
          function needle(_unused, index,): string {
            return `${String(index,)};`;
          },
        );
        /**
         Texts each holding a few of the needles.
         */
        const texts = Array.from(
          { length: PAIRS_PAST_THE_BUDGET, },
          function text(_unused, index,): string {
            return `item ${String(index,)}; and ${String(below(PAIRS_PAST_THE_BUDGET,),)};`;
          },
        );
        /**
         Answers under test.
         */
        const held = includedInEach({
          needles,
          texts,
        },);
        expect(held.length,).toBe(texts.length,);
        /**
         Texts whose answer differs from asking about each needle in turn.
         */
        const differing = texts.filter(function differs(
          text,
          index,
        ): boolean {
          return [...held[index] ?? [],].toSorted()
            .join(',',) !== includedOneAtATime({
              needles,
              text,
            },)
              .join(',',);
        },);
        expect(differing,).toEqual([],);
      },
    },),
  ],
},);

await describe({
  name: createTreeStringFinder.name,
  children: [
    it({
      name: 'finds a needle inside another and one overlapping it',
      fn: async () => {
        /**
         Finder of the words of the method's usual example.
         */
        const includedIn = createTreeStringFinder([
          'he',
          'she',
          'his',
          'hers',
        ],);
        expect([...includedIn('ushers',),].toSorted(),).toEqual([
          'he',
          'hers',
          'she',
        ],);
      },
    },),

    it({
      name: 'answers each text on its own, and the empty needle is in every one',
      fn: async () => {
        /**
         Finder asked about one text after another.
         */
        const includedIn = createTreeStringFinder([
          '',
          'ab',
          'ab',
        ],);
        expect([...includedIn('abab',),].toSorted(),).toEqual([
          '',
          'ab',
        ],);
        expect([...includedIn('ab',),].toSorted(),).toEqual([
          '',
          'ab',
        ],);
        expect([...includedIn('',),],).toEqual(['',],);
      },
    },),

    it({
      name: 'finds nothing when nothing is looked for',
      fn: async () => {
        expect([...createTreeStringFinder([],)('anything',),],).toEqual([],);
      },
    },),

    it({
      name: 'agrees with includes on many generated needles and texts',
      fn: async () => {
        /**
         Needles included anywhere in the cases, to show they are not all
         trivially absent.
         */
        const found = { total: 0, };
        for (let index = 0; index < CASES; index += 1) {
          /**
           Strings looked for in this case.
           */
          const needles = Array.from(
            { length: below(MOST_NEEDLES,), },
            function needle(): string {
              return generatedString(LONGEST_NEEDLE,);
            },
          );
          /**
           Texts asked about, two so that one finder is used twice.
           */
          const texts = [
            generatedString(LONGEST_TEXT,),
            generatedString(LONGEST_TEXT,),
          ];
          /**
           Finder under test.
           */
          const includedIn = createTreeStringFinder(needles,);
          for (const text of texts) {
            /**
             What asking one at a time answers.
             */
            const expected = includedOneAtATime({
              needles,
              text,
            },);
            expect([...includedIn(text,),].toSorted(),).toEqual(expected,);
            found.total += expected.length;
          }
        }
        expect(found.total,).toBeGreaterThan(CASES,);
      },
    },),
  ],
},);
