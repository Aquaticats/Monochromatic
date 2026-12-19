/**
 Streaming redaction tests: split chunks, overlapping values, repeated matches,
 and markers that would otherwise contain a secret value.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createStreamingRedactor,
  redactText,
} from '../dist/final/node/testing.mjs';

//region Constants

/**
 Secret split across chunk boundaries.
 */
const SPLIT_VALUE = 'sentinel-split-secret';

/**
 Shorter value that is a prefix of the longer one.
 */
const SHORT_VALUE = 'sentinel-overlap-short';

/**
 Longer value that starts with the shorter one.
 */
const LONG_VALUE = `${SHORT_VALUE}-extended`;

//endregion Constants

await describe({
  name: 'streaming redaction',
  children: [
    it({
      name: 'holds a value prefix at a chunk boundary and masks the completed value',
      fn: async () => {
        const redactor = createStreamingRedactor({
          secrets: [{
            key: 'FIRST_KEY',
            value: SPLIT_VALUE,
          },],
        },);
        const first = redactor.push(`before-${SPLIT_VALUE.slice(0, 10,)}`,);
        expect(first,).toBe('before-',);
        const rest = redactor.push(`${SPLIT_VALUE.slice(10,)}-after`,);
        expect(rest,).toBe('[masked secret value of FIRST_KEY]-after',);
        expect(redactor.finish(),).toBe('',);
      },
    },),
    it({
      name: 'masks a value delivered one character per chunk',
      fn: async () => {
        const redactor = createStreamingRedactor({
          secrets: [{
            key: 'FIRST_KEY',
            value: SPLIT_VALUE,
          },],
        },);
        const pieces: string[] = [];
        /**
         Single characters delivered one per chunk.
         */
        const characters = `x${SPLIT_VALUE}y`;
        for (let index = 0; index < characters.length; index += 1) {
          /**
           One character delivered as its own chunk.
           */
          const character = characters.charAt(index,);
          /**
           Safe output for that chunk.
           */
          const piece = redactor.push(character,);
          pieces.push(piece,);
        }
        pieces.push(redactor.finish(),);
        expect(pieces.join('',),).toBe('x[masked secret value of FIRST_KEY]y',);
      },
    },),
    it({
      name: 'passes ordinary text through unchanged across chunks',
      fn: async () => {
        const redactor = createStreamingRedactor({
          secrets: [{
            key: 'FIRST_KEY',
            value: SPLIT_VALUE,
          },],
        },);
        expect(redactor.push('ordinary text ',),).toBe('ordinary text ',);
        expect(redactor.push('with no value',),).toBe('with no value',);
        expect(redactor.finish(),).toBe('',);
      },
    },),
    it({
      name: 'replaces every occurrence in one complete text',
      fn: async () => {
        const text = `one ${SPLIT_VALUE} two ${SPLIT_VALUE} three`;
        expect(redactText({
          secrets: [{
            key: 'FIRST_KEY',
            value: SPLIT_VALUE,
          },],
          text,
        },),).toBe(
          'one [masked secret value of FIRST_KEY] two [masked secret value of FIRST_KEY] three',
        );
      },
    },),
    it({
      name: 'prefers the longest secret when two values start at the same position',
      fn: async () => {
        const secrets = [
          {
            key: 'SHORT_KEY',
            value: SHORT_VALUE,
          },
          {
            key: 'LONG_KEY',
            value: LONG_VALUE,
          },
        ];
        expect(redactText({
          secrets,
          text: `x${LONG_VALUE}y`,
        },),).toBe('x[masked secret value of LONG_KEY]y',);
        expect(redactText({
          secrets,
          text: `x${SHORT_VALUE}y`,
        },),).toBe('x[masked secret value of SHORT_KEY]y',);
      },
    },),
    it({
      name: 'aliases a marker whose key name would print another secret value',
      fn: async () => {
        const secretValue = 'sentinel-inside-key';
        const masked = redactText({
          secrets: [{
            key: `KEY_${secretValue}`,
            value: secretValue,
          },],
          text: `value=${secretValue}`,
        },);
        expect(masked,).toBe('value=[masked secret value #1]',);
        expect(masked,).not.toContain(secretValue,);
      },
    },),
    it({
      name: 'ignores empty secret values and refuses pushes after finish',
      fn: async () => {
        const redactor = createStreamingRedactor({
          secrets: [{
            key: 'EMPTY_KEY',
            value: '',
          },],
        },);
        expect(redactor.push('unchanged',),).toBe('unchanged',);
        expect(redactor.finish(),).toBe('',);
        /**
         Error raised by pushing after finish.
         */
        let caught: unknown;
        try {
          redactor.push('late',);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('cannot push text after finishing',);
      },
    },),
  ],
},);
