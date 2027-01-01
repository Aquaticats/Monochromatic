/**
 Stand-in child for the download-progress case that checks a failed stream lets
 the process exit.

 It asks the built {@link writeWithProgress} to stream a response whose body fails
 after one chunk, writes a marker when the call rejects, and then returns without
 ending the process. Any timer a progress poller left running keeps this child
 alive, which is what the case measures.

 A case starts it as `node <this file> <destination path>`.

 This file is a fixture, not a test.

 @module
 */

import { writeWithProgress, } from '../dist/final/node/index.mjs';

//region Constants

/**
 Marker printed after the call rejects, which a case reads from the child's
 output to prove the download failure was reached.
 */
const REJECTED_MARKER = 'writeWithProgress-rejected';

/**
 Bytes the failing response body hands the stream before it errors.
 */
const PARTIAL_CHUNK = new TextEncoder()
  .encode('partial body',);

/**
 Declared total size of the response, larger than the partial chunk so the
 progress display takes its known-length branch.
 */
const DECLARED_CONTENT_LENGTH = '100';

//endregion Constants

/**
 Destination path the case hands this child, which is the file the failing
 download writes into.

 `slice(2)` drops the interpreter and this file.
 */
const [destPath,] = process.argv
  .slice(2,);
if (destPath === undefined) {
  throw new Error(
    `usage: node ${import.meta.filename} <destination path>`,
  );
}

/**
 Response whose body emits one chunk and then fails, standing for a network
 error part-way through an image download.
 */
const response = new Response(
  new ReadableStream<Uint8Array>({
    start(controller,): void {
      controller.enqueue(PARTIAL_CHUNK,);
      controller.error(new Error('simulated stream failure',),);
    },
  },),
  { headers: { 'content-length': DECLARED_CONTENT_LENGTH, }, },
);

/**
 Logger surface the call writes status through, which this fixture writes to
 standard error.
 */
const rl = {
  info(message: string,): void {
    process.stderr
      .write(message,);
  },
};

/**
 Whether the failing download rejected, which it has to for this child to
 measure the poller's end.
 */
const rejected = await (async function attemptDownload(): Promise<boolean> {
  try {
    await writeWithProgress({
      destPath,
      response,
      rl,
    },);
    return false;
  }
  catch (error: unknown) {
    process.stderr
      .write(`writeWithProgress rejected: ${String(error,)}
`,);
    return true;
  }
})();
if (!rejected) {
  throw new Error(
    'writeWithProgress answered instead of rejecting a stream that failed mid-body',
  );
}
process.stdout
  .write(`${REJECTED_MARKER}\n`,);
process.send?.({ kind: 'rejected', },);
