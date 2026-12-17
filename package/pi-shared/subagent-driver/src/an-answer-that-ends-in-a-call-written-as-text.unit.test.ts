/**
 Telling a last assistant message that ends in a tool call written as text from one that quotes call markup and goes on.

 The five captured messages are the definition's source: the calls four runs of 2026-12-08 ended on, one of them after a sentence of
 prose (`doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md`), and the garbled call quoted in issue 7008.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  endsInACallWrittenAsText,
  endsInCallMarkup,
} from '../dist/final/node/index.mjs';
import {
  THE_BASH_CALL_WRITTEN_AS_TEXT,
  THE_EDIT_CALL_AFTER_A_SENTENCE_WRITTEN_AS_TEXT,
  THE_EDIT_CALL_OF_THE_THIRD_RUN_WRITTEN_AS_TEXT,
  THE_EDIT_CALL_WRITTEN_AS_TEXT,
  THE_GARBLED_CALL_WRITTEN_AS_TEXT,
} from './a-call-written-as-text-fixture.ts';

/**
 The marker the captured messages put before the name of each element.
 */
const MARKER = '｜DSML｜';

/**
 One megabyte in bytes, the length of the message the timing control reads.
 */
const ONE_MEGABYTE = 1_048_576;

/**
 How many times longer the large message of the timing control is than the megabyte message.
 */
const LENGTH_MULTIPLIER = 4;

/**
 How many interleaved rounds the timing control times each size over, so the smallest reading of each is compared.
 */
const TIMING_ROUNDS = 5;

/**
 The largest ratio of the large message's time to the megabyte message's time the timing control allows: linear growth is four,
 and growth twice as fast as the length is sixteen.
 */
const MAXIMUM_TIME_RATIO = 10;

/**
 The captured messages, each with the name its cases carry.
 */
const CAPTURED_CALLS: readonly (readonly [name: string, text: string])[] = [
  ['bash call of the first run', THE_BASH_CALL_WRITTEN_AS_TEXT,],
  ['edit call of the second run', THE_EDIT_CALL_WRITTEN_AS_TEXT,],
  ['edit call after one sentence of prose', THE_EDIT_CALL_AFTER_A_SENTENCE_WRITTEN_AS_TEXT,],
  ['edit call of the third run', THE_EDIT_CALL_OF_THE_THIRD_RUN_WRITTEN_AS_TEXT,],
  ['garbled call of issue 7008', THE_GARBLED_CALL_WRITTEN_AS_TEXT,],
];

/**
 The closing tag of one call element, behind the marker of the captured messages.

 @param element - the element's name

 @returns the closing tag
 */
function closingTagOf(element: string,): string {
  return `</${MARKER} ${element}>`;
}

/**
 A part of a message that holds text, in the shape Pi records it.

 @param text - the text of the part

 @returns the part
 */
function textPartOf(text: string,): Readonly<Record<string, unknown>> {
  return {
    type: 'text',
    text,
  };
}

/**
 The time reading a text takes, in nanoseconds.

 @param text - the text read

 @returns the nanoseconds the reading took
 */
function nanosecondsToRead(text: string,): number {
  /**
   When the reading started.
   */
  const started = process.hrtime.bigint();
  endsInCallMarkup(text,);
  return Number(process.hrtime.bigint() - started,);
}

