/**
 Reading a fetched cast response under the page's byte cap.
 
 The body is read as a stream so an oversized response is refused before it
 is collected in memory or passed to the player, even when the server omits a
 usable Content-Length header.
 
 @module
 */

import {
  CastTooLargeError,
} from './cast-errors.ts';

/**
 Reads a response body as UTF-8 text within a byte limit.
 
 @param response - response to read
 
 @param maxBytes - maximum accepted byte count
 
 @returns decoded response text
 
 @throws Error when the declared or actual body size exceeds `maxBytes`
 
 @example
 ```ts
 const text = await readResponseTextWithByteLimit({ response, maxBytes: 512 * 1024 });
 ```
 */
export async function readResponseTextWithByteLimit({
  response,
  maxBytes,
}: {
  readonly response: Response;
  readonly maxBytes: number;
},): Promise<string> {
  /**
   Content-Length header value, when the server declared one.
   */
  const contentLength = response.headers
    .get('content-length',);
  if (contentLength !== null) {
    /**
     Parsed declared byte count.
     */
    const declaredBytes = Number(contentLength,);
    if (Number.isFinite(declaredBytes,) && (declaredBytes > maxBytes)) {
      throw new CastTooLargeError({
        detail: `the file declares ${declaredBytes} bytes, over the ${maxBytes}-byte limit`,
      },);
    }
  }
  /**
   Response body stream, absent for an empty response.
   */
  const { body, } = response;
  if (body === null) {
    return '';
  }
  /**
   Collected chunks of the accepted response.
   */
  const chunks: Uint8Array[] = [];
  /**
   Running byte total, stored on one object so no function-root `let` is
   needed.
   */
  const state = { total: 0, };
  for await (const chunk of body) {
    state.total += chunk.byteLength;
    if (state.total > maxBytes) {
      throw new CastTooLargeError({
        detail: `the file is larger than ${maxBytes} bytes`,
      },);
    }
    chunks.push(chunk,);
  }
  /**
   Streaming UTF-8 decoder across the collected chunks.
   */
  const decoder = new TextDecoder();
  /**
   Decoded pieces of each accepted chunk.
   */
  const pieces: string[] = [];
  for (const chunk of chunks) {
    pieces.push(decoder.decode(
      chunk,
      { stream: true, },
    ),);
  }
  pieces.push(decoder.decode(),);
  return pieces.join('');
}
