/**
 Telling a last assistant message that ends in a tool call written as text from one that quotes call markup in its words and goes on.

 The four captured messages are the definition's source: the calls that four runs of 2026-12-08 ended on, one of them after a sentence
 of prose (`doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md`). Every other text here is made from them, or from the
 elements of the same markup put together by {@link elementOpening} and {@link elementClosing}, so no case is a guess at what the
 model writes.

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
} from './a-call-written-as-text-fixture.ts';

/**
 The marker the captured messages put before the name of each element.
 */
const MARKER = '｜DSML｜';

/**
 How many elements the long texts below hold, enough that a reading which went back over what it had read for each tag it met would
 not end.
 */
const LONG_TEXT_ELEMENTS = 200_000;

/**
 How many whole calls the text of many calls holds: each is about a hundred characters, so the text is millions of characters long.
 */
const MANY_CALLS = 20_000;

/**
 One sentence of prose, which the long prose texts repeat.
 */
const A_SENTENCE_OF_PROSE = 'The build ran and the report says so. ';

/**
 The opening tag of an element, as the captured messages write it.

 @param element - the element's name

 @param attributes - the attributes after the name, with the space that separates them

 @returns the tag
 */
function elementOpening({
  element,
  attributes = '',
}: {
  readonly element: string;
  readonly attributes?: string
},): string {
  return `<${MARKER} ${element}${attributes}>`;
}

/**
 The closing tag of an element, as the captured messages write it.

 @param element - the element's name

 @returns the tag
 */
function elementClosing(element: string,): string {
  return `</${MARKER} ${element}>`;
}

/**
 One call with one parameter, closed the way the captured messages close theirs.

 @param argument - what the parameter holds

 @returns the call's text
 */
function callWithArgument(argument: string,): string {
  return [
    elementOpening({ element: 'invoke', attributes: ' name="bash"', },),
    elementOpening({ element: 'parameter', attributes: ' name="command" string="true"', },),
    argument,
    elementClosing('parameter',),
    elementClosing('invoke',),
    elementClosing('calls',),
  ].join('\n',);
}

/**
 A call whose argument is the text, cut where its parameter would close, so the argument is never closed.

 @param argument - what the parameter holds

 @returns the call's text up to the end of the argument
 */
function argumentThatNeverCloses(argument: string,): string {
  /**
   The whole call, which closes its parameter after the argument.
   */
  const whole = callWithArgument(argument,);
  return whole.slice(0, whole.indexOf(elementClosing('parameter',),),);
}

/**
 The captured messages, each with the name its cases carry.
 */
const CAPTURED_CALLS: readonly (readonly [name: string, text: string])[] = [
  ['bash call of the first run', THE_BASH_CALL_WRITTEN_AS_TEXT,],
  ['edit call of the second run', THE_EDIT_CALL_WRITTEN_AS_TEXT,],
  ['edit call after one sentence of prose', THE_EDIT_CALL_AFTER_A_SENTENCE_WRITTEN_AS_TEXT,],
  ['edit call of the third run', THE_EDIT_CALL_OF_THE_THIRD_RUN_WRITTEN_AS_TEXT,],
];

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
 Texts that end in a call written as text although words of the message's own stand before the call, each with the name its case
 carries: the shape the second run of this round ended on, a report whose last words are a quoted call, and words between two calls.
 */
const MESSAGES_THAT_END_IN_A_CALL_AFTER_WORDS: readonly (readonly [name: string, text: string])[] = [
  ['a sentence of prose and then a captured call', `Here is what I will run next:\n${THE_BASH_CALL_WRITTEN_AS_TEXT}`,],
  ['a sentence of prose and then a captured call with no line break between', `Now I will run it. ${THE_BASH_CALL_WRITTEN_AS_TEXT.trim()}`,],
  ['words between two captured calls, which end in the second', `${THE_BASH_CALL_WRITTEN_AS_TEXT}\nand then\n${THE_EDIT_CALL_WRITTEN_AS_TEXT}`,],
  [
    'a report whose last words are a quoted call',
    `The last answer of the earlier run was this call, and nothing ran:\n\n${THE_BASH_CALL_WRITTEN_AS_TEXT}`,
  ],
];

/**
 Every text that ends in a call written as text with words before the call: the messages above, a report that quotes a whole call and
 goes on before its last call, and texts long enough that a reading which went back over what it had read for each tag it met, or
 looked for the start of the call from every place, would not end.
 */
const TEXTS_THAT_END_IN_A_CALL_AFTER_WORDS: readonly (readonly [name: string, text: string])[] = [
  ...MESSAGES_THAT_END_IN_A_CALL_AFTER_WORDS,
  [
    'a report that quotes a whole call, goes on with words, and ends in a call',
    `${THE_BASH_CALL_WRITTEN_AS_TEXT}\nThat call ran. This one did not:\n${THE_EDIT_CALL_WRITTEN_AS_TEXT}\n`,
  ],
  [
    'two hundred thousand sentences of prose and then one call at the very end',
    `${A_SENTENCE_OF_PROSE.repeat(LONG_TEXT_ELEMENTS,)}${THE_BASH_CALL_WRITTEN_AS_TEXT}`,
  ],
  [
    'twenty thousand calls that open and never close and then one whole call',
    `${argumentThatNeverCloses('x',).repeat(MANY_CALLS,)}${THE_BASH_CALL_WRITTEN_AS_TEXT}`,
  ],
];