await describe({
  name: '',
  children: [
    describe({
      name: endsInACallWrittenAsText.name,
      children: [
        ...CAPTURED_CALLS.map(function caseOfACapturedCall([name, text,],) {
          return it({
            name: `is true for the ${name}, whose message holds that text and no call`,
            fn: async () => {
              expect(endsInACallWrittenAsText({
                text,
                parts: [textPartOf(text,),],
              },),).toBe(true,);
            },
          },);
        },),
        it({
          name: 'is true when the message holds a thinking part and the call written as text',
          fn: async () => {
            expect(endsInACallWrittenAsText({
              text: THE_BASH_CALL_WRITTEN_AS_TEXT,
              parts: [
                {
                  type: 'thinking',
                  thinking: 'the command to run',
                },
                textPartOf(THE_BASH_CALL_WRITTEN_AS_TEXT,),
              ],
            },),).toBe(true,);
          },
        },),
        it({
          name: 'is false for a message whose text is a report that quotes a call and goes on with words of its own',
          fn: async () => {
            /**
             The report's text, which quotes the first captured call and then says something after it.
             */
            const report = `The last answer of the earlier run was this, and nothing ran:\n\n${THE_BASH_CALL_WRITTEN_AS_TEXT}\n\nThe report is whole.`;
            expect(endsInACallWrittenAsText({
              text: report,
              parts: [textPartOf(report,),],
            },),).toBe(false,);
          },
        },),
        it({
          name: 'is false for a message whose text is empty, which is the state empty-answer already is',
          fn: async () => {
            expect(endsInACallWrittenAsText({
              text: '',
              parts: [textPartOf('',),],
            },),).toBe(false,);
            expect(endsInACallWrittenAsText({
              text: '',
              parts: [],
            },),).toBe(false,);
          },
        },),
        it({
          name: 'is false for a message whose parts hold a tool call beside the text, which is a call that was made',
          fn: async () => {
            expect(endsInACallWrittenAsText({
              text: THE_BASH_CALL_WRITTEN_AS_TEXT,
              parts: [
                textPartOf(THE_BASH_CALL_WRITTEN_AS_TEXT,),
                {
                  type: 'toolCall',
                  id: 'call_1',
                  name: 'bash',
                  arguments: { command: 'ls', },
                },
              ],
            },),).toBe(false,);
          },
        },),
        it({
          name: 'is false for a message that wrote words, then ended in a call written as text and made a call of its own too',
          fn: async () => {
            expect(endsInACallWrittenAsText({
              text: `Now I will run it.\n${THE_BASH_CALL_WRITTEN_AS_TEXT}`,
              parts: [
                textPartOf(`Now I will run it.\n${THE_BASH_CALL_WRITTEN_AS_TEXT}`,),
                {
                  type: 'toolCall',
                  id: 'call_1',
                  name: 'bash',
                  arguments: { command: 'ls', },
                },
              ],
            },),).toBe(false,);
          },
        },),
        it({
          name: 'is false for a message that made a call and wrote no text',
          fn: async () => {
            expect(endsInACallWrittenAsText({
              text: '',
              parts: [{
                type: 'toolCall',
                id: 'call_1',
                name: 'bash',
                arguments: { command: 'ls', },
              },],
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: endsInCallMarkup.name,
      children: [
        ...CAPTURED_CALLS.flatMap(function casesOfACapturedCall([name, text,],) {
          return [
            it({
              name: `is true for the ${name}`,
              fn: async () => {
                expect(endsInCallMarkup(text,),).toBe(true,);
              },
            },),
            it({
              name: `is true for the ${name} with no gap before it and gaps of every kind after it`,
              fn: async () => {
                expect(endsInCallMarkup(`${text.trim()} \n\t\r\n`,),).toBe(true,);
              },
            },),
            it({
              name: `is true for the ${name} with a newline in front of it, as the driver's own join of a message holds it`,
              fn: async () => {
                expect(endsInCallMarkup(`\n${text}`,),).toBe(true,);
              },
            },),
          ];
        },),
        it({
          name: 'is true for a report that quotes a call and goes on with words before a closing tag of a call',
          fn: async () => {
            expect(endsInCallMarkup(`Here is the call:\n${THE_BASH_CALL_WRITTEN_AS_TEXT}\nAnd then it ends in this ${closingTagOf('invoke',)}`,),).toBe(true,);
          },
        },),
        ...['invoke', 'calls', 'function_calls',].map(function caseOfAClosingTag(element,) {
          return it({
            name: `is true for a closing tag of ${element} behind the marker`,
            fn: async () => {
              expect(endsInCallMarkup(`some words\n${closingTagOf(element,)}`,),).toBe(true,);
              /**
               The closing tag alone.
               */
              const tag = closingTagOf(element,);
              expect(endsInCallMarkup(tag,),).toBe(true,);
            },
          },);
        },),
        it({
          name: 'is false for a report that quotes a call and goes on with words of its own',
          fn: async () => {
            expect(endsInCallMarkup(`${THE_BASH_CALL_WRITTEN_AS_TEXT}\n\nThe report is whole.`,),).toBe(false,);
          },
        },),
        it({
          name: 'is false for an empty text and a text of gaps only',
          fn: async () => {
            expect(endsInCallMarkup('',),).toBe(false,);
            expect(endsInCallMarkup(' \n\t \r\n',),).toBe(false,);
          },
        },),
        it({
          name: 'is false for a closing tag of a parameter, which is not one of the calls, or of an element no call has',
          fn: async () => {
            /**
             The closing tag of a parameter.
             */
            const parameterTag = closingTagOf('parameter',);
            expect(endsInCallMarkup(parameterTag,),).toBe(false,);
            /**
             The closing tag of an element no call has.
             */
            const thinkingTag = closingTagOf('thinking',);
            expect(endsInCallMarkup(thinkingTag,),).toBe(false,);
          },
        },),
        it({
          name: 'is false for a closing tag with no marker, with no bar around the word, or with a word of gaps',
          fn: async () => {
            /**
             A closing tag with no marker behind its slash.
             */
            const noMarker = closingTagOf('invoke',).replace(MARKER, '',);
            expect(endsInCallMarkup(noMarker,),).toBe(false,);
            /**
             A closing tag whose word has no bar around it.
             */
            const noBars = closingTagOf('invoke',).replace(MARKER, 'DSML',);
            expect(endsInCallMarkup(noBars,),).toBe(false,);
            /**
             A closing tag whose marker holds two bars side by side and no word.
             */
            const emptyMarker = closingTagOf('invoke',).replace(MARKER, '｜｜',);
            expect(endsInCallMarkup(emptyMarker,),).toBe(false,);
          },
        },),
        it({
          name: 'is false for an opening tag, or a closing tag followed by one word of its own',
          fn: async () => {
            expect(endsInCallMarkup(`<${MARKER} invoke>`,),).toBe(false,);
            expect(endsInCallMarkup(`${closingTagOf('invoke',)}.`,),).toBe(false,);
          },
        },),
        it({
          name: 'is false for a name that only begins with the name of a call element, or holds words after it',
          fn: async () => {
            /**
             The closing tag of a name that only begins with the name of a call element.
             */
            const invokesTag = closingTagOf('invokes',);
            expect(endsInCallMarkup(invokesTag,),).toBe(false,);
            /**
             The closing tag of a name that holds words after it.
             */
            const wordsAfterName = closingTagOf('invoke done',);
            expect(endsInCallMarkup(wordsAfterName,),).toBe(false,);
          },
        },),
        it({
          name: 'is false for a text of one megabyte with no tag',
          fn: async () => {
            expect(endsInCallMarkup(`${'x'.repeat(ONE_MEGABYTE - 1)}>`,),).toBe(false,);
          },
        },),
        it({
          name: 'reads a message of a megabyte in a time that does not grow faster than its length',
          timeout: 30_000,
          fn: async () => {
            /**
             The message of one megabyte, ending in a greater-than sign that makes the reading scan the whole text for a tag.
             */
            const megabyte = `${'x'.repeat(ONE_MEGABYTE - 1)}>`;
            /**
             The message whose length is the megabyte message's length times the multiplier.
             */
            const longer = `${'x'.repeat((ONE_MEGABYTE * LENGTH_MULTIPLIER) - 1)}>`;
            // Read each once before timing, so neither arm pays for the interpreter's first reading of this code.
            expect(endsInCallMarkup(megabyte,),).toBe(false,);
            expect(endsInCallMarkup(longer,),).toBe(false,);
            /**
             The smallest time the megabyte message took.
             */
            let shortestMegabyte = Infinity;
            /**
             The smallest time the longer message took.
             */
            let shortestLonger = Infinity;
            for (let round = 0; round < TIMING_ROUNDS; round += 1) {
              shortestMegabyte = Math.min(shortestMegabyte, nanosecondsToRead(megabyte,),);
              shortestLonger = Math.min(shortestLonger, nanosecondsToRead(longer,),);
            }
            expect(shortestMegabyte,).toBeGreaterThan(0,);
            expect(shortestLonger,).toBeLessThanOrEqual(shortestMegabyte * MAXIMUM_TIME_RATIO,);
          },
        },),
      ],
    },),
  ],
},);
