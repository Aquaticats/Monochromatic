/**
 Per-request mount prefix handling for the h3 app.

 The reverse proxy strips `/u/<user-id>/` before forwarding and passes the
 stripped prefix in `X-Forwarded-Prefix`. This middleware validates that header
 at the request boundary, refuses any value that is not a plain path with HTTP
 400, and records the normalized prefix in the event context for the page
 handlers to build addresses from.

 @module
 */
import {
  defineMiddleware,
  HTTPError,
  type H3Event,
} from 'h3';
import {
  BASE_PATH_HEADER,
  InvalidBasePathError,
  parseBasePath,
} from '../lib/base-path.ts';

/**
 HTTP status returned when the prefix header is not a plain path.
 */
const HTTP_BAD_REQUEST = 400;

/**
 Context key holding the normalized prefix for one request.
 */
const BASE_PATH_CONTEXT_KEY = 'doneBasePath';

/**
 Validates the prefix header and stores the normalized prefix for the request.
 
 @param event - Incoming h3 event
 
 @param next - Downstream request handler
 
 @returns Downstream handler result
 
 @throws {@link HTTPError} 400 when the prefix header is not a plain path
 
 @mutates event - Records the normalized prefix on `event.context`.
 
 @example
 ```ts
 app.use(withBasePathMiddleware);
 ```
 */
export const withBasePathMiddleware: ReturnType<typeof defineMiddleware> = defineMiddleware(
  function handleBasePath(
    event: H3Event,
    next: () => unknown,
  ): unknown {
    /**
     Raw prefix header, absent for a root deployment.
     */
    const header = event.req
      .headers
      .get(BASE_PATH_HEADER,);
    try {
      /**
       Validated, normalized prefix for this request.
       */
      const basePath = header === null ? parseBasePath() : parseBasePath(header,);
      (event.context as Record<string, unknown>)[BASE_PATH_CONTEXT_KEY] = basePath;
      return next();
    }
    catch (error: unknown) {
      if (error instanceof InvalidBasePathError) {
        throw new HTTPError({
          status: HTTP_BAD_REQUEST,
          message: error.message,
        },);
      }
      throw error;
    }
  },
);

/**
 Reads the validated mount prefix the middleware stored on this request.
 
 @param event - Incoming h3 event
 
 @returns Normalized prefix, or `''` at the root
 
 @example
 ```ts
 const basePath = basePathOf(event);
 ```
 */
export function basePathOf(event: H3Event,): string {
  /**
   Context value written by {@link withBasePathMiddleware}.
   */
  const value: unknown = (event.context as Record<string, unknown>)[BASE_PATH_CONTEXT_KEY];
  return (typeof value) === 'string' ? value : '';
}