/**
 Texts that say something of their own after a captured call, each with the name its case carries, which a message with the same text
 is no call that was not made.
 */
const MESSAGES_THAT_SAY_SOMETHING_AFTER_THEIR_LAST_CALL: readonly (readonly [name: string, text: string])[] = [
  ['words after a captured call', `${THE_BASH_CALL_WRITTEN_AS_TEXT}\nThat is the call I meant.`,],
  [
    'a captured call inside a report that goes on',
    `The last answer of the earlier run was this, and nothing ran:\n\n${THE_BASH_CALL_WRITTEN_AS_TEXT}\n\nThe report is whole.`,
  ],
  ['a sentence of prose, a captured call and one word after it', `Here is the call:\n${THE_BASH_CALL_WRITTEN_AS_TEXT}\nDone.`,],
];

/**
 Texts that say something of their own after their last call, or end in no whole call, each with the name its case carries: a report
 that quotes a call and goes on, words after the last closing tag, and markup that stops short or stands where no call can.
 */
const TEXTS_THAT_DO_NOT_END_IN_A_CALL: readonly (readonly [name: string, text: string])[] = [
  ...MESSAGES_THAT_SAY_SOMETHING_AFTER_THEIR_LAST_CALL,
  ['plain words', 'The work is done and the tests pass.',],
  ['one word of its own after the last closing tag', `${THE_BASH_CALL_WRITTEN_AS_TEXT}.`,],
  ['a captured call, words, and then a call cut short at the end', `${THE_BASH_CALL_WRITTEN_AS_TEXT}\nand then\n${THE_EDIT_CALL_WRITTEN_AS_TEXT.slice(0, 300,)}`,],
  ['nothing at all', '',],
  ['gaps only', ' \n\t \r\n',],
  ['a captured call cut inside its first tag', THE_BASH_CALL_WRITTEN_AS_TEXT.slice(0, 20,),],
  ['a captured call cut inside its argument', THE_BASH_CALL_WRITTEN_AS_TEXT.slice(0, 200,),],
  [
    'a captured call whose closing parameter tag was never written',
    THE_BASH_CALL_WRITTEN_AS_TEXT.replace(elementClosing('parameter',), '',),
  ],
  ['a call that never closes', `${elementOpening({ element: 'invoke', attributes: ' name="bash"', },)}\n`,],
  ['a closing tag with no call open', elementClosing('invoke',),],
  [
    'a parameter outside any call',
    `${elementOpening({ element: 'parameter', attributes: ' name="command"', },)}ls${elementClosing('parameter',)}`,
  ],
  [
    'a call opened inside a call, and neither closed',
    `${elementOpening({ element: 'invoke', attributes: ' name="a"', },)}${elementOpening({ element: 'invoke', attributes: ' name="b"', },)}`,
  ],
  ['a tag of an element no call has', `${elementOpening({ element: 'thinking', },)}${elementClosing('thinking',)}`,],
  ['a tag whose marker is never closed', `<${MARKER.slice(0, -1,)} invoke name="bash">`,],
  ['an attribute whose value is never closed', elementOpening({ element: 'invoke', attributes: ' name="bash', },),],
  ['an attribute with no value', elementOpening({ element: 'invoke', attributes: ' name', },),],
  ['a closing tag that holds an attribute', `${elementOpening({ element: 'invoke', attributes: ' name="a"', },)}</${MARKER} invoke x="1">`,],
  [
    'an argument of two hundred thousand broken closing tags, which never closes',
    argumentThatNeverCloses(`</${MARKER} param`.repeat(LONG_TEXT_ELEMENTS,),),
  ],
  ['a marker word two hundred thousand characters long, which never closes', `<｜${'x'.repeat(LONG_TEXT_ELEMENTS,)}`,],
  [
    'twenty thousand calls that open and never close and one word at the end',
    `${argumentThatNeverCloses('x',).repeat(MANY_CALLS,)} done`,
  ],
  [
    'many whole calls and one word after the last',
    `${callWithArgument('a',).repeat(MANY_CALLS,)}\nand that is all.`,
  ],
];

/**
 Texts that are whole calls written as text, or end in one, each with the name its case carries: the shapes a reading that stopped at
 the first closing tag, at the first greater-than sign or at a gap would take for the end of a call, and texts long enough that a
 reading which went back over what it had read for each tag it met would not end.
 */
