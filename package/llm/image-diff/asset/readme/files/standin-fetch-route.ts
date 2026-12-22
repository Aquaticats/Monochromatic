/**
 Stand-in fetch router for the recording: sends the two paid API hosts to
 the local stand-in service on loopback, leaving every other host alone.

 @module
 */

/**
 Fetch implementation the recording's commands start with.
 */
const originalFetch: typeof fetch = globalThis.fetch;

/**
 Loopback base URL that answers the paid API hosts.
 */
const STANDIN_BASE = 'http://127.0.0.1:8787';

/**
 API host names routed to the stand-in service.
 */
const STANDIN_HOSTS = new Map<string, string>([
  [
    'api.voyageai.com',
    STANDIN_BASE,
  ],
  [
    'generativelanguage.googleapis.com',
    STANDIN_BASE,
  ],
],);

/**
 Replaces fetch with one that sends the routed hosts to loopback.
 */
globalThis.fetch = function routedFetch(
  input: RequestInfo | URL,
  init?: RequestInit,
): Promise<Response> {
  /**
   Raw URL text of the call.
   */
  const raw = (typeof input) === 'string'
    ? input
    : (input instanceof URL)
      ? input.href
      : input.url;
  /**
   Parsed URL of the call.
   */
  const url = new URL(raw,);
  /**
   Loopback base URL for a routed host.
   */
  const base = STANDIN_HOSTS.get(url.hostname,);
  if (base === undefined) {
    return originalFetch(
      input,
      init,
    );
  }
  /**
   Loopback URL with the original path and query.
   */
  const target = base
    + url.pathname
    + url.search;
  if (((typeof input) === 'string') || (input instanceof URL)) {
    return originalFetch(
      target,
      init,
    );
  }
  /**
   Request carrying the original options and body to loopback.
   */
  const forwarded = new Request(
    target,
    input,
  );
  return originalFetch(
    forwarded,
    init,
  );
};

export {};
