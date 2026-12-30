/**
 Child program for `info-log-stays-off-stdout.unit.test.ts`.

 Writes one JSON-RPC frame to standard output while logging at `info` through the
 shared MCP diagnostic logger, so the test reads the frame back from standard output
 and finds the log record on standard error.

 The test runs this program directly, never imports it:
 `node info-log-while-writing-frames-child-program.ts`.

 @module
 */

import process from 'node:process';

import {
  createDiagnosticLogger,
  type DispatchResult,
  type JsonRpcInbound,
  NO_RESPONSE,
  processStdoutWriter,
  serve,
} from '@monochromatic-dev/mcp-stdio';

//region Fixture values

/**
 Text carrying only the info record, so finding it in standard output proves the
 record crossed the frame stream rather than a frame mentioning it.
 */
const INFO_MARKER = 'info record while a frame is written';

/**
 Request id the single frame carries.
 */
const REQUEST_ID = 'info-log-fixture-request';

/**
 Marker carried only by the response result.
 */
const RESULT_MARKER = 'info-log-fixture-result';

/**
 One valid JSON-RPC request frame.
 */
const REQUEST_FRAME = `{"jsonrpc":"2.0","id":"${REQUEST_ID}","method":"tools/list"}`;

//endregion Fixture values

/**
 Replies to a request with the result marker and sends nothing for a notification.

 @param message - inbound message the transport dispatched

 @returns response frame, or `NO_RESPONSE` when the message expects no reply
 */
function replyToRequest(message: JsonRpcInbound,): DispatchResult {
  if (!('id' in message))
    return NO_RESPONSE;
  return {
    jsonrpc: '2.0',
    id: message.id,
    result: { marker: RESULT_MARKER, },
  };
}

/**
 Shared MCP diagnostic logger the fixture logs through.
 */
const diagnosticLogger = createDiagnosticLogger({ tag: 'info-log-fixture', },);

/**
 Bytes the transport reads: the one request frame and end of input.
 */
const input = new ReadableStream<Uint8Array>({
  /**
   Hands the transport its request and ends its input.

   @param controller - stream controller `serve` reads through
   */
  start: function enqueueRequest(controller: ReadableStreamDefaultController<Uint8Array>,): void {
    controller.enqueue(
      new TextEncoder()
        .encode(`${REQUEST_FRAME}\n`,),
    );
    controller.close();
  },
});

/**
 Writer handing frame bytes to standard output.
 */
const stdoutWriter = processStdoutWriter();

await serve({
  server: { handleMessage: replyToRequest, },
  input,
  output: {
    /**
     Logs at `info` while writing frame bytes, then hands the frame to standard output.

     @param data - frame bytes the transport wrote

     @returns number of bytes accepted
     */
    async write(data: Uint8Array,): Promise<number> {
      diagnosticLogger.info(INFO_MARKER,);
      return await stdoutWriter.write(data,);
    },
  },
});

await diagnosticLogger.flush();
