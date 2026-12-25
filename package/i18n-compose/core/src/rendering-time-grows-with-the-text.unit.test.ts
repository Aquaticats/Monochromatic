/**
 Time to render text grows with the text, not with its square.

 A consumer puts a user's name into a sentence as opaque external text and
 composes nested verb phrases from the same grammar nodes, so each timing
 renders one shape at two sizes in turns on this thread's processor time and
 checks the ratio of the two, never an absolute time. Work in proportion to
 the text measures near 2 and work in proportion to its square near 4.

 One shape is a known red: a long chain of nested complements still copies
 what came below it at every level, so its test asserts the ratio stays above
 the bound at a depth where the square term stands out.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  measureTwoSizeRatio,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  createI18n,
  defineEnglishLocale,
  type Sentence,
  type VerbPhrase,
} from '../dist/final/neutral/index.mjs';
import {
  enLabels,
  enNouns,
  enSubjects,
  enVerbs,
  type TestNoun,
  type TestSubject,
  type TestVerb,
} from './test-vocab/fixture.index.ts';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; three GitHub runs on 2026-12-25 measured 1.43 to 1.71
 for the long external text and 3.34, 4.63 and 5.49 for the nested chain at
 the earlier depth; at depth 1600 with repeated renders it measured 3.72.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Renders of one nested phrase timed per round, so the base time clears the
 clock floor without growing the input.
 */
const NESTED_RENDERS_PER_TIMED_RUN = 256;

/**
 Renders timed per round on one subject text. One render of the base text is
 below the clock floor, while one multi-megabyte string per round would make
 the collector's large-object work the measured shape instead of rendering.
 Repeating the same render is independent of size and keeps each string in the
 ordinary heap.
 */
const RENDERS_PER_TIMED_RUN = 1_024;

//endregion Bound

/**
 English spec over the test vocabulary.
 */
const en = defineEnglishLocale({
  labels: enLabels,
  subjects: enSubjects,
  nouns: enNouns,
  verbs: enVerbs,
},);

/**
 Renderer every test in this file calls.
 */
const i18n = createI18n({
  locales: ['en',],
  defaultLocale: 'en',
  specs: { en, },
},);

/**
 Builds a sentence whose subject is a caller-supplied name.

 @param text - External subject text

 @returns Declarative sentence naming that text
 */
function sentenceWithSubjectText(text: string,): Sentence<TestSubject, TestVerb, TestNoun> {
  return {
    kind: 'sentence.declarative',
    subject: {
      kind: 'subject.externalName',
      text,
    },
    predicate: {
      kind: 'verbPhrase',
      verb: 'save',
    },
  };
}

/**
 Builds a sentence whose predicate is a chain of nested complements.

 @param depth - Verb phrases nested inside the sentence's predicate

 @returns Declarative sentence with a chain of that depth
 */
function sentenceWithNestedComplements(
  depth: number,
): Sentence<TestSubject, TestVerb, TestNoun> {
  /**
   Verb phrase with one level around each phrase below it.
   */
  const phrase = Array.from({ length: depth, },)
    .reduce<VerbPhrase<TestSubject, TestVerb, TestNoun>>(
    function wrapPhrase(inner,) {
      return {
        kind: 'verbPhrase',
        verb: 'want',
        complement: {
          kind: 'complement.infinitive',
          phrase: inner,
        },
      };
    },
    {
      kind: 'verbPhrase',
      verb: 'save',
    },
    );
  return {
    kind: 'sentence.declarative',
    subject: {
      kind: 'subject.key',
      subject: 'I',
    },
    predicate: phrase,
  };
}

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

await describe({
  name: 'i18n-compose rendering',
  concurrency: 1,
  children: [
    it({
      name: 'renders one long external text in time that grows with its length',
      fn: async () => {
        // A user's long name in the subject slot is copied and scanned once
        // for case and token boundaries, so the render is proportional to the
        // text.
        /**
         Subject texts already made, by size.
         */
        const made = new Map<number, string>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (length,) => {
            /**
             Subject text of this size, made on the first round that asks.
             */
            const text = made.get(length,) ?? 'a'.repeat(length,);
            made.set(
              length,
              text,
            );
            return text;
          },
          run: (text,) => {
            /**
             Rendered sentence holding the long subject text.
             */
            let rendered = '';
            for (let render = 0; render < RENDERS_PER_TIMED_RUN; render += 1) {
              rendered = i18n.sentence('en', sentenceWithSubjectText(text,),);
            }
            expect(rendered.length,).toBeGreaterThan(text.length,);
          },
          size: 100_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'long external text',
          measurement,
        },);
      },
    },),

    it({
      name: 'renders nested complements, known red: more than the square of their depth',
      fn: async () => {
        // Every level copies the complement's flat text into its own joined
        // string, so copying grows with the square of the depth; repeated
        // renders keep the base time large and the measured ratio stable.
        /**
         Timings of the two sizes.
         */
        const measurement = measureTwoSizeRatio({
          grow: sentenceWithNestedComplements,
          run: (sentence,) => {
            /**
             Last rendered sentence of this round.
             */
            let rendered = '';
            for (let render = 0; render < NESTED_RENDERS_PER_TIMED_RUN; render += 1)
              rendered = i18n.sentence('en', sentence,);
            return rendered;
          },
          size: 1_600,
          repeats: 5,
        },);
        printMeasurement({
          shape: 'known red, nested complements',
          measurement,
        },);
        expect(measurement.ratio,).toBeGreaterThan(MAX_GROWTH_PER_DOUBLING,);
      },
    },),
  ],
},);
