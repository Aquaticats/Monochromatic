/**
 Validating one HTTP request's envelope and answering it from the endpoint's runtime.
 
 @module
 */

import type {
  IncomingHttpHeaders,
  IncomingMessage,
  ServerResponse,
} from 'node:http';

import { BASH_OUTPUT_FILTER_SETTINGS_HEADERS, } from '@monochromatic-dev/claude-code-plugin-source/hook-entry/hook-entry-metadata';

import type { EndpointRuntime, } from './endpoint-runtimes.ts';
import {
  contentTypeIsJson,
  hostHeaderIsLocal,
  readRequestBody,
  refuseRequest,
  sendAnswer,
} from './http-request-policy.ts';
import { serviceLogger, } from './service-logger.ts';
import type { HookWorkerPool, } from './worker-pool-types.ts';

/**
 Reads the two filter settings from the request headers Claude Code filled from its session variables.
 
 @param headers - incoming request headers, with names lowercased by Node
 
 @returns settings map with only the headers that carried text
 
 @example
 ```ts
 filterSettingsFromHeaders({ 'x-claude-code-disable-background-tasks': '1' });
 ```
 */
function filterSettingsFromHeaders(
  headers: IncomingHttpHeaders,
): Readonly<Record<string, string>> {
  /**
   Settings collected from the two header names.
   */
  const settings: Record<string, string> = {};
  for (const {
    envName,
    headerName,
  } of BASH_OUTPUT_FILTER_SETTINGS_HEADERS) {
    /**
     Header value as Node parsed it.
     */
    const value = headers[headerName];
    if (((typeof value) === 'string') && (value !== ''))
      settings[envName] = value;
  }
  return settings;
}

/**
 Validates one request's envelope and answers it, or refuses it with a 4xx status.
 
 @param request - incoming request
 
 @param response - response to write
 
 @param endpoints - runtime entry of every endpoint the service answers
 
 @param pool - worker pool that judges questions
 
 @param localPort - port the service listens on, which a Host header must name
 
 @param retiring - whether the service is finishing its open questions
 
 @example
 ```ts
 await answerRequest({ request, response, endpoints, pool, localPort: 3456, retiring: false });
 ```
 */
async function answerRequest({
  request,
  response,
  endpoints,
  pool,
  localPort,
  retiring,
}: {
  readonly request: IncomingMessage;
  readonly response: ServerResponse;
  readonly endpoints: ReadonlyMap<string, EndpointRuntime>;
  readonly pool: HookWorkerPool;
  readonly localPort: number;
  readonly retiring: boolean;
},): Promise<void> {
  if (retiring) {
    refuseRequest({
      response,
      status: 503,
      reason: 'service is retiring',
      retiring: true,
    },);
    return;
  }
  if (request.method !== 'POST') {
    response.setHeader(
      'allow',
      'POST',
    );
    refuseRequest({
      response,
      status: 405,
      reason: 'only POST is accepted',
      retiring,
    },);
    return;
  }
  /**
   Request target text, absent when the client sent none.
   */
  const urlText = request.url ?? '';
  /**
   Position where a query string starts, or minus one when there is none.
   */
  const queryAt = urlText.indexOf('?',);
  /**
   Endpoint path without its query string.
   */
  const endpoint = queryAt === (-1) ? urlText : urlText.slice(
    0,
    queryAt,
  );
  /**
   Runtime entry the endpoint names.
   */
  const runtime = endpoints.get(endpoint,);
  if (runtime === undefined) {
    refuseRequest({
      response,
      status: 404,
      reason: 'unknown address',
      retiring,
    },);
    return;
  }
  if ((request.headers
    .origin
    !== undefined)
    || (!hostHeaderIsLocal({
      ...(request.headers
        .host
        === undefined ? {} : { hostHeader: request.headers
          .host, }),
      port: localPort,
    },))) {
    refuseRequest({
      response,
      status: 403,
      reason: 'Host or Origin is not this computer without a web page origin',
      retiring,
    },);
    return;
  }
  if (!contentTypeIsJson(request.headers['content-type'],)) {
    refuseRequest({
      response,
      status: 415,
      reason: 'content-type must be application/json',
      retiring,
    },);
    return;
  }
  /**
   Request body as UTF-8 text.
   */
  const raw = await readRequestBody(request,);
  /**
   Per-session filter settings from the request headers, with missing or empty meaning not set.
   */
  const settings = filterSettingsFromHeaders(request.headers,);
  /**
   Pool's answer to this judgment.
   */
  const outcome = await pool.judge({
    endpoint,
    raw,
    deadlineMs: runtime.deadlineMs,
    deadlineBody: runtime.deadlineBody,
    ...(runtime.entryModuleUrl === undefined ? {} : { entryModuleUrl: runtime.entryModuleUrl, }),
    settings,
  },);
  if (outcome.kind === 'failed') {
    serviceLogger.warn(`judgment at ${endpoint} failed with ${outcome.errorName}; the answer is empty`,);
    sendAnswer({
      response,
      status: 200,
      body: '',
      retiring,
    },);
    return;
  }
  sendAnswer({
    response,
    status: 200,
    body: outcome.body,
    ...(outcome.body === '' ? {} : { contentType: 'application/json', }),
    retiring,
  },);
}

export { answerRequest, };
