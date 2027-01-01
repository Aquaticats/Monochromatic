/**
 Bounded HEAD checks for Worker object URLs embedded in repository Markdown.

 @module
 */

/**
 Milliseconds one Worker HEAD request may take.
 Matches the repository's other bounded HTTP fetch of 60 seconds
 (`package/browserslist/core-rust/src/fetch.rs`, `REQUEST_TIMEOUT`).
 */
export const MARKDOWN_URL_REQUEST_TIMEOUT_MS = 60_000;

/**
 Minimal `fetch` shape used here, injectable for tests.
 */
export type HeadFetch = (
  url: string,
  init: RequestInit,
) => Promise<Response>;

/**
 Outcome of one bounded HEAD request: the answer's metadata, or the problem
 naming the URL and why the wait ended.
 */
export type WorkerHeadAnswer =
  | {
      /**
       Whether the Worker answered within the timeout.
       */
    readonly answered: true;
      /**
       Object byte length from the answer's content-length header.
       */
    readonly contentLength: number;
      /**
       Media type from the answer's content-type header, empty when absent.
       */
    readonly contentType: string;
      /**
       HTTP status code of the answer.
       */
    readonly status: number;
  }
    | {
      /**
       Whether the Worker answered within the timeout.
       */
      readonly answered: false;
      /**
       Why the request ended, naming the URL.
       */
      readonly problem: string;
    };

/**
 Sends one HEAD request under a timeout and turns a stalled or failed request
 into a problem string instead of a rejection.

 @param url - Worker object URL to check

 @param timeoutMs - milliseconds one request may take before it is aborted

 @param fetchImpl - `fetch` implementation; tests pass a stub or the real fetch

 @returns answer metadata, or the problem naming the URL and why the request ended

 @example
 ```ts
 await headWorkerObjectUrl({ url: 'https://example.test/abc/file.png' });
 ```
 */
export async function headWorkerObjectUrl({
  url,
  timeoutMs = MARKDOWN_URL_REQUEST_TIMEOUT_MS,
  fetchImpl = fetch,
}: {
  readonly url: string;
  readonly timeoutMs?: number;
  readonly fetchImpl?: HeadFetch;
},): Promise<WorkerHeadAnswer> {
  /**
   Bound on connect, headers and response for this HEAD request.
   */
  const signal = AbortSignal.timeout(timeoutMs,);
  try {
    /**
     Response headers from the Worker, with no body expected for HEAD.
     */
    const response = await fetchImpl(
      url,
      {
        method: 'HEAD',
        signal,
      },
    );
    /**
     Raw content-length header from the answer, null when absent.
     */
    const contentLengthHeader = response.headers
      .get('content-length',);
    /**
     Object byte length from the answer's content-length header.
     */
    const contentLength = Number(contentLengthHeader,);
    /**
     Media type from the answer's content-type header, empty when absent.
     */
    const contentType = response.headers
      .get('content-type',)
      ?? '';
    return {
      answered: true,
      contentLength,
      contentType,
      status: response.status,
    };
  }
  catch (error: unknown) {
    /**
     Why the HEAD request ended, naming the bound when the timeout ended it.
     */
    const reason = signal.aborted
      ? `no answer within ${String(timeoutMs,)}ms`
      : String(error,);
    return {
      answered: false,
      problem: `HEAD ${url} failed: ${reason}`,
    };
  }
}
