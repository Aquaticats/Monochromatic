/**
 Unit coverage for reading a cast response under the byte cap.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CastTooLargeError,
  readResponseTextWithByteLimit,
} from '../dist/final/node/index.mjs';

/**
 Calls a function expected to reject and returns the caught value.
 */
async function caughtFrom(operation: () => Promise<unknown>,): Promise<unknown> {
  try {
    await operation();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

await describe({
  name: readResponseTextWithByteLimit.name,
  children: [
    it({
      name: 'returns the decoded text when the body is within the limit',
      fn: async () => {
        const response = new Response('hello cast',);
        const text = await readResponseTextWithByteLimit({ response, maxBytes: 100, },);
        expect(text,).toBe('hello cast',);
      },
    },),
    it({
      name: 'returns empty text for a response with no body',
      fn: async () => {
        const response = new Response(null,);
        const text = await readResponseTextWithByteLimit({ response, maxBytes: 100, },);
        expect(text,).toBe('',);
      },
    },),
    it({
      name: 'rejects a declared Content-Length over the limit before reading',
      fn: async () => {
        const response = new Response('small', {
          headers: { 'content-length': '1000', },
        },);
        const caught = await caughtFrom(() => readResponseTextWithByteLimit({
          response,
          maxBytes: 10,
        },),);
        expect(caught,).toBeInstanceOf(CastTooLargeError,);
        expect((caught as CastTooLargeError).detail,).toContain('declares 1000 bytes',);
      },
    },),
    it({
      name: 'rejects a streamed body larger than the limit when no length is declared',
      fn: async () => {
        const response = new Response('0123456789abcdef',);
        const caught = await caughtFrom(() => readResponseTextWithByteLimit({
          response,
          maxBytes: 5,
        },),);
        expect(caught,).toBeInstanceOf(CastTooLargeError,);
        expect((caught as CastTooLargeError).detail,).toContain('larger than 5 bytes',);
      },
    },),
    it({
      name: 'decodes a multi-byte character split across stream chunks',
      fn: async () => {
        const bytes = new TextEncoder().encode('é',);
        const stream = new ReadableStream<Uint8Array>({
          start(controller,) {
            controller.enqueue(bytes.slice(0, 1,),);
            controller.enqueue(bytes.slice(1,),);
            controller.close();
          },
        },);
        const response = new Response(stream,);
        const text = await readResponseTextWithByteLimit({ response, maxBytes: 10, },);
        expect(text,).toBe('é',);
      },
    },),
  ],
},);
