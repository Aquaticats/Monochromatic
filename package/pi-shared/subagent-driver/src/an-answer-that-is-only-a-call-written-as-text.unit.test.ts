/**
 Telling a last assistant message that is only a tool call written as text from one that quotes call markup in its words.

 The two captured messages are the definition's source: the `bash` call and the `edit` call that two runs of 2026-12-08 ended on
 (`doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md`). Every other text here is made from them, or from the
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
  isOnlyACallWrittenAsText,
  isOnlyCallMarkup,
} from '../dist/final/node/index.mjs';
import {
  THE_BASH_CALL_WRITTEN_AS_TEXT,
  THE_EDIT_CALL_WRITTEN_AS_TEXT,
} from './a-call-written-as-text-fixture.ts';

/**
 The marker the captured messages put before the name of each element.
 */
const MARKER = '｜DSML｜';

/**
 How many elements the long texts below hold, enough that a scan which read a character twice for each of them would not end.
 */
const LONG_TEXT_ELEMENTS = 200_000;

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
 Texts that are no call written as text, each with the name its case carries, and what makes each so: words of the message's own
 before the markup, after it or between two calls, and markup that stops short or stands where no call can.
 */
const TEXTS_THAT_SAY_SOMETHING_OF_THEIR_OWN: readonly (readonly [name: string, text: string])[] = [
  ['words before a captured call', `Here is what I will run next:\n${THE_BASH_CALL_WRITTEN_AS_TEXT}`,],
  ['words after a captured call', `${THE_BASH_CALL_WRITTEN_AS_TEXT}\nThat is the call I meant.`,],
  ['words between two captured calls', `${THE_BASH_CALL_WRITTEN_AS_TEXT}\nand then\n${THE_EDIT_CALL_WRITTEN_AS_TEXT}`,],
  [
    'a captured call inside a report',
    `The last answer of the earlier run was this, and nothing ran:\n\n${THE_BASH_CALL_WRITTEN_AS_TEXT}\n\nThe report is whole.`,
  ],
  ['plain words', 'The work is done and the tests pass.',],
  ['one word of its own after the last closing tag', `${THE_BASH_CALL_WRITTEN_AS_TEXT}.`,],
];

/**
 Texts whose markup is no whole call, each with the name its case carries.
 */
const TEXTS_WHOSE_MARKUP_IS_NO_WHOLE_CALL: readonly (readonly [name: string, text: string])[] = [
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
    'a call opened inside a call',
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
];

/**
 Texts that are whole calls written as text, each with the name its case carries: the shapes a reading that stopped at the first
 closing tag, at the first greater-than sign or at a gap would take for the end of a call, and texts long enough that a reading which
 went back over what it had read for each tag it met would not end.
 */
const WHOLE_CALLS_WRITTEN_AS_TEXT: readonly (readonly [name: string, text: string])[] = [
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
];

await describe({
  name: '',
  children: [
    describe({
      name: isOnlyACallWrittenAsText.name,
      children: [
        ...CAPTURED_CALLS.map(function caseOfACapturedCall([name, text,],) {
          return it({
            name: `is true for the ${name}, whose message holds that text and no call`,
            fn: async () => {
              expect(isOnlyACallWrittenAsText({
                text,
                parts: [textPartOf(text,),],
              },),).toBe(true,);
            },
          },);
        },),
        it({
          name: 'is true when the message holds a thinking part and the call written as text',
          fn: async () => {
            expect(isOnlyACallWrittenAsText({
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
        ...TEXTS_THAT_SAY_SOMETHING_OF_THEIR_OWN.map(function caseOfAMessageThatSaysSomething([name, text,],) {
          return it({
            name: `is false for a message whose text is ${name}, which says something of its own`,
            fn: async () => {
              expect(isOnlyACallWrittenAsText({
                text,
                parts: [textPartOf(text,),],
              },),).toBe(false,);
            },
          },);
        },),
        it({
          name: 'is false for a message whose text is empty, which is the state empty-answer already is',
          fn: async () => {
            expect(isOnlyACallWrittenAsText({
              text: '',
              parts: [textPartOf('',),],
            },),).toBe(false,);
            expect(isOnlyACallWrittenAsText({
              text: '',
              parts: [],
            },),).toBe(false,);
          },
        },),
        it({
          name: 'is false for a message whose parts hold a tool call beside the text, which is a call that was made',
          fn: async () => {
            expect(isOnlyACallWrittenAsText({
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
          name: 'is false for a message that made a call and wrote no text',
          fn: async () => {
            expect(isOnlyACallWrittenAsText({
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
      name: isOnlyCallMarkup.name,
      children: [
        ...CAPTURED_CALLS.flatMap(function casesOfACapturedCall([name, text,],) {
          return [
            it({
              name: `is true for the ${name}`,
              fn: async () => {
                expect(isOnlyCallMarkup(text,),).toBe(true,);
              },
            },),
            it({
              name: `is true for the ${name} with no gap before it and gaps of every kind after it`,
              fn: async () => {
                expect(isOnlyCallMarkup(`${text.trim()} \n\t\r\n`,),).toBe(true,);
              },
            },),
          ];
        },),
        ...WHOLE_CALLS_WRITTEN_AS_TEXT.map(function caseOfAWholeCall([name, text,],) {
          return it({
            name: `is true for ${name}`,
            fn: async () => {
              expect(isOnlyCallMarkup(text,),).toBe(true,);
            },
          },);
        },),
        ...TEXTS_THAT_SAY_SOMETHING_OF_THEIR_OWN.map(function caseOfATextThatSaysSomething([name, text,],) {
          return it({
            name: `is false for ${name}`,
            fn: async () => {
              expect(isOnlyCallMarkup(text,),).toBe(false,);
            },
          },);
        },),
        ...TEXTS_WHOSE_MARKUP_IS_NO_WHOLE_CALL.map(function caseOfMarkupThatIsNoWholeCall([name, text,],) {
          return it({
            name: `is false for ${name}`,
            fn: async () => {
              expect(isOnlyCallMarkup(text,),).toBe(false,);
            },
          },);
        },),
      ],
    },),
  ],
},);
