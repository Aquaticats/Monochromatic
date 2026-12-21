/**
 Download progress display for image downloads.
 
 Polls the destination file size and prints progress to stderr.
 
 @module
 */

import { createWriteStream, } from 'node:fs';
import { stat, } from 'node:fs/promises';
import { Readable, } from 'node:stream';
import { pipeline, } from 'node:stream/promises';

import { formatBytes, } from '@monochromatic-dev/numeric-format-core/ts';

//region Display constants

/**
 Multiplier for converting a ratio to a percentage.
 */
const PERCENT = 100;

/**
 Number of trailing spaces to overwrite stale progress line characters.
 */
const PROGRESS_LINE_PAD = 20;

//endregion Display constants

/**
 Polls the destination file size and prints download progress to stderr.
 Runs until the `signal` is aborted by the caller after the download completes.
 
 @param destPath - Destination file path being written to
 
 @param contentLength - Expected total bytes (0 when unknown)
 
 @param totalStr - Pre-formatted total size string for display
 
 @param signal - AbortSignal that stops the polling loop
 */
async function pollProgress({
  contentLength,
  destPath,
  signal,
  totalStr,
}: {
  readonly contentLength: number;
  readonly destPath: string;
  readonly signal: AbortSignal;
  readonly totalStr: string;
},): Promise<void> {
  /**
   Milliseconds between file size polls for progress display.
   */
  const POLL_INTERVAL_MS = 500;

  while (!signal.aborted) {
    // oxlint-disable-next-line no-await-in-loop, promise/avoid-new -- deliberate serial polling loop
    await new Promise(function pollDelay(resolve,) {
      setTimeout(
        resolve,
        POLL_INTERVAL_MS,
      );
    },);
    if (signal.aborted)
      break;
    try {
      /**
       Current on-disk size of the destination file; polled each tick to drive progress output.
       */
      // oxlint-disable-next-line no-await-in-loop -- deliberate serial polling loop
      const { size, } = await stat(destPath,);
      /**
       Human-readable form of `size` (e.g. "12.3 MB"); cached so it appears in both branches.
       */
      const downloadedStr = formatBytes(size,);
      if (contentLength > 0) {
        /**
         Integer percentage of the download completed; only meaningful when content-length is known.
         */
        const pct = Math.round((size / contentLength) * PERCENT,);
        process.stderr
          .write(
          `\r  downloading: ${downloadedStr} / ${totalStr} (${String(pct,)}%)`,
          );
      }
      else {
        process.stderr
          .write(`\r  downloading: ${downloadedStr}`,);
      }
    }
    catch (error) {
      if (!(Error.isError(error,)))
        throw error;

      // File may not exist yet during initial write setup
    }
  }
}

/**
 Streams a fetch response body to disk while printing download progress to stderr
 via {@link pollProgress}.
 Uses AbortController to coordinate between the progress poller and the stream pipeline.
 
 @param destPath - File path the body is written to, which may be a temporary name
 
 @param savedPath - Path the saved-file line names when it differs from destPath; defaults to destPath
 
 @param onChunk - feed the verifier the bytes being saved without buffering the image

 @param response - Fetch response with a body to stream
 
 @param rl - Logger for status messages
 
 @mutates response through `Readable.from` asynchronous body iteration
 
 @example
 ```ts
 await writeWithProgress({ response, destPath: temporary, savedPath: final, rl: logger });
 ```
 */
export async function writeWithProgress({
  destPath,
  onChunk,
  savedPath = destPath,
  response,
  rl,
}: {
  readonly destPath: string;
  readonly onChunk?: (bytes: Uint8Array,) => void;
  readonly savedPath?: string;
  readonly response: Response;
  readonly rl: { readonly info: (msg: string,) => void; };
},): Promise<void> {
  /**
   Expected total bytes from the `content-length` header; 0 when the server omits it.
   */
  const contentLength = Number(response.headers
    .get('content-length',)
    ?? 0,);
  /**
   Pre-formatted display string for the total size; computed once because progress prints it every tick.
   */
  const totalStr = contentLength > 0 ? formatBytes(contentLength,) : 'unknown';

  /**
   Coordinates between the polling loop and the stream pipeline; abort stops the poller cleanly.
   */
  const controller = new AbortController();

  /**
   Background progress poller; awaited at the end to ensure the final tick flushes before returning.
   */
  // Start progress polling in the background
  const progressDone = pollProgress({
    contentLength,
    destPath,
    signal: controller.signal,
    totalStr,
  },);

  /**
   Stops the background poller and waits for its final tick.
   */
  async function stopProgress(): Promise<void> {
    controller.abort();
    await progressDone;
  }

  /**
   Response body stream destructured for null-check; null bodies trigger an explicit error.
   */
  // Stream response body to disk via AsyncIterable protocol (runtime-neutral)
  const { body, } = response;
  if (body === null) {
    await stopProgress();
    throw new Error(`response body is null for ${destPath}`,);
  }
  {
    /**
     Stops the background poller when the stream finishes or fails.
     */
    await using _progressPoller = {
      async [Symbol.asyncDispose](): Promise<void> {
        await stopProgress();
      },
    };
    await pipeline(
      Readable.from(body,),
      async function* observe(source: AsyncIterable<Uint8Array>,): AsyncGenerator<Uint8Array> {
        for await (const chunk of source) {
          onChunk?.(chunk,);
          yield chunk;
        }
      },
      createWriteStream(destPath,),
    );
  }

  /**
   Final on-disk size after the pipeline completes; printed as the "downloaded: ..." line.
   */
  const { size, } = await stat(destPath,);
  process.stderr
    .write(
    `\r  downloaded: ${formatBytes(size,)} total${' '.repeat(PROGRESS_LINE_PAD,)}\n`,
    );
  if (onChunk === undefined)
    rl.info(`saved to ${savedPath}`,);
  else
    rl.info('download received, checking its digest before publication',);
}