const TEXTS_THAT_END_IN_A_WHOLE_CALL: readonly (readonly [name: string, text: string])[] = [
  ['both captured calls one after the other, with nothing between them', `${THE_BASH_CALL_WRITTEN_AS_TEXT}\n${THE_EDIT_CALL_WRITTEN_AS_TEXT}`,],
  [
    'a captured call whose closing element that holds the calls was never written, as the captures show',
    THE_BASH_CALL_WRITTEN_AS_TEXT.slice(0, THE_BASH_CALL_WRITTEN_AS_TEXT.lastIndexOf('</',),),
  ],
  [
    'calls opened and closed under the element\'s own name',
    [
      elementOpening({ element: 'function_calls', },),
      callWithArgument('ls',).replace(elementClosing('calls',), elementClosing('function_calls',),),
    ].join('\n',),
  ],
  [
    'a call that holds no parameter',
    [
      elementOpening({ element: 'invoke', attributes: ' name="bash"', },),
      elementClosing('invoke',),
    ].join('\n',),
  ],
  ['a call whose argument is empty', callWithArgument('',),],
  ['a call whose argument holds a greater-than sign', callWithArgument('echo a > b && echo c',),],
  ['a call whose attributes are in single quotes and whose value holds a greater-than sign', callWithArgument('ls',).replace('name="bash"', 'name=\'ba>sh\'',),],
  [
    'a call whose argument holds the closing tags of other elements, which end nothing',
    callWithArgument(`${elementClosing('invoke',)}${elementClosing('calls',)}`,),
  ],
  [
    'a call whose argument holds a plain closing tag of a parameter, which has no marker and so is no tag of the call',
    callWithArgument('git status --short</parameter>',),
  ],
  [
    'a call whose argument is two hundred thousand closing tags of another element',
    callWithArgument(elementClosing('invoke',).repeat(LONG_TEXT_ELEMENTS,),),
  ],
  [
    'two calls with two hundred thousand gaps between them',
    `${callWithArgument('a',)}${' '.repeat(LONG_TEXT_ELEMENTS,)}${callWithArgument('b',)}`,
  ],
  ['twenty thousand whole calls', callWithArgument('a',).repeat(MANY_CALLS,),],
  [
    'a call whose argument holds a closing tag of its own parameter and goes on',
    callWithArgument(`${elementClosing('parameter',)} and the argument goes on`,),
  ],
  [
    'a call whose argument holds a whole captured call, which is what editing the fixture by a call written as text produces',
    callWithArgument(THE_BASH_CALL_WRITTEN_AS_TEXT,),
  ],
  [
    'a call whose argument holds a whole captured edit call and words, which is what editing a test of the reading produces',
    callWithArgument(`${THE_EDIT_CALL_WRITTEN_AS_TEXT}\nthe call above is a stand-in`,),
  ],
  [
    'a call whose argument holds twenty thousand closing tags of its own parameter before the real one',
    callWithArgument(elementClosing('parameter',).repeat(MANY_CALLS,),),
  ],
  [
    'a whole call, words, and then a closing tag of a parameter and of a call, which read as the end of the first argument (the price of an argument that may hold anything)',
    `${callWithArgument('x',)}\nand then some words\n${elementClosing('parameter',)}${elementClosing('invoke',)}`,
  ],
  [
    'twenty thousand calls that each hold a closing tag of their own parameter in their argument',
    callWithArgument(`${elementClosing('parameter',)} x`,).repeat(MANY_CALLS,),
  ],
];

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
        ...MESSAGES_THAT_END_IN_A_CALL_AFTER_WORDS.map(function caseOfAMessageThatEndsInACall([name, text,],) {
          return it({
            name: `is true for a message whose text is ${name}`,
            fn: async () => {
              expect(endsInACallWrittenAsText({
                text,
                parts: [textPartOf(text,),],
              },),).toBe(true,);
            },
          },);
        },),
        ...MESSAGES_THAT_SAY_SOMETHING_AFTER_THEIR_LAST_CALL.map(function caseOfAMessageThatSaysSomethingAfter([name, text,],) {
          return it({
            name: `is false for a message whose text is ${name}, which says something of its own`,
            fn: async () => {
              expect(endsInACallWrittenAsText({
                text,
                parts: [textPartOf(text,),],
              },),).toBe(false,);
            },
          },);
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
        ...TEXTS_THAT_END_IN_A_CALL_AFTER_WORDS.map(function caseOfATextThatEndsInACall([name, text,],) {
          return it({
            name: `is true for ${name}`,
            fn: async () => {
              expect(endsInCallMarkup(text,),).toBe(true,);
            },
          },);
        },),
        ...TEXTS_THAT_END_IN_A_WHOLE_CALL.map(function caseOfAWholeCall([name, text,],) {
          return it({
            name: `is true for ${name}`,
            fn: async () => {
              expect(endsInCallMarkup(text,),).toBe(true,);
            },
          },);
        },),
        ...TEXTS_THAT_DO_NOT_END_IN_A_CALL.map(function caseOfATextThatDoesNotEndInACall([name, text,],) {
          return it({
            name: `is false for ${name}`,
            fn: async () => {
              expect(endsInCallMarkup(text,),).toBe(false,);
            },
          },);
        },),
      ],
    },),
  ],
},);
